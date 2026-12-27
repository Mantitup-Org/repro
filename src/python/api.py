# Written by Repro (https://repro.mantitup.tech).
#
# Shows an error of a running Python app again, without a network:
#
#     python repro_api.py
#
# This starts the app with the command in repro-api.json, sends it the request
# that failed and prints the answer. When the app asks an API, it gets the answer
# that is saved there. Any other connection to another computer is refused.
#
# The answers cover http.client, urllib, requests, urllib3, httpx and aiohttp.
# It needs no packages and works with Python 3.8 or later.
import hashlib
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RECORDING = os.path.join(HERE, "repro-api.json")
HIDDEN = "REDACTED"


class Ended(BaseException):
    """The saved request has its answer, so the app is no longer needed."""


def run_here():
    """Run the command in this process. A browser can't start another one."""
    import runpy
    import shlex

    with open(RECORDING, encoding="utf-8") as file:
        words = shlex.split(json.load(file)["command"])[1:]
    while words and re.match(r"-[^mc]", words[0]):
        words.pop(0)
    os.environ.update(REPRO_API_SCRIPT=os.path.abspath(__file__), REPRO_API_SHOW="1")
    install(here=True)
    try:
        if words[0] == "-m":
            sys.path.insert(0, HERE)
            sys.argv = words[1:]
            runpy.run_module(words[1], run_name="__main__", alter_sys=True)
        else:
            sys.path.insert(0, os.path.dirname(os.path.join(HERE, words[0])))
            sys.argv = words
            runpy.run_path(os.path.join(HERE, words[0]), run_name="__main__")
    except Ended as end:
        return end.args[0]
    return 0


def launch():
    """Run the command with this file loaded into every Python it starts."""
    if sys.platform == "emscripten" or os.environ.get("REPRO_IN_PROCESS"):
        return run_here()
    import shutil
    import subprocess
    import tempfile

    with open(RECORDING, encoding="utf-8") as file:
        command = json.load(file)["command"]
    # The same Python, also where it has another name.
    first, _, rest = command.partition(" ")
    if re.match(r"(py|python[\d.]*)$", first):
        command = '"{}" {}'.format(sys.executable, rest)
    folder = tempfile.mkdtemp(prefix="repro-")
    try:
        # Python runs a file with this name when it starts.
        with open(os.path.join(folder, "sitecustomize.py"), "w", encoding="utf-8") as file:
            file.write(LOADER)
        paths = [folder] + [path for path in [os.environ.get("PYTHONPATH")] if path]
        env = dict(
            os.environ,
            PATH=os.path.dirname(sys.executable) + os.pathsep + os.environ.get("PATH", ""),
            PYTHONPATH=os.pathsep.join(paths),
            REPRO_API_SCRIPT=os.path.abspath(__file__),
            REPRO_API_LOG=os.path.join(folder, "log"),
            REPRO_API_SHOW="1",
        )
        return subprocess.run(command, cwd=HERE, env=env, shell=True).returncode
    finally:
        shutil.rmtree(folder, ignore_errors=True)


LOADER = """\
import importlib.util, os, sys
sys.path[:] = [path for path in sys.path if os.path.abspath(path or ".") != os.path.dirname(os.path.abspath(__file__))]
spec = importlib.util.spec_from_file_location("repro_api", os.environ["REPRO_API_SCRIPT"])
module = sys.modules["repro_api"] = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
module.install()
"""


# ---- Which saved answer belongs to a request -----------------------------------
#
# The catcher (repro_catch.py) describes requests in the same way.

SECRET_NAME = re.compile(
    r"^(auth|authorization|proxyauthorization|cookie|setcookie|pwd|passwd|passcode|pin|otp|cvv|cvc|cardnumber|ssn|jwt|sid"
    r"|session|sessionid|signature|credentials?)$"
    r"|(password|passphrase|secret|secretkey|token|apikey|accesskey|privatekey)(hash|digest|salt)?$"
)
SECRET_TEXT = re.compile(
    r"\beyJ[\w-]+\.[\w-]+\.[\w-]*"
    r"|\b[spr]k_(?:live|test)_\w+"
    r"|\bsk-[\w-]{20,}"
    r"|\bgh[pousr]_\w{20,}"
    r"|\bgithub_pat_\w+"
    r"|\bA(?:KI|SI)A[0-9A-Z]{16}\b"
    r"|\bAIza[\w-]{30,}"
    r"|\bxox[abeoprs]-[\w-]+"
    r"|\b[Bb]earer\s+[\w.~+/=-]{8,}"
    r"|(?<=://)[^\s/:@]*:[^\s/@]+(?=@)"
    r"|-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z ]*PRIVATE KEY-----"
)
# Libraries add these by themselves.
AUTOMATIC = {
    "accept", "accept-encoding", "accept-language", "connection", "content-length", "date", "expect", "host", "keep-alive",
    "traceparent", "tracestate", "transfer-encoding", "user-agent",
}


def is_secret(name):
    return bool(SECRET_NAME.search(re.sub(r"[^a-z0-9]", "", str(name).lower())))


def hide_data(data, name=""):
    if isinstance(data, dict):
        return {key: hide_data(value, key) for key, value in data.items()}
    if isinstance(data, list):
        return [hide_data(value, name) for value in data]
    if is_secret(name) and data not in (None, "") and not isinstance(data, bool):
        return HIDDEN
    return SECRET_TEXT.sub(HIDDEN, data) if isinstance(data, str) else data


def hide_query(query):
    parts = []
    for part in query.split("&"):
        name, equals, value = part.partition("=")
        parts.append(name + equals + (HIDDEN if value and is_secret(name) else value))
    return SECRET_TEXT.sub(HIDDEN, "&".join(parts))


def hide_url(url):
    url, mark, query = url.partition("#")[0].partition("?")
    return SECRET_TEXT.sub(HIDDEN, re.sub(r"(?<=://)[^/@]*@", "", url)) + mark + hide_query(query)


def read_json(text):
    try:
        data = json.loads(text)
    except ValueError:
        return None
    return data if isinstance(data, (dict, list)) else None


def describe(method, url, headers, body):
    """What makes two requests the same. Header values can be secret or change on every run."""
    kind = next((value for name, value in headers if name.lower() == "content-type"), "")
    # Forms with files are separated by a random word.
    boundary = re.search(r'boundary="?([^";]+)', kind)
    text = body.decode("utf-8", "replace")
    if boundary:
        text = text.replace(boundary.group(1), "boundary")
    data = read_json(text)
    if data is not None:
        text = json.dumps(hide_data(data), sort_keys=True)
    elif "x-www-form-urlencoded" in kind:
        text = hide_query(text)
    else:
        text = SECRET_TEXT.sub(HIDDEN, text)
    return {
        "method": method,
        "url": hide_url(url),
        "headers": sorted({name.lower() for name, _ in headers} - AUTOMATIC),
        "body": hashlib.sha256(text.encode("utf-8", "replace")).hexdigest()[:16] if body else "",
    }


def fill(send):
    """The request with the value of each `{{TOKEN}}`, which is only in the environment.
    Without it, the app gets the name itself."""
    body = send.get("body") or ""
    is_json = read_json(body) is not None

    def quote(value):
        # What is encoded already stays.
        return re.sub(r'[^!-~]|["<>\\^`{|}]', lambda found: "".join("%{:02X}".format(byte) for byte in found.group().encode("utf-8")), value)

    def change(text, how):
        for name in send.get("variables", []):
            if name in os.environ:
                text = text.replace("{{" + name + "}}", how(os.environ[name]))
        return text

    return dict(
        send, url=change(send["url"], quote), headers=[[name, change(value, str)] for name, value in send.get("headers", [])],
        body=change(body, (lambda value: json.dumps(value)[1:-1]) if is_json else str), name=send["url"])


def dechunk(data):
    """The content of a body that came in chunks."""
    parts, at = [], 0
    while True:
        end = data.index(b"\r\n", at)
        size = int(data[at:end].split(b";")[0], 16)
        if not size:
            return b"".join(parts)
        parts.append(data[end + 2:end + 2 + size])
        at = end + 4 + size


# ---- Databases ------------------------------------------------------------------
#
# These speak for a database that only knows the saved answers, so the real
# libraries work as before. They follow the protocols of PostgreSQL and MySQL.

# These hold no data, so any database gives the same answer.
CONTROL = re.compile(
    r"\s*(begin|start transaction|commit|end|rollback|abort|savepoint|release|set|reset|discard|deallocate|close|unlisten|use"
    r"|select pg_advisory_unlock_all)\b", re.I)
LITERAL = re.compile(r"[eE]?'(?:[^'\\]|''|\\.)*'|(?<![\w$])-?\d+(?:\.\d+)?\b|\b(?:null|true|false)\b", re.I)

ZONE = re.compile(r"\bset\s+(?:session\s+|local\s+)?time\s*zone\s*(?:to\b|=)?\s*('[^']+')|\bset_config\('timezone',\s*('[^']+'|\$1)", re.I)


def is_control(sql):
    return all(not part.strip() or CONTROL.match(part) for part in sql.split(";"))


def fingerprint(text, length=16):
    return text and hashlib.sha256(SECRET_TEXT.sub(HIDDEN, text).encode("utf-8", "replace")).hexdigest()[:length]


def from_base64(value):
    import base64

    return base64.b64decode(value["base64"])


class Parts:
    """Reads the parts of one message in order."""

    def __init__(self, data):
        self.data, self.at = data, 0

    def take(self, size):
        self.at += size
        return self.data[self.at - size:self.at]

    def number(self, size):
        return int.from_bytes(self.take(size), "big", signed=True)

    def text(self):
        end = self.data.index(b"\0", self.at)
        text = self.data[self.at:end]
        self.at = end + 1
        return text.decode("utf-8", "replace")

    def list(self, read):
        return [read() for _ in range(self.number(2))]

    def value(self):
        size = self.number(4)
        return None if size < 0 else self.take(size)


class Postgres:
    """One connection to PostgreSQL. `find(sql, values)` gives a saved answer, and `take`
    also uses it up. The values are None if they are not known, or are part of the text."""

    greeting = b""
    ended = False
    SETTINGS = {
        "server_version": "16.0", "server_encoding": "UTF8", "client_encoding": "UTF8", "DateStyle": "ISO, MDY", "integer_datetimes": "on",
        "standard_conforming_strings": "on", "TimeZone": "UTC", "is_superuser": "off", "in_hot_standby": "off", "default_transaction_read_only": "off",
    }

    def __init__(self, find, take, settings):
        self.find, self.take, self.settings = find, take, dict(self.SETTINGS, **settings)
        self.rest, self.begun, self.state, self.ignoring = b"", False, b"I", False
        self.statements, self.portals, self.out = {}, {}, []

    @staticmethod
    def number(value, size=2):
        return value.to_bytes(size, "big", signed=value < 0)

    @staticmethod
    def string(text):
        return text.encode("utf-8", "replace") + b"\0"

    def send(self, kind, *parts):
        body = b"".join(parts)
        self.out.append(kind.encode() + self.number(len(body) + 4, 4) + body)

    def hear(self, data):
        """What the database says to these bytes."""
        self.rest += data
        while len(self.rest) >= 5:
            end = int.from_bytes(self.rest[:4], "big") if not self.begun else int.from_bytes(self.rest[1:5], "big") + 1
            if end > len(self.rest):
                break
            message, self.rest = self.rest[:end], self.rest[end:]
            if self.begun:
                self.read(chr(message[0]), message[5:])
            elif message[4:6] == b"\x04\xd2":
                # Encryption is not needed inside one computer.
                self.out.append(b"N")
            else:
                self.begun = True
                self.send("R", self.number(0, 4))
                for name, value in self.settings.items():
                    self.send("S", self.string(name), self.string(value))
                self.send("K", self.number(1, 4), self.number(1, 4))
                self.send("Z", self.state)
        said, self.out = b"".join(self.out), []
        return said

    def fail(self, fields):
        if self.state == b"T":
            self.state = b"E"
        fields = dict({"S": "ERROR", "V": "ERROR"}, **fields)
        self.send("E", *[name.encode() + self.string(str(text)) for name, text in fields.items()], b"\0")
        return False

    def unknown(self, sql):
        return self.fail({"C": "XX000", "M": "Repro has no saved answer for this query: " + sql})

    def control(self, sql):
        """The answer to a statement that only controls the connection."""
        word = sql.split()[0].upper()
        if word in ("BEGIN", "START"):
            self.state = b"T"
        elif word in ("COMMIT", "END", "ROLLBACK", "ABORT") and not re.match(r"\s*rollback\s+(work\s+|transaction\s+)?to\b", sql, re.I):
            undone, self.state = self.state == b"E", b"I"
            return "ROLLBACK" if undone or word == "ABORT" else "COMMIT" if word == "END" else word
        elif word == "ROLLBACK" and self.state == b"E":
            self.state = b"T"
        return {"START": "START TRANSACTION", "SELECT": "SELECT 1"}.get(word, word)

    def describe(self, columns, formats=None):
        parts = []
        for i, (name, kind, *form) in enumerate(columns):
            form = form[0] if form else 0
            if formats is not None:
                form = formats[0] if len(formats) == 1 else formats[i] if i < len(formats) else 0
            parts += [self.string(name), bytes(6), self.number(kind, 4), self.number(-1), self.number(-1, 4), self.number(form)]
        self.send("T", self.number(len(columns)), *parts)

    def answer(self, sql, values, described):
        saved = self.take(sql, values)
        zone = ZONE.search(sql)
        if zone:
            # psycopg shows times in this zone.
            zone = zone.group(1) or zone.group(2)
            zone = zone.strip("'") if zone[0] == "'" else (values or [None])[0]
            self.send("S", self.string("TimeZone"), self.string(zone or "UTC"))
        if saved is None and is_control(sql):
            # It can be several, such as `BEGIN; SET LOCAL ...`.
            for part in filter(str.strip, sql.split(";")):
                self.send("C", self.string(self.control(part)))
            return True
        if saved is None:
            return self.unknown(sql)
        for part in saved.get("sets", []):
            if part["columns"] and not described:
                self.describe(part["columns"])
            for row in part["rows"]:
                cells = [None if cell is None else cell.encode("utf-8") if isinstance(cell, str) else from_base64(cell) for cell in row]
                self.send("D", self.number(len(cells)), *[self.number(-1, 4) if cell is None else self.number(len(cell), 4) + cell for cell in cells])
            if part.get("tag") in ("I", "s"):
                self.send(part["tag"])
            else:
                self.send("C", self.string(part.get("tag", "")))
        return self.fail(saved["error"]["fields"]) if "error" in saved else True

    def read(self, kind, body):
        parts = Parts(body)
        if kind == "S":
            self.ignoring = False
            self.send("Z", self.state)
        elif self.ignoring:
            return
        elif kind == "Q":
            self.answer(parts.text(), None, False)
            self.send("Z", self.state)
        elif kind == "P":
            name = parts.text()
            self.statements[name] = parts.text()
            self.send("1")
        elif kind == "B":
            import base64

            portal, sql = parts.text(), self.statements.get(parts.text(), "")
            formats = parts.list(lambda: parts.number(2))
            values = [
                None if value is None
                else base64.b64encode(value).decode("ascii") if (formats[0] if len(formats) == 1 else formats[i] if i < len(formats) else 0)
                else value.decode("utf-8", "replace")
                for i, value in enumerate(parts.list(parts.value))
            ]
            self.portals[portal] = sql, values, parts.list(lambda: parts.number(2))
            self.send("2")
        elif kind == "D":
            is_statement, name = parts.take(1) == b"S", parts.text()
            sql, values, formats = (self.statements.get(name, ""), None, [0]) if is_statement else self.portals.get(name, ("", [], [0]))
            saved = self.find(sql, values)
            if saved is None and not is_control(sql):
                self.take(sql, values)
                self.ignoring = True
                return self.unknown(sql)
            if saved and "error" in saved and not saved.get("sets") and (not is_statement or "types" not in saved):
                self.take(sql, values)
                self.ignoring = True
                return self.fail(saved["error"]["fields"])
            if is_statement:
                types = (saved or {}).get("types", [])
                self.send("t", self.number(len(types)), *[self.number(kind, 4) for kind in types])
            columns = saved["sets"][0]["columns"] if saved and saved.get("sets") else []
            self.describe(columns, formats) if columns else self.send("n")
        elif kind == "E":
            sql, values, _ = self.portals.get(parts.text(), ("", [], []))
            self.ignoring = not self.answer(sql, values, True)
        elif kind == "C":
            self.send("3")
        elif kind == "X":
            self.ended = True


class MySQL:
    """One connection to MySQL or MariaDB. `take(sql)` gives a saved answer."""

    ended = False
    SETTINGS = {
        "sql_mode": "ONLY_FULL_GROUP_BY,STRICT_TRANS_TABLES,NO_ZERO_IN_DATE,NO_ZERO_DATE,ERROR_FOR_DIVISION_BY_ZERO,NO_ENGINE_SUBSTITUTION",
        "transaction_isolation": "REPEATABLE-READ", "tx_isolation": "REPEATABLE-READ", "lower_case_table_names": "0", "version": "8.0.36",
        "time_zone": "SYSTEM", "character_set_client": "utf8mb4", "collation_connection": "utf8mb4_general_ci",
    }
    # It speaks first. Any password is right.
    greeting = b"".join([
        b"\x0a8.0.36-repro\0", bytes([1, 0, 0, 0]), b"r" * 8, b"\0", (0xA20F).to_bytes(2, "little"), b"\xff", bytes([2, 0]),
        (0x3F).to_bytes(2, "little"), bytes([21]), bytes(10), b"r" * 12 + b"\0", b"mysql_native_password\0",
    ])
    greeting = len(greeting).to_bytes(3, "little") + b"\0" + greeting

    def __init__(self, take):
        self.take = take
        self.rest, self.begun, self.status, self.out, self.turn = b"", False, 2, [], 0

    def send(self, *parts):
        body = b"".join(parts)
        # A longer message comes in several parts.
        while True:
            part, body = body[:0xFFFFFF], body[0xFFFFFF:]
            self.out.append(len(part).to_bytes(3, "little") + bytes([self.turn % 256]) + part)
            self.turn += 1
            if len(part) < 0xFFFFFF:
                return

    @staticmethod
    def size(number):
        for limit, first, length in ((251, b"", 1), (1 << 16, b"\xfc", 2), (1 << 24, b"\xfd", 3)):
            if number < limit:
                return first + number.to_bytes(length, "little")
        return b"\xfe" + number.to_bytes(8, "little")

    def text(self, value):
        return self.size(len(value)) + value

    def okay(self, changed=0, id=0, more=0):
        self.send(b"\0", self.size(max(changed, 0)), self.size(id), (self.status | more).to_bytes(2, "little"), bytes(2))

    def end(self, more=0):
        self.send(b"\xfe", bytes(2), (self.status | more).to_bytes(2, "little"))

    def fail(self, message, code=1105, state="HY000"):
        self.send(b"\xff", int(code).to_bytes(2, "little"), b"#", (state or "HY000").encode()[:5].ljust(5), message.encode("utf-8"))

    def hear(self, data):
        self.rest += data
        while len(self.rest) >= 4:
            end = int.from_bytes(self.rest[:3], "little") + 4
            if end > len(self.rest):
                break
            message, self.turn = self.rest[4:end], self.rest[3] + 1
            self.rest = self.rest[end:]
            if not self.begun:
                self.begun = True
                self.okay()
            elif message[:1] == b"\x03":
                self.ask(message[1:].decode("utf-8", "replace"))
            elif message[:1] == b"\x01":
                self.ended = True
            elif message[:1] in (b"\x02", b"\x0e", b"\x11", b"\x1f"):
                # Another database, a ping, another user and a reset.
                self.okay()
            elif message[:1] == b"\x1b":
                self.end()
            elif message[:1] == b"\x16":
                self.take(message[1:].decode("utf-8", "replace"))
                self.fail("Repro has no saved answers for prepared statements")
        said, self.out = b"".join(self.out), []
        return said

    def ask(self, sql):
        saved = self.take(sql)
        if saved is None and is_control(sql):
            word = sql.split()[0].lower()
            self.status = 3 if word in ("begin", "start") else 2 if word in ("commit", "rollback") else self.status
            return self.okay()
        setting = re.match(r"\s*select\s+@@(?:session\.|global\.)?(\w+)\s*;?\s*$", sql, re.I)
        if saved is None and setting and setting.group(1).lower() in self.SETTINGS:
            # Another library, or another version of it, asks this on its own.
            saved = {"sets": [{"columns": [["@@" + setting.group(1), 253, 0, 0]], "rows": [[self.SETTINGS[setting.group(1).lower()]]]}]}
        if saved is None:
            return self.fail("Repro has no saved answer for this query: " + sql)
        if "error" in saved:
            return self.fail(saved["error"]["message"], **saved["error"]["fields"])
        sets = saved.get("sets") or [{"columns": []}]
        for i, part in enumerate(sets):
            # Whether there are more results.
            more = 8 if i + 1 < len(sets) else 0
            if not part["columns"]:
                self.okay(part.get("changed", 0), part.get("id", 0), more)
                continue
            self.send(self.size(len(part["columns"])))
            for at, (name, kind, flags, digits) in enumerate(part["columns"]):
                name = name.encode("utf-8")
                is_text = kind in (15, 245, 247, 248, 249, 250, 251, 252, 253, 254) and not any(isinstance(row[at], dict) for row in part["rows"])
                self.send(
                    self.text(b"def"), b"\0" * 3, self.text(name), self.text(name), b"\x0c", (255 if is_text else 63).to_bytes(2, "little"),
                    (1 << 24).to_bytes(4, "little"), bytes([kind]), (flags & 0xFFFF).to_bytes(2, "little"), bytes([digits]), bytes(2))
            self.end()
            for row in part["rows"]:
                self.send(*[b"\xfb" if cell is None else self.text(cell.encode("utf-8") if isinstance(cell, str) else from_base64(cell)) for cell in row])
            self.end(more)


# ---- Inside the app ------------------------------------------------------------


def after_import(patches):
    """Call each function with its module once the app has loaded it."""

    class Finder:
        @staticmethod
        def find_spec(name, path=None, target=None):
            patch = patches.pop(name, None)
            if not patch:
                return None
            for finder in sys.meta_path:
                spec = finder.find_spec(name, path, target) if finder is not Finder and hasattr(finder, "find_spec") else None
                if spec:
                    break
            else:
                return None
            load = getattr(spec.loader, "exec_module", None)

            def exec_module(module):
                load(module)
                # Modules from one zip file share their loader.
                if module.__name__ == name:
                    patch(module)

            if load:
                spec.loader.exec_module = exec_module
            return spec

    for name in [name for name in patches if name in sys.modules]:
        patches.pop(name)(sys.modules[name])
    sys.meta_path.insert(0, Finder)


def is_local(host):
    host = str(host or "").strip("[]").lower()
    return host in ("", "localhost", "::", "::1", "0.0.0.0") or host.startswith("127.")


def error_from(saved):
    """The error a library got, by the name of its class."""
    import builtins
    import socket

    kind = getattr(builtins, saved.get("name", ""), None) or getattr(socket, saved.get("name", ""), None)
    if not (isinstance(kind, type) and issubclass(kind, OSError)):
        kind = ConnectionError
    message = saved.get("message", "")
    return kind(saved["code"], message) if isinstance(saved.get("code"), int) else kind(message)


def describe_error(error):
    """The error as people read it, and the function of the app it came from."""
    import sysconfig

    libraries = tuple(
        os.path.normcase(os.path.realpath(path)) + os.sep
        for name, path in sysconfig.get_paths().items() if name in ("stdlib", "platstdlib", "purelib", "platlib") and path
    )

    def is_own_code(file):
        path = os.path.normcase(os.path.realpath(file))
        return not (
            file.startswith("<") or file == __file__ or os.path.basename(file) == "sitecustomize.py" or "site-packages" in path
            or "dist-packages" in path or path.startswith(libraries))

    while len(getattr(error, "exceptions", None) or ()) == 1:
        error = error.exceptions[0]
    trace, function = error.__traceback__, None
    while trace:
        if is_own_code(trace.tb_frame.f_code.co_filename):
            function = trace.tb_frame.f_code.co_name
        trace = trace.tb_next
    try:
        message = str(error)
    except Exception:
        message = "<no readable message>"
    # Without the module of the class, which changes when the class moves.
    text = type(error).__qualname__ + (": " + message if message else "")
    return text + (" (in {})".format(function) if function and function != "<module>" else "")


def watch_errors(noted):
    """Call `noted` with each error the app handles. Returns a function for more
    errors, and what to do with modules once they are loaded."""
    import logging

    def note(error):
        if not isinstance(error, BaseException) or getattr(error, "_repro_seen", False):
            return
        try:
            error._repro_seen = True
        except Exception:
            pass
        noted(describe_error(error))

    handle = logging.Logger.handle

    def watched(self, record):
        if record.levelno >= logging.ERROR and record.exc_info:
            note(record.exc_info[1] if isinstance(record.exc_info, tuple) else record.exc_info)
        return handle(self, record)

    logging.Logger.handle = watched

    def patch_socketserver(module):
        print_error = module.BaseServer.handle_error

        def handle_error(self, request, client_address):
            note(sys.exc_info()[1])
            return print_error(self, request, client_address)

        module.BaseServer.handle_error = handle_error

    def patch_wsgiref(module):
        log_exception = module.BaseHandler.log_exception

        def log_failure(self, exc_info):
            note(exc_info[1])
            return log_exception(self, exc_info)

        module.BaseHandler.log_exception = log_failure

    def patch_flask(module):
        # With its debugger on, Flask doesn't log the error.
        handle_exception = module.Flask.handle_exception

        def handle_error(self, error):
            note(error)
            return handle_exception(self, error)

        module.Flask.handle_exception = handle_error

    def patch_bottle(module):
        # It prints the error and answers with this one.
        start = module.HTTPError.__init__

        def init(self, status=None, body=None, exception=None, *args, **options):
            note(exception)
            start(self, status, body, exception, *args, **options)

        module.HTTPError.__init__ = init

    return note, {
        "wsgiref.handlers": patch_wsgiref, "flask.app": patch_flask, "bottle": patch_bottle, "socketserver": patch_socketserver,
    }


def install(here=False):
    """Take over the app's requests, and send it the saved one once it listens.
    `here` is for a browser: see below."""
    import asyncio
    import functools
    import http.client
    import io
    import socket
    import socketserver
    import threading
    import time
    import types
    import weakref
    from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

    log_file = os.environ.get("REPRO_API_LOG")
    show = os.environ.get("REPRO_API_SHOW") == "1"
    with open(RECORDING, encoding="utf-8") as file:
        saved = json.load(file)
    # Programs the app starts must not get the request again.
    send = None if os.environ.get("REPRO_API_SENT") else saved.get("send")
    if send:
        send = fill(send)
    # Set if every answer is saved, so that nothing real on this computer may be reached either.
    alone = bool(send) and saved.get("alone", False)
    lock = threading.RLock()

    def log(entry):
        if log_file:
            with lock, open(log_file, "a", encoding="utf-8") as file:
                file.write(json.dumps(entry) + "\n")

    def say(text):
        if show:
            sys.stderr.write("[repro] {}\n".format(text))
            sys.stderr.flush()

    # ---- Saved answers ------------------------------------------------------

    def place(request, whole=True):
        """A running app often has another address for the same API."""
        url = request["url"] if whole else re.sub(r"^\w+://[^/?]*", "", request["url"])
        return json.dumps(dict(request, url=url), sort_keys=True)

    answers = {}
    failed = {}
    schemes = {}
    for index, entry in enumerate(saved["requests"]):
        entry["index"] = index
        request = entry["request"]
        if "sql" in request:
            continue
        if request["method"] == "CONNECT":
            failed[request["url"]] = entry
            continue
        answers.setdefault(place(request), []).append(entry)
        answers.setdefault(place(request, False), answers[place(request)])
        scheme, _, rest = request["url"].partition("://")
        schemes[rest.partition("/")[0]] = scheme

    def answer_to(method, url, headers, body):
        request = describe(method, url, headers, body)
        name = "{} {}".format(method, request["url"])
        with lock:
            found = answers.get(place(request)) or answers.get(place(request, False))
            if not found:
                log({"missed": name})
                say("{} has no saved answer".format(name))
                return None
            # The answers to the same request come in order, and the last one repeats.
            entry = found.pop(0) if len(found) > 1 else found[0]
        log({"index": entry["index"]})
        answer = entry["answer"]
        say("{} -> {}".format(name, answer.get("status") or answer["error"].get("message", "no answer")))
        return answer

    def body_of(answer):
        import base64

        if "base64" in answer:
            return base64.b64decode(answer["base64"])
        text = json.dumps(answer["json"]) if "json" in answer else answer.get("text", "")
        return text.encode("utf-8")

    class Answers(BaseHTTPRequestHandler):
        """Stands in for one API on this computer."""

        protocol_version = "HTTP/1.1"

        def __getattr__(self, name):
            if name.startswith("do_"):
                return self.reply
            raise AttributeError(name)

        def log_message(self, *_):
            pass

        def reply(self):
            if "chunked" in self.headers.get("Transfer-Encoding", ""):
                data, size = b"", 1
                while size:
                    line = self.rfile.readline()
                    size = int(line.split(b";")[0], 16)
                    data += line + self.rfile.read(size + 2)
                body = dechunk(data)
            else:
                body = self.rfile.read(int(self.headers.get("Content-Length") or 0))
            answer = answer_to(self.command, self.server.origin + self.path, self.headers.items(), body)
            self.close_connection = True
            if not answer:
                return
            if "error" in answer:
                # The app waited until it gave up.
                if "timed out" in answer["error"].get("message", "").lower() or "Timeout" in answer["error"].get("name", ""):
                    self.request.slow = True if here else self.rfile.read(1)
                return
            content = body_of(answer)
            self.send_response_only(answer["status"], answer.get("statusText") or None)
            for name, value in answer.get("headers", []):
                self.send_header(name, value)
            if answer.get("gzip"):
                import gzip

                content = gzip.compress(content)
                self.send_header("Content-Encoding", "gzip")
            if answer["status"] not in (204, 304):
                self.send_header("Content-Length", str(len(content)))
            self.send_header("Connection", "close")
            self.end_headers()
            if self.command != "HEAD" and answer["status"] not in (204, 304):
                self.wfile.write(content)

    class Server(ThreadingHTTPServer):
        daemon_threads = True

        def handle_error(self, request, client_address):
            """The app hung up."""

    servers = {}
    own_ports = {}
    real_connect = socket.socket.connect
    real_create = socket.create_connection
    real_listen = socket.socket.listen
    real_bind = socket.socket.bind

    def stand_in(host, port):
        """The port here that answers for a host. Raises what the app got if it could not connect."""
        if is_local(host) and port in own_ports:
            return own_ports[port]
        name = "{}:{}".format(host, port)
        scheme = schemes.get(name) or schemes.get(host if port in (80, 443) else name) or ("https" if port == 443 else "http")
        origin = "{}://{}".format(scheme, host if port == {"http": 80, "https": 443}[scheme] else name)
        if origin in failed:
            entry = failed[origin]
            log({"index": entry["index"]})
            say("{} -> {}".format(origin, entry["answer"]["error"].get("message")))
            raise error_from(entry["answer"]["error"])
        return serve(origin, Answers)

    def serve(origin, handler):
        with lock:
            if origin not in servers:
                server = Server(("127.0.0.1", 0), handler)
                server.origin = origin
                threading.Thread(target=server.serve_forever, daemon=True).start()
                servers[origin] = server.server_port
            return servers[origin]

    def create_connection(address, timeout=socket._GLOBAL_DEFAULT_TIMEOUT, *_, **__):
        return real_create(("127.0.0.1", stand_in(*address[:2])), timeout)

    connect_http = http.client.HTTPConnection.connect

    def connect(self):
        if not getattr(self, "repro_own", False):
            self._create_connection = create_connection
        connect_http(self)

    http.client.HTTPConnection.connect = connect
    if hasattr(http.client, "HTTPSConnection"):
        http.client.HTTPSConnection.connect = connect

    def patch_urllib3(module):
        module.connection.create_connection = create_connection

        def connect(self):
            module.HTTPConnection.connect(self)
            self.is_verified = True

        module.HTTPSConnection.connect = connect

    def patch_httpx(module):
        import httpx

        def respond(request, body):
            answer = answer_to(request.method, str(request.url), list(request.headers.multi_items()), body)
            if not answer:
                raise httpx.ConnectError("Repro has no saved answer for this request", request=request)
            if "error" in answer:
                kind = getattr(httpx, answer["error"].get("name", ""), httpx.ConnectError)
                raise kind(answer["error"].get("message", ""), request=request)
            return httpx.Response(
                answer["status"], headers=[tuple(pair) for pair in answer.get("headers", [])], content=body_of(answer), request=request)

        def is_own(request):
            return is_local(request.url.host) and request.url.port in own_ports

        real, real_async = module.HTTPTransport.handle_request, module.AsyncHTTPTransport.handle_async_request

        def handle_request(self, request):
            return real(self, request) if is_own(request) else respond(request, request.read())

        async def handle_async_request(self, request):
            return await real_async(self, request) if is_own(request) else respond(request, await request.aread())

        module.HTTPTransport.handle_request = handle_request
        module.AsyncHTTPTransport.handle_async_request = handle_async_request

    def patch_aiohttp(module):
        async def create(self, request, traces, timeout):
            try:
                port = stand_in(request.url.host, request.url.port)
            except OSError as error:
                raise module.ClientConnectorError(request.connection_key, error) from error
            loop = asyncio.get_running_loop()
            _, protocol = await loop.create_connection(self._factory, "127.0.0.1", port)
            return protocol

        module.TCPConnector._create_connection = create

    # ---- Databases ----------------------------------------------------------

    queries = {}
    for entry in saved["requests"]:
        if "sql" in entry["request"]:
            queries.setdefault(entry["request"].get("kind", "postgres"), []).append(entry)

    def pick(found):
        """The saved answers come in order, and the last one repeats."""
        return next((entry for entry in found if not entry.get("used")), found[-1] if found else None)

    def find_query(kind, sql, values):
        """The same values come first. Others still count, because times, random ids and
        removed tokens differ on every run."""
        text = SECRET_TEXT.sub(HIDDEN, " ".join(sql.split()))
        known = [entry for entry in queries.get(kind, []) if entry["request"]["sql"] != "CONNECT"]
        if values is None:
            whole, shape = fingerprint(text), fingerprint(LITERAL.sub("?", text))
            equal = [entry for entry in known if entry["request"].get("text", whole if entry["request"]["sql"] == text else None) == whole]
            alike = [entry for entry in known if entry["request"].get("shape") == shape or entry["request"]["sql"] == text]
        else:
            wanted = [value if value is None else fingerprint(value, 8) for value in values]
            alike = [
                entry for entry in known if entry["request"]["sql"] == text and len(entry["request"]["values"]) == len(wanted)
                and all((old is None) == (new is None) for old, new in zip(entry["request"]["values"], wanted))
            ]
            equal = [entry for entry in alike if entry["request"]["values"] == wanted]
        return pick(equal) or pick(alike)

    def take_query(kind, sql, values=None):
        with lock:
            entry = find_query(kind, sql, values)
            if entry:
                entry["used"] = True
        name = SECRET_TEXT.sub(HIDDEN, " ".join((sql if values is not None else LITERAL.sub("?", sql)).split()))[:200]
        if not entry:
            if not is_control(sql):
                log({"missed": "the database query " + name})
                say("The database query {} has no saved answer".format(name))
            return None
        log({"index": entry["index"]})
        answer = entry["answer"]
        rows = sum(len(part["rows"]) for part in answer.get("sets", []))
        say("{} -> {}".format(name, answer["error"]["message"] if "error" in answer else "1 row" if rows == 1 else "{} rows".format(rows)))
        return answer

    def speaker(kind):
        if kind == "mysql":
            return MySQL(lambda sql: take_query(kind, sql))
        settings = next((entry["answer"].get("settings", {}) for entry in queries[kind] if entry["request"]["sql"] == "CONNECT"), {})
        return Postgres(
            lambda sql, values: (find_query(kind, sql, values) or {}).get("answer"), lambda sql, values: take_query(kind, sql, values), settings)

    class Asked(socketserver.StreamRequestHandler):
        """One connection to a database."""

        def handle(self):
            line = speaker(self.server.origin)
            self.request.sendall(line.greeting)
            while not line.ended:
                data = self.request.recv(65536)
                if not data:
                    return
                self.request.sendall(line.hear(data))

    def database(kind):
        """The port here that answers for a database. None if nothing of it was saved: then
        the app may use a database for tests."""
        if kind not in queries:
            return None
        for entry in queries[kind]:
            if entry["request"]["sql"] == "CONNECT":
                log({"index": entry["index"]})
        return serve(kind, Asked)

    def redirect(kind, change):
        """Send a library to the stand-in, whatever address and encryption the app asks for."""

        def wrap(connect):
            @functools.wraps(connect)
            def call(*args, **options):
                port = database(kind)
                return change(connect, port, *args, **options) if port else connect(*args, **options)

            return call

        return wrap

    def wrap_method(name, wrap):
        def patch(module):
            *path, last = name.split(".")
            holder = module
            for part in path:
                holder = getattr(holder, part)
            setattr(holder, last, wrap(getattr(holder, last)))

        return patch

    LIBPQ = dict(
        host="127.0.0.1", hostaddr="127.0.0.1", user="repro", password="repro", dbname="repro", sslmode="disable", gssencmode="disable", sslrootcert="",
        channel_binding="disable", target_session_attrs="any")

    def patch_psycopg2(module):
        def connect(real, port, dsn, /, *args, **options):
            own = {name: options.pop(name) for name in ("connection_factory", "async", "async_") if name in options}
            return real(module.extensions.make_dsn(**dict(LIBPQ, port=port)), *args, **own)

        module._connect = redirect("postgres", connect)(module._connect)

    def psycopg_parameters(real, port, /, *args, **options):
        found = {name: str(value) for name, value in dict(LIBPQ, port=port).items()}

        async def later():
            return found

        import inspect

        return later() if inspect.iscoroutinefunction(inspect.unwrap(getattr(real, "__func__", real))) else found

    def patch_psycopg(name):
        def patch(module):
            kind = getattr(module, name)
            kind._get_connection_params = redirect("postgres", psycopg_parameters)(kind._get_connection_params)

        return patch

    def asyncpg_address(real, port, /, **options):
        options["addr"] = ("127.0.0.1", port)
        options["params"] = options["params"]._replace(ssl=None)
        return real(**options)

    def at_keywords(**fixed):
        """For a connection whose address is in its keywords, or comes first."""

        def connect(real, port, self, /, *args, **options):
            names = [name for name in inspect.signature(real).parameters if name != "self"]
            options.update(zip(names, args))
            for name in [name for name in options if name.startswith(("ssl", "read_default"))]:
                del options[name]
            return real(self, **dict(options, host="127.0.0.1", port=port, **fixed))

        import inspect

        return connect

    def patch_sqlite(module):
        if "sqlite" not in queries:
            return

        def shown(cell):
            if not isinstance(cell, dict):
                return cell
            import datetime
            import decimal

            (kind, value), = cell.items()
            if kind == "base64":
                return from_base64(cell)
            if kind == "bool":
                return value == "True"
            return decimal.Decimal(value) if kind == "Decimal" else getattr(datetime, kind).fromisoformat(value)

        class Saved:
            """A cursor that gives saved rows. The database behind it is empty."""

            _part = _rows = None

            def _ask(self, run, sql, values):
                self._part = self._rows = None
                values = [values[name] for name in sorted(values)] if isinstance(values, dict) else values
                answer = take_query("sqlite", sql, [value if value is None or isinstance(value, str) else (
                    value.decode("utf-8", "replace") if isinstance(value, bytes) else str(value)) for value in values])
                if answer is None:
                    if is_control(sql):
                        return run()
                    raise module.OperationalError("Repro has no saved answer for this query: " + sql)
                if "error" in answer:
                    error = getattr(module, answer["error"]["fields"].get("name", ""), module.OperationalError)(answer["error"]["message"])
                    error.sqlite_errorcode = answer["error"]["fields"].get("code")
                    raise error
                part = answer["sets"][0]
                if part["columns"]:
                    # `sqlite3.Row` reads the names of the columns from the cursor itself.
                    super().execute("SELECT " + ", ".join('NULL AS "{}"'.format(name.replace('"', '""')) for name, in part["columns"]))
                self._part, self._rows = part, iter([tuple(map(shown, row)) for row in part["rows"]])
                return self

            def execute(self, sql, parameters=()):
                return self._ask(lambda: super(Saved, self).execute(sql, parameters), sql, parameters)

            def executemany(self, sql, parameters):
                parameters = list(parameters)
                return self._ask(lambda: super(Saved, self).executemany(sql, parameters), sql, parameters)

            def executescript(self, sql):
                return self._ask(lambda: super(Saved, self).executescript(sql), sql, ())

            @property
            def description(self):
                return super().description if self._part is None or self._part["columns"] else None

            @property
            def rowcount(self):
                return super().rowcount if self._part is None else self._part.get("changed", -1)

            @property
            def lastrowid(self):
                return super().lastrowid if self._part is None else self._part.get("id")

            def __next__(self):
                if self._rows is None:
                    return super().__next__()
                row = next(self._rows)
                return self.row_factory(self, row) if self.row_factory else row

            def fetchone(self):
                return next(self, None)

            def fetchmany(self, size=None):
                import itertools

                return list(itertools.islice(self, self.arraysize if size is None else size))

            def fetchall(self):
                return list(self)

        @functools.lru_cache(None)
        def with_saved(factory):
            return type(factory.__name__, (Saved, factory), {})

        class Connected:
            def cursor(self, factory=module.Cursor):
                return super().cursor(with_saved(factory) if isinstance(factory, type) else factory)

            def execute(self, *args):
                return self.cursor().execute(*args)

            def executemany(self, *args):
                return self.cursor().executemany(*args)

            def executescript(self, *args):
                return self.cursor().executescript(*args)

        connect = module.connect

        @functools.wraps(connect)
        def connect_saved(database, *args, **options):
            if ":memory:" in str(database) or "mode=memory" in str(database) or str(database) == "":
                return connect(database, *args, **options)
            for entry in queries["sqlite"]:
                if entry["request"]["sql"] == "CONNECT":
                    log({"index": entry["index"]})
            args = list(args)
            factory = args.pop(4) if len(args) > 4 else options.pop("factory", module.Connection)
            args[4:4], options = [type(factory.__name__, (Connected, factory), {})] if len(args) > 3 else [], dict(options)
            if len(args) < 5:
                options["factory"] = type(factory.__name__, (Connected, factory), {})
            return connect(":memory:", *args, **options)

        for holder in (module, sys.modules.get("sqlite3")):
            if holder is not None:
                holder.connect = connect_saved

    # ---- Every other connection ---------------------------------------------

    def refuse(host, port):
        log({"missed": "a connection to {}:{}".format(host, port)})
        say("The connection to {}:{} was refused".format(host, port))
        return "Repro has no saved answers of {}:{}".format(host, port)

    # What this process listens on, with the stand-ins.
    here_ports = set()

    def connect_socket(real):
        def connect(self, address):
            if isinstance(address, tuple) and not (is_local(address[0]) and (not alone or address[1] in here_ports)):
                raise ConnectionRefusedError(refuse(*address[:2]))
            return real(self, address)

        return connect

    socket.socket.connect = connect_socket(real_connect)
    socket.socket.connect_ex = connect_socket(socket.socket.connect_ex)
    find_address = socket.getaddrinfo

    def getaddrinfo(host, port, *args, **options):
        name = host.decode() if isinstance(host, bytes) else host
        if name and not is_local(name) and name.lower() != socket.gethostname().lower() and not re.match(r"[\d.]+$|.*:", name):
            raise socket.gaierror(socket.EAI_NONAME, refuse(name, port))
        return find_address(host, port, *args, **options)

    socket.getaddrinfo = getaddrinfo

    # ---- The answer of the app -----------------------------------------------

    def sent_body(request):
        body = request.get("body") or ""
        return from_base64({"base64": body}) if request.get("encoding") == "base64" else body.encode("utf-8")

    def report(request, status, text):
        own = {"status": status}
        data = read_json(text)
        own.update({"text": text[:2000]} if data is None else {"json": hide_data(data)})
        found = notes()
        if found:
            own["caught"] = found[0]
        address = "http://localhost" + hide_url(request["name"])
        log({"own": {"request": {"method": request["method"], "url": address}, "answer": own}})
        # A page about the error says nothing new.
        text = "" if text.lstrip().startswith("<") else " ".join(text.split())[:200]
        say("{} {} -> {} {}".format(request["method"], address, status, text).rstrip())
        for error in found[:1]:
            say(error)

    def notes():
        """Errors of this process, or of another one that belongs to the app."""
        if caught or not log_file or not os.path.exists(log_file):
            return caught
        with open(log_file, encoding="utf-8") as file:
            entries = [json.loads(line) for line in file if line.endswith("\n")]
        return [entry["caught"] for entry in entries if "caught" in entry]

    # ---- Errors that the app handles ----------------------------------------

    caught = []

    def add_error(text):
        caught.append(text)
        # The request may be answered by another process.
        log({"caught": text})

    note, error_patches = watch_errors(add_error)

    # ---- Without sockets, threads and other processes ------------------------
    #
    # A browser has none of them. So connections are pairs of buffers here, a thread
    # runs at once, and a server gets the saved request handed over by a function.

    talkers = {}

    class Piece:
        """One side of a connection: what was sent to it is there, and it notes the answer."""

        def __init__(self, data):
            self.data, self.said, self.slow = data, b"", False

        def makefile(self, *_, **__):
            return io.BytesIO(self.data)

        def sendall(self, data):
            self.said += bytes(data)

        def __getattr__(self, name):
            if name.startswith("__"):
                raise AttributeError(name)
            return lambda *_, **__: None

    def is_whole(data):
        """Whether an HTTP request has arrived."""
        head, end, body = data.partition(b"\r\n\r\n")
        length = re.search(rb"\r\ncontent-length: *(\d+)", head, re.I)
        if re.search(rb"\r\ntransfer-encoding: *chunked", head, re.I):
            return body.endswith(b"0\r\n\r\n")
        return bool(end) and len(body) >= int(length.group(1) if length else 0)

    class HttpLine:
        greeting, ended = b"", False

        def __init__(self, origin):
            self.origin, self.asked = origin, b""

        def hear(self, data):
            self.asked += data
            if not is_whole(self.asked):
                return b""
            piece, self.asked = Piece(self.asked), b""
            Answers(piece, ("127.0.0.1", 1), self)
            if piece.slow:
                raise socket.timeout("timed out")
            return piece.said

    class Memory:
        """Stands in for `socket.socket`. It only reaches the saved answers."""

        _io_refs = 0

        def __init__(self, family=-1, type=-1, proto=-1, fileno=None):
            self.family = socket.AF_INET if family == -1 else family
            self.type, self.proto = socket.SOCK_STREAM if type == -1 else type, 0
            self.address, self.line, self.sent, self.come = ("127.0.0.1", 0), None, b"", b""

        def connect(self, address):
            port = address[1] if isinstance(address, tuple) else None
            if port not in talkers:
                raise ConnectionRefusedError(refuse(*address[:2]) if isinstance(address, tuple) else "Repro can't connect to " + str(address))
            self.peer = address
            self.line = talkers[port]()
            self.come = self.line.greeting

        def connect_ex(self, address):
            self.connect(address)
            return 0

        def sendall(self, data, *_):
            self.sent += bytes(data)

        def send(self, data, *_):
            self.sendall(data)
            return len(data)

        def recv(self, size, *_):
            if self.sent and self.line:
                sent, self.sent = self.sent, b""
                self.come += self.line.hear(sent)
            data, self.come = self.come[:size], self.come[size:]
            return data

        def recv_into(self, buffer, size=0, *_):
            data = self.recv(size or len(buffer))
            buffer[:len(data)] = data
            return len(data)

        makefile = socket.socket.makefile

        def _decref_socketios(self):
            pass

        def bind(self, address):
            self.address = address

        def listen(self, *_):
            if send and "socketserver" not in sys._getframe(1).f_globals.get("__name__", ""):
                say("Repro can't start this server inside a browser. Download the project to run it")
                raise Ended(1)

        def getsockname(self):
            return self.address

        def getpeername(self):
            return self.peer

        def fileno(self):
            return -1

        def getsockopt(self, *_):
            return 0

        def gettimeout(self):
            return None

        def _nothing(self, *_, **__):
            return None

        close = shutdown = settimeout = setblocking = setsockopt = detach = set_inheritable = _nothing

        def __enter__(self):
            return self

        def __exit__(self, *_):
            return None

    def serve_here(origin, handler):
        if origin not in servers:
            servers[origin] = port = 20001 + len(servers)
            talkers[port] = lambda: HttpLine(origin) if handler is Answers else speaker(origin)
        return servers[origin]

    class Wire(asyncio.Transport if here else object):
        """A connection of an asyncio library. It gets its answers right away."""

        def __init__(self, protocol, line):
            super().__init__()
            self.protocol, self.line, self.loop, self.closed, self.said = protocol, line, asyncio.get_running_loop(), False, b""
            protocol.connection_made(self)

        def write(self, data):
            if self.line:
                self.loop.call_soon(self.answer, bytes(data))
            else:
                self.said += bytes(data)

        def writelines(self, parts):
            self.write(b"".join(parts))

        def answer(self, data):
            try:
                said = self.line.hear(data)
            except OSError as error:
                return self.lose(error)
            if said and not self.closed:
                self.protocol.data_received(said)
            if self.line.ended or said and isinstance(self.line, HttpLine):
                self.close()

        def lose(self, error=None):
            if not self.closed:
                self.closed = True
                self.loop.call_soon(self.protocol.connection_lost, error)

        def close(self):
            self.lose()

        abort = close

        def is_closing(self):
            return self.closed

        def can_write_eof(self):
            return False

        def get_extra_info(self, name, default=None):
            return ("127.0.0.1", 1) if name in ("peername", "sockname") else default

        def _nothing(self, *_, **__):
            return None

        pause_reading = resume_reading = set_write_buffer_limits = set_protocol = _nothing

        def is_reading(self):
            return True

        def get_write_buffer_size(self):
            return 0

    class Loop(asyncio.BaseEventLoop if here else object):
        """Runs tasks and timers. There is nothing else to wait for, so its clock jumps to the next timer."""

        ahead, end = 0, None

        def time(self):
            return time.monotonic() + self.ahead

        def _run_once(self):
            # A turn can start inside of another one, so there may be less to do than it looked.
            import heapq

            while self._scheduled:
                timer = self._scheduled[0]
                left = timer.when() - self.time()
                if not timer.cancelled() and left > 0 and (self._ready or self._stopping):
                    break
                heapq.heappop(self._scheduled)
                timer._scheduled = False
                if not timer.cancelled():
                    self.ahead += max(left, 0)
                    self._ready.append(timer)
            if not self._ready and not self._stopping:
                raise RuntimeError("The app waits for something that a browser can't give it.")
            for _ in range(len(self._ready)):
                handle = self._ready.popleft() if self._ready else None
                if handle and not handle.cancelled():
                    handle._run()

        def run_forever(self):
            super().run_forever()
            if self.end:
                raise self.end

        def wait_inside(self, waiting):
            """Wait in the middle of a task. The other tasks go on."""

            async def wait():
                return await waiting

            now = asyncio.current_task()
            asyncio.tasks._leave_task(self, now)
            task = self.create_task(wait())
            try:
                while not task.done():
                    self._run_once()
            finally:
                asyncio.tasks._enter_task(self, now)
            return task.result()

        def _process_events(self, _):
            pass

        def _write_to_self(self):
            pass

        def add_signal_handler(self, *_):
            pass

        remove_signal_handler = add_signal_handler

        def run_in_executor(self, _, function, *args):
            return asyncio.wrap_future(run_now(function, *args), loop=self)

        async def shutdown_default_executor(self, *_):
            pass

        async def create_connection(self, factory, host=None, port=None, **_):
            if port not in talkers:
                raise ConnectionRefusedError(refuse(host, port))
            protocol = factory()
            return Wire(protocol, talkers[port]()), protocol

    def run_apart(function, *args, **options):
        """Run what belongs in a thread. There it would see no event loop."""
        loop = asyncio._get_running_loop()
        task = asyncio.current_task(loop) if loop else None
        if task:
            asyncio.tasks._leave_task(loop, task)
        asyncio._set_running_loop(None)
        try:
            return function(*args, **options)
        finally:
            asyncio._set_running_loop(loop)
            if task:
                asyncio.tasks._enter_task(loop, task)

    def run_now(function, *args, **options):
        from concurrent.futures import Future

        future = Future()
        try:
            future.set_result(run_apart(function, *args, **options))
        except Exception as error:
            future.set_exception(error)
        return future

    def run_tasks(main, **_):
        """`asyncio.run`"""
        if asyncio._get_running_loop():
            raise RuntimeError("asyncio.run() cannot be called from a running event loop")
        loop = Loop()
        try:
            return loop.run_until_complete(main)
        finally:
            loop.close()

    def request_bytes():
        """The saved request, as it travels."""
        nonlocal send
        request, send = send, None
        body = sent_body(request)
        lines = ["{} {} HTTP/1.1".format(request["method"], request["url"]), "Host: " + (request.get("host") or "localhost")]
        lines += ["{}: {}".format(*pair) for pair in request.get("headers", [])] + ["Content-Length: {}".format(len(body)), "Connection: close"]
        return request, "\r\n".join(lines).encode("latin-1", "replace") + b"\r\n\r\n" + body

    def print_error(error):
        import traceback

        note(error)
        traceback.print_exception(type(error), error, error.__traceback__)

    def finish_bytes(request, data):
        """Read the answer of a server that wrote it itself."""
        status, text = 500, ""
        if data:
            answer = http.client.HTTPResponse(Piece(data), method=request["method"])
            answer.begin()
            status, text = answer.status, answer.read().decode("utf-8", "replace")
        elif not notes():
            say("The app gave no answer")
            raise Ended(1)
        report(request, status, text)
        raise Ended(0)

    def paths(request):
        from urllib.parse import unquote_to_bytes

        path, _, query = request["url"].partition("?")
        return path, unquote_to_bytes(path), query

    def reply_wsgi(app, *_, **__):
        from wsgiref.util import setup_testing_defaults

        request, _ = request_bytes()
        body, (_, path, query) = sent_body(request), paths(request)
        host, _, port = (request.get("host") or "localhost").partition(":")
        environ = {
            "REQUEST_METHOD": request["method"], "SCRIPT_NAME": "", "PATH_INFO": path.decode("latin-1"), "QUERY_STRING": query, "SERVER_NAME": host,
            "SERVER_PORT": port or "80", "HTTP_HOST": request.get("host") or "localhost", "SERVER_PROTOCOL": "HTTP/1.1", "REMOTE_ADDR": "127.0.0.1",
            "CONTENT_LENGTH": str(len(body)), "wsgi.input": io.BytesIO(body), "wsgi.errors": sys.stderr, "wsgi.input_terminated": True,
        }
        for name, value in request.get("headers", []):
            name = name.upper().replace("-", "_")
            environ[name if name == "CONTENT_TYPE" else "HTTP_" + name] = value
        setup_testing_defaults(environ)
        started, said = [], []

        def start_response(status, headers, error=None):
            started[:] = [int(status[:3])]
            return said.append

        try:
            answer = app(environ, start_response)
            said.extend(answer)
            if hasattr(answer, "close"):
                answer.close()
        except Exception as error:
            print_error(error)
            started, said = [500], []
        report(request, started[0] if started else 500, b"".join(said).decode("utf-8", "replace"))
        raise Ended(0)

    async def ask_asgi(app):
        request, _ = request_bytes()
        body, (raw_path, path, query) = sent_body(request), paths(request)
        state, heard, waiting = {}, asyncio.Queue(), asyncio.Queue()
        heard.put_nowait({"type": "lifespan.startup"})
        life = asyncio.ensure_future(app({"type": "lifespan", "asgi": {"version": "3.0"}, "state": state}, heard.get, waiting.put))
        first = asyncio.ensure_future(waiting.get())
        await asyncio.wait([life, first], return_when=asyncio.FIRST_COMPLETED)
        if first.done() and first.result()["type"].endswith("failed"):
            print(first.result().get("message", ""), file=sys.stderr)
            say("The app did not start")
            raise Ended(1)
        host, _, port = (request.get("host") or "localhost").partition(":")
        scope = {
            "type": "http", "asgi": {"version": "3.0", "spec_version": "2.3"}, "http_version": "1.1", "method": request["method"], "scheme": "http",
            "path": path.decode("utf-8", "replace"), "raw_path": raw_path.encode(), "query_string": query.encode(), "root_path": "", "state": dict(state),
            "headers": [(b"host", (request.get("host") or "localhost").encode())] + [
                (name.lower().encode("latin-1"), value.encode("latin-1", "replace")) for name, value in request.get("headers", [])
            ] + [(b"content-length", str(len(body)).encode())],
            "client": ("127.0.0.1", 1), "server": (host, int(port or 80)),
        }
        messages, said, status = [{"type": "http.request", "body": body, "more_body": False}], [], []

        async def receive():
            if not messages:
                await asyncio.sleep(3600)
            return messages.pop(0)

        async def answer(message):
            status.append(message.get("status"))
            said.append(message.get("body", b""))

        try:
            await app(scope, receive, answer)
        except Exception as error:
            print_error(error)
            status = status or [500]
        report(request, (status or [500])[0], b"".join(said).decode("utf-8", "replace"))
        for task in (life, first):
            task.cancel()
        await asyncio.wait([life, first], timeout=1)
        raise Ended(0)

    def reply_asgi(app, *_, **__):
        asyncio.run(ask_asgi(app))

    def reply_handler(server, *_, **__):
        """A server of Python's own `socketserver`."""
        request, data = request_bytes()
        piece = Piece(data)
        try:
            server.finish_request(piece, ("127.0.0.1", 1))
        except Exception:
            server.handle_error(piece, ("127.0.0.1", 1))
        finish_bytes(request, piece.said)

    def reply_aiohttp(module):
        async def answer(app):
            app = await app if asyncio.iscoroutine(app) else app
            runner = module.AppRunner(app)
            await runner.setup()
            request, data = request_bytes()
            protocol = runner.server()
            wire = Wire(protocol, None)
            protocol.data_received(data)
            while not wire.closed:
                await asyncio.sleep(0.01)
            finish_bytes(request, wire.said)

        module.run_app = lambda app, *_, **__: asyncio.run(answer(app))

    def patch_tornado(module):
        from tornado import iostream
        from tornado.ioloop import IOLoop

        class Stream(iostream.BaseIOStream):
            """The connection of a request that is here already."""

            def __init__(self, data):
                super().__init__()
                self.data, self.said, self.socket = data, b"", Memory()

            def fileno(self):
                return 0

            def write_to_fd(self, data):
                self.said += bytes(data)
                return len(data)

            def read_from_fd(self, buffer):
                size = min(len(buffer), len(self.data))
                buffer[:size], self.data = self.data[:size], self.data[size:]
                return size or None

            def nothing(self, *_):
                return None

            close_fd = set_nodelay = _add_io_state = nothing

        async def answer(server):
            loop = asyncio.get_running_loop()
            try:
                request, data = request_bytes()
                stream = Stream(data)
                server.handle_stream(stream, ("127.0.0.1", 0))
                while not stream.closed():
                    await asyncio.sleep(0.01)
                finish_bytes(request, stream.said)
            except Ended as end:
                loop.end = end
                loop.stop()

        asked = []

        def listen(self, *_, **__):
            if not asked:
                asked.append(IOLoop.current().asyncio_loop.create_task(answer(self)))

        module.TCPServer.listen = module.TCPServer.start = module.TCPServer.add_sockets = listen
        module.TCPServer.bind = lambda self, *_, **__: None

    def replace(**changes):
        """Give a module or its classes other functions: `Server__run=...`."""

        def patch(module):
            for name, function in changes.items():
                *path, last = name.split("__")
                setattr(functools.reduce(getattr, path, module), last, function)

        return patch

    def patch_hypercorn_here(module):
        from hypercorn.utils import load_application

        def run(config, *_, **__):
            app = load_application(config.application_path, config.wsgi_max_body_size)
            (reply_wsgi if type(app).__name__ == "WSGIWrapper" else reply_asgi)(app.app)

        module.run = run

    def load_uvicorn(server):
        if not server.config.loaded:
            server.config.load()
        return server.config.loaded_app

    class Waiting:
        """What `waitress` starts."""

        def __init__(self, app, *_, **__):
            self.run = lambda: reply_wsgi(app)
            self.print_listen = lambda *_: None

    def patch_anyio(module):
        async def run_sync(function, *args, **_):
            return run_apart(function, *args)

        module.run_sync = run_sync

    def patch_sqlalchemy(module):
        """Its async part switches between two stacks with greenlet. Here it waits inside of the first."""
        if not hasattr(module, "greenlet_spawn") or module.__name__ == "sqlalchemy.util.concurrency" and "sqlalchemy.util._concurrency_py3k" in sys.modules:
            # Version 2.0 keeps the functions in the other one.
            return
        refuse_wait = getattr(module, "await_", None) or module.await_only
        # Whether the code that runs now was started by `greenlet_spawn`, and whether it waited.
        inside = waited = False

        async def spawn(function, *args, _require_await=False, **options):
            nonlocal inside, waited
            before, inside, waited = inside, True, False
            try:
                result = function(*args, **options)
            finally:
                inside = before
            if _require_await and not waited:
                raise module.exc.AwaitRequired("The current operation required an async execution but none was detected.")
            return result

        def wait(waiting):
            nonlocal inside, waited
            if not inside:
                # A common mistake in apps, with its own error.
                return refuse_wait(waiting)
            inside = False
            try:
                return asyncio.get_running_loop().wait_inside(waiting)
            finally:
                inside = waited = True

        own = dict(greenlet_spawn=spawn, in_greenlet=lambda: inside, await_=wait, await_only=wait, await_fallback=wait)
        for name in own:
            if hasattr(module, name):
                setattr(module, name, own[name])

    def patch_pool(name):
        """A pool of psycopg opens its connections in a thread. Here each one is opened when it is asked for."""

        def patch(module):
            pool = getattr(module, name)

            def configured(self, connection):
                connection._pool = self
                return connection

            if name.startswith("Async"):

                async def getconn(self, timeout=None):
                    options = self.kwargs() if callable(self.kwargs) else self.kwargs or {}
                    connection = await self.connection_class.connect(self.conninfo, **options)
                    if self._configure:
                        await self._configure(connection)
                    return configured(self, connection)

                async def putconn(self, connection):
                    await connection.close()

                async def nothing(self, *_, **__):
                    return None
            else:

                def getconn(self, timeout=None):
                    options = self.kwargs() if callable(self.kwargs) else self.kwargs or {}
                    connection = self.connection_class.connect(self.conninfo, **options)
                    if self._configure:
                        self._configure(connection)
                    return configured(self, connection)

                def putconn(self, connection):
                    connection.close()

                def nothing(self, *_, **__):
                    return None

            pool.getconn, pool.putconn = getconn, putconn
            pool.open = pool.close = pool.wait = nothing

        return patch

    def keep_urllib3(module):
        # Its own way out of a browser asks the network.
        module.inject_into_urllib3 = lambda: None

    def stay_here():
        from concurrent.futures import ThreadPoolExecutor

        def start_thread(self):
            # One that runs beside the app would keep it from going on.
            self._repro_done = True
            if not self.daemon:
                run_apart(self.run)

        async def to_thread(function, *args, **options):
            return run_apart(function, *args, **options)

        # In Pyodide this waits for the event loop, which then waits for this.
        time.sleep = lambda seconds: None
        socket.socket = Memory
        socket.getfqdn = lambda name="": name or "localhost"
        socket.getaddrinfo = lambda host, port, *_, **__: [(socket.AF_INET, socket.SOCK_STREAM, 6, "", (host, port))]
        threading.Thread.start = start_thread
        threading.Thread.join = lambda self, timeout=None: None
        threading.Thread.is_alive = lambda self: False
        ThreadPoolExecutor.submit = lambda self, function, *args, **options: run_now(function, *args, **options)
        asyncio.run, asyncio.to_thread = run_tasks, to_thread
        # The loop of the browser itself can't be used to wait for something.
        asyncio.new_event_loop = asyncio.events.new_event_loop = Loop
        shared = []

        def get_event_loop():
            loop = asyncio._get_running_loop()
            if not loop and (not shared or shared[0].is_closed()):
                shared[:] = [Loop()]
            return loop or shared[0]

        asyncio.get_event_loop = asyncio.events.get_event_loop = get_event_loop
        asyncio.set_event_loop = asyncio.events.set_event_loop = lambda loop: shared.__setitem__(slice(None), [loop] if loop else [])
        try:
            import _multiprocessing  # noqa: F401
        except ImportError:
            # Some servers import its locks, even with one process.
            sys.modules["_multiprocessing"] = stand_in = types.ModuleType("_multiprocessing")
            stand_in.SemLock, stand_in.sem_unlink = type("SemLock", (), {"SEM_VALUE_MAX": 2 ** 31 - 1}), lambda name: None
        try:
            import greenlet  # noqa: F401
        except ImportError:
            # Pyodide has no build of it. SQLAlchemy only looks at these.
            sys.modules["greenlet"] = stand_in = types.ModuleType("greenlet")
            stand_in.greenlet, stand_in.getcurrent = type("greenlet", (), {"gr_context": None}), lambda: None
        socketserver.BaseServer.serve_forever = socketserver.BaseServer.handle_request = reply_handler

        async def serve_uvicorn(self, sockets=None):
            await ask_asgi(load_uvicorn(self))

        after_import({
            "anyio.to_thread": patch_anyio, "urllib3.contrib.emscripten": keep_urllib3,
            "sqlalchemy.util._concurrency_py3k": patch_sqlalchemy, "sqlalchemy.util.concurrency": patch_sqlalchemy,
            "psycopg_pool.pool": patch_pool("ConnectionPool"), "psycopg_pool.pool_async": patch_pool("AsyncConnectionPool"),
        })
        after_import({
            "werkzeug.serving": replace(run_simple=lambda host, port, app, *_, **__: reply_wsgi(app)),
            "django.core.servers.basehttp": replace(run=lambda address, port, app, *_, **__: reply_wsgi(app)),
            "waitress.server": replace(create_server=Waiting), "gunicorn.arbiter": replace(Arbiter__run=lambda self: reply_wsgi(self.app.wsgi())),
            "uvicorn.server": replace(Server__run=lambda self, sockets=None: reply_asgi(load_uvicorn(self)), Server__serve=serve_uvicorn),
            "hypercorn.run": patch_hypercorn_here, "quart.app": replace(Quart__run=reply_asgi), "aiohttp.web": reply_aiohttp,
            "tornado.tcpserver": patch_tornado,
        } if send else {})

    if here:
        serve = serve_here
        real_create = socket.create_connection
        stay_here()

    # The app may still load the catcher. It has nothing to do here.
    catcher = types.ModuleType("repro_catch")
    catcher.report = note
    sys.modules["repro_catch"] = catcher

    # ---- One process is enough ----------------------------------------------

    def patch_werkzeug(module):
        run_simple = module.run_simple

        def run(*args, **options):
            args = list(args)
            # `use_reloader` can also be the fourth one.
            if len(args) > 3:
                args[3] = False
            else:
                options["use_reloader"] = False
            return run_simple(*args, **options)

        module.run_simple = run

    def patch_django(module):
        module.run_with_reloader = lambda main, *args, **options: main(*args, **options)

    def patch_uvicorn(module):
        start = module.Config.__init__

        def init(self, *args, **options):
            # uvloop opens its sockets where nothing can be seen.
            options.update(reload=False, workers=1)
            if options.get("loop", "auto") in ("auto", "uvloop"):
                options["loop"] = "asyncio"
            start(self, *args, **options)

        module.Config.__init__ = init

    def patch_hypercorn(module):
        run_config = module.run

        def run(config, *args, **options):
            config.workers, config.use_reloader = 0, False
            if config.worker_class == "uvloop":
                config.worker_class = "asyncio"
            return run_config(config, *args, **options)

        module.run = run

    patches = {
        "urllib3.connection": patch_urllib3, "httpx._transports.default": patch_httpx,
        # Pyodide's own build has them here.
        "httpx._transports": lambda module: "httpx._transports.default" in sys.modules or patch_httpx(module),
        "aiohttp.connector": patch_aiohttp,
        **error_patches,
        "psycopg2": patch_psycopg2, "psycopg.connection": patch_psycopg("Connection"), "psycopg.connection_async": patch_psycopg("AsyncConnection"),
        "asyncpg.connect_utils": wrap_method("_connect_addr", redirect("postgres", asyncpg_address)),
        "pg8000.core": wrap_method("CoreConnection.__init__", redirect("postgres", at_keywords(unix_sock=None, sock=None, ssl_context=None))),
        "pymysql.connections": wrap_method("Connection.__init__", redirect("mysql", at_keywords(unix_socket=None))),
        "aiomysql.connection": wrap_method("Connection.__init__", redirect("mysql", at_keywords(unix_socket=None))),
        "MySQLdb.connections": wrap_method("Connection.__init__", redirect("mysql", at_keywords(unix_socket=""))),
        "mysql.connector.abstracts": wrap_method("MySQLConnectionAbstract.config", redirect("mysql", at_keywords(unix_socket=None, ssl_disabled=True))),
        "sqlite3.dbapi2": patch_sqlite,
    }
    if send and here:
        patches.update({"django.utils.autoreload": patch_django, "uvicorn.config": patch_uvicorn})
    elif send:
        patches.update({
            "werkzeug.serving": patch_werkzeug, "django.utils.autoreload": patch_django, "uvicorn.config": patch_uvicorn,
            "hypercorn.run": patch_hypercorn,
        })
    after_import(patches)

    # ---- The request that failed --------------------------------------------

    if not send or here:
        return
    # Several copies of the app run at once, so none may insist on its port.
    asked = weakref.WeakKeyDictionary()

    def is_tcp(self):
        return self.family in (socket.AF_INET, getattr(socket, "AF_INET6", None)) and self.type & socket.SOCK_STREAM

    def bind(self, address):
        if is_tcp(self) and address[1]:
            asked[self] = address[1]
            address = ("::1" if self.family != socket.AF_INET else "127.0.0.1", 0) + tuple(address[2:])
        return real_bind(self, address)

    def listen(self, *args):
        real_listen(self, *args)
        if is_tcp(self):
            here_ports.add(self.getsockname()[1])
        if not is_tcp(self) or "socketpair" in sys._getframe(1).f_code.co_name or sys._getframe(1).f_globals.get("__name__") == "socketserver" and (
                isinstance(sys._getframe(1).f_locals.get("self"), Server)):
            return
        host, port = self.getsockname()[:2]
        own_ports[asked.get(self, port)] = own_ports[port] = port
        if self in asked:
            start(host, port)
        else:
            # Some servers first open such a port to wake themselves up.
            timer = threading.Timer(1, lambda: self.fileno() != -1 and start(host, port))
            timer.daemon = True
            timer.start()

    def start(host, port):
        nonlocal send
        with lock:
            request, send = send, None
        if request:
            os.environ["REPRO_API_SENT"] = "1"
            threading.Thread(target=deliver, args=(request, "::1" if ":" in host else "127.0.0.1", port), daemon=True).start()

    socket.socket.bind = bind
    socket.socket.listen = listen

    def deliver(request, host, port):
        body = sent_body(request)
        method, url = request["method"], request["url"]
        connection = http.client.HTTPConnection(host, port, timeout=300)
        connection.repro_own = True
        connection._create_connection = real_create
        code = 0
        try:
            connection.putrequest(method, url, skip_host=True, skip_accept_encoding=True)
            # Some apps only answer to their own name.
            connection.putheader("Host", request.get("host") or "localhost")
            for name, value in request.get("headers", []):
                connection.putheader(name, value)
            if body or method in ("POST", "PUT", "PATCH"):
                connection.putheader("Content-Length", str(len(body)))
            connection.putheader("Connection", "close")
            connection.endheaders(body or None)
            hung_up = None
            try:
                answer = connection.getresponse()
                status, text = answer.status, answer.read().decode("utf-8", "replace")
            except (http.client.HTTPException, ConnectionError) as error:
                # Some servers hang up when the app fails, which counts as a 500.
                hung_up, status, text = error, 500, ""
            # Some servers print the error just after the answer.
            until = time.monotonic() + (1.5 if status >= 500 else 0.05)
            while not notes() and time.monotonic() < until:
                time.sleep(0.02)
            if hung_up and not notes():
                raise hung_up
            report(request, status, text)
        except Exception as error:
            say("The app gave no answer: {}".format(error))
            code = 1
        left_copy = getattr(sys, "repro_left_copy", None)
        if left_copy:
            left_copy()
        for stream in (sys.stdout, sys.stderr):
            try:
                stream.flush()
            except Exception:
                pass
        os._exit(code)


if __name__ == "__main__":
    sys.exit(launch())

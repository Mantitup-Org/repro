# Python runs this file, as `sitecustomize`, in an app that `repro api reduce`
# started. It saves the answers the app gets from APIs and databases, so that
# `api.py` can give them again. The app itself gets everything unchanged.
#
# HTTP is read from the connections of http.client, urllib3 and aiohttp, and
# from httpx. PostgreSQL and MySQL pass through a port of this computer, where
# their protocols are read. SQLite is noted query by query.
import base64
import functools
import importlib.util
import inspect
import io
import json
import os
import re
import socket
import sys
import threading
import time
import urllib.parse
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:] = [path for path in sys.path if not path or os.path.normcase(os.path.abspath(path)) != os.path.normcase(HERE)]
_spec = importlib.util.spec_from_file_location("repro_api", os.path.join(HERE, "repro_api.py"))
api = sys.modules["repro_api"] = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(api)

LOG = os.environ.get("REPRO_API_LOG")
# As much as a whole recording may hold.
MOST = 4 * 1024 * 1024
SECRET_VARIABLE = re.compile(r"(KEY|TOKEN|SECRET|PASSWORD|PASSWD|PASS|PWD|CREDENTIALS?)$", re.I)
# About the way an answer travels, not about its content.
TRAVEL = {"connection", "content-length", "keep-alive", "proxy-connection", "te", "trailer", "transfer-encoding", "upgrade"}

lock = threading.RLock()
own_ports = set()
real_connect = socket.create_connection


def log(entry):
    if LOG:
        with lock, open(LOG, "a", encoding="utf-8") as file:
            file.write(json.dumps(entry) + "\n")


def now():
    return str(time.time_ns())


def quietly(function):
    """Saving must never break the app."""

    @functools.wraps(function)
    def call(*args, **options):
        try:
            return function(*args, **options)
        except Exception as problem:
            log({"unsaved": "an answer ({}: {})".format(type(problem).__name__, problem)[:200]})

    return call


# ---- Secrets -------------------------------------------------------------------

secrets = set()


def learn(value):
    # Shorter ones, such as `true` or a PIN, also appear in harmless text.
    if isinstance(value, str) and len(value) >= 8 and value != api.HIDDEN:
        secrets.add(value)


def learn_data(data, name=""):
    if isinstance(data, dict):
        for key, value in data.items():
            learn_data(value, key)
    elif isinstance(data, list):
        for value in data:
            learn_data(value, name)
    elif api.is_secret(name):
        learn(data)


def learn_headers(headers):
    for name, value in headers:
        if api.is_secret(name):
            # `Bearer abc`, `Basic abc` and `a=1; b=2` hold the secret in parts.
            for part in re.split(r"[\s;,]+", value):
                learn(part)
                learn(part.partition("=")[2])


def hide(text):
    for name, value in os.environ.items():
        if SECRET_VARIABLE.search(name):
            learn(value)
    for secret in sorted(secrets, key=len, reverse=True):
        text = text.replace(secret, api.HIDDEN).replace(urllib.parse.quote(secret, safe=""), api.HIDDEN)
    return api.SECRET_TEXT.sub(api.HIDDEN, text)


def hide_data(data, name=""):
    if isinstance(data, dict):
        return {key: hide_data(value, key) for key, value in data.items()}
    if isinstance(data, list):
        return [hide_data(value, name) for value in data]
    data = api.hide_data(data, name)
    return hide(data) if isinstance(data, str) else data


# ---- HTTP ----------------------------------------------------------------------


def pack(status, reason, headers, body):
    """An answer as `api.py` reads it, without secrets."""
    coding = next((value for name, value in headers if name.lower() == "content-encoding"), "").strip().lower()
    left_out = set(TRAVEL)
    packed = {}
    if body and coding in ("gzip", "x-gzip", "deflate"):
        try:
            body = zlib.decompress(body, 47)
        except zlib.error:
            body = zlib.decompress(body, -15)
        left_out.add("content-encoding")
        if coding != "deflate":
            packed["gzip"] = True
    learn_headers(headers)
    try:
        text = body.decode("utf-8")
    except UnicodeDecodeError:
        content = {"base64": base64.b64encode(body).decode("ascii")}
    else:
        data = api.read_json(text)
        if data is None:
            content = {"text": hide(text)}
        else:
            learn_data(data)
            hidden = hide_data(data)
            # As JSON it is easier to review. The text stays if that would change it.
            content = {"json": hidden} if hidden != data or json.dumps(data) == text else {"text": text}
    saved = [[name, api.HIDDEN if api.is_secret(name) else hide(value)] for name, value in headers if name.lower() not in left_out]
    return dict({"status": status, "statusText": reason, "headers": saved}, **dict(packed, **content))


def pack_error(error):
    saved = {"name": type(error).__name__, "message": hide(getattr(error, "strerror", None) or str(error))}
    if isinstance(getattr(error, "errno", None), int):
        saved["code"] = error.errno
    return {"error": saved}


@quietly
def save(started, method, url, headers, body, answer):
    learn_headers(headers)
    learn_data(api.read_json(body.decode("utf-8", "replace")))
    log({"started": started, "request": api.describe(method, url, headers, body), "answer": answer() if callable(answer) else answer})


@quietly
def save_no_connection(origin, error):
    """The app could not connect at all."""
    while error is not None and not isinstance(error, OSError):
        error = getattr(error, "os_error", None) or error.__cause__ or error.__context__
    if error is not None:
        log({"started": now(), "request": api.describe("CONNECT", origin, [], b""), "answer": pack_error(error)})


def origin_of(scheme, host, port):
    port = port or {"http": 80, "https": 443}[scheme]
    return "{}://{}".format(scheme, host if port == {"http": 80, "https": 443}[scheme] else "{}:{}".format(host, port))


def is_own(host, port):
    """Whether the app asks its own server."""
    return api.is_local(host) and port in own_ports


def read_head(data):
    """The first line, the headers and the rest. None if not all of them are there."""
    head, end, rest = data.partition(b"\r\n\r\n")
    if not end:
        return None
    first, *lines = head.decode("latin-1").split("\r\n")
    pairs = [line.partition(":") for line in lines]
    return first, [(name, value.strip()) for name, _, value in pairs], rest


def body_in(headers, rest, ended, has_length=True):
    """The body, or None if it is not all there yet."""
    named = {name.lower(): value for name, value in headers}
    if "chunked" in named.get("transfer-encoding", "").lower():
        if not rest.endswith(b"\r\n\r\n"):
            return None
        try:
            return api.dechunk(rest)
        except ValueError:
            return None
    if "content-length" in named:
        length = int(named["content-length"])
        return rest[:length] if len(rest) >= length else None
    return rest if ended or not has_length else None


class Line:
    """One connection to an API, on which requests and answers take turns."""

    def __init__(self, origin):
        self.origin = origin
        self.clear()

    def clear(self):
        self.asked, self.come, self.size, self.done = [], [], 0, False

    @quietly
    def sent(self, data):
        if self.done:
            self.clear()
        if not self.asked:
            self.started = now()
        self.asked.append(bytes(data))

    @quietly
    def heard(self, data):
        """Empty at the end of the connection."""
        if self.done or not self.asked:
            return
        self.come.append(bytes(data))
        self.size += len(data)
        if self.size > MOST:
            self.done = True
            log({"unsaved": "the answer of {}, which is too large".format(self.origin)})
            return
        answer = b"".join(self.come)
        self.come = [answer]
        found = read_head(answer)
        while found and re.match(r"HTTP/\S+ 1\d\d", found[0]):
            answer = found[2]
            self.come, found = [answer], read_head(answer)
        if not found:
            return
        first, headers, rest = found
        _, status, *reason = first.split(" ", 2)
        method, url, asked, body = self.request()
        nothing = method == "HEAD" or status in ("204", "304")
        content = b"" if nothing else body_in(headers, rest, not data)
        if content is not None:
            self.done = True
            save(self.started, method, url, asked, body, lambda: pack(int(status), reason[0] if reason else "", headers, content))

    def request(self):
        first, headers, rest = read_head(b"".join(self.asked))
        method, target, _ = first.split(" ", 2)
        # A proxy gets the whole address.
        url = target if re.match(r"https?://", target) else self.origin + target
        body = body_in(headers, rest, True, False)
        return method, url, headers, rest if body is None else body

    @quietly
    def failed(self, error):
        if self.asked and not self.done:
            self.done = True
            save(self.started, *self.request(), pack_error(error))


class Heard(socket.SocketIO):
    """What http.client reads."""

    def __init__(self, sock, line):
        super().__init__(sock, "r")
        self.line = line

    def readinto(self, buffer):
        try:
            size = super().readinto(buffer)
        except OSError as error:
            self.line.failed(error)
            raise
        self.line.heard(bytes(memoryview(buffer)[:size or 0]))
        return size


class Tap:
    """Stands in front of the socket of http.client."""

    def __init__(self, sock, line):
        self._sock, self._line = sock, line

    def sendall(self, data, *flags):
        self._sock.sendall(data, *flags)
        self._line.sent(memoryview(data).tobytes())

    def makefile(self, mode="r", *args, **options):
        if mode != "rb":
            return self._sock.makefile(mode, *args, **options)
        self._sock._io_refs += 1
        return io.BufferedReader(Heard(self._sock, self._line))

    def __getattr__(self, name):
        return getattr(self._sock, name)


def tap(kind):
    """For a connection class of http.client or urllib3."""
    connect = kind.connect

    @functools.wraps(connect)
    def connected(self, *args, **options):
        # One class can call the other.
        if getattr(self, "_repro_busy", False):
            return connect(self, *args, **options)
        host, port = (getattr(self, "_tunnel_host", None) or self.host), (getattr(self, "_tunnel_port", None) or self.port)
        origin = origin_of("https" if self.default_port == 443 else "http", host, port)
        self._repro_busy = True
        try:
            result = connect(self, *args, **options)
        except Exception as error:
            save_no_connection(origin, error)
            raise
        finally:
            self._repro_busy = False
        if self.sock is not None and not is_own(host, port):
            self.sock = Tap(self.sock, Line(origin))
        return result

    kind.connect = connected


def patch_http(module):
    tap(module.HTTPConnection)
    if hasattr(module, "HTTPSConnection"):
        tap(module.HTTPSConnection)


def patch_httpx(module):
    import httpx

    def is_endless(response):
        return response.headers.get("content-type", "").startswith("text/event-stream")

    def finish(started, request, response, data):
        headers = [(name, value) for name, value in response.headers.multi_items()]
        reason = response.extensions.get("reason_phrase", b"").decode("latin-1")
        save(started, request.method, str(request.url), list(request.headers.multi_items()), request.content,
             lambda: pack(response.status_code, reason, headers, data))
        return httpx.Response(
            response.status_code, headers=response.headers, stream=httpx.ByteStream(data), extensions=response.extensions, request=request)

    def fail(started, request, error):
        save(started, request.method, str(request.url), list(request.headers.multi_items()), request.content, pack_error(error))

    def asks_itself(request):
        return is_own(request.url.host, request.url.port)

    real, real_async = module.HTTPTransport.handle_request, module.AsyncHTTPTransport.handle_async_request

    def handle_request(self, request):
        if asks_itself(request):
            return real(self, request)
        started = now()
        request.read()
        try:
            response = real(self, request)
            if is_endless(response):
                return response
            data = b"".join(response.stream)
            response.stream.close()
        except httpx.TransportError as error:
            fail(started, request, error)
            raise
        return finish(started, request, response, data)

    async def handle_async_request(self, request):
        if asks_itself(request):
            return await real_async(self, request)
        started = now()
        await request.aread()
        try:
            response = await real_async(self, request)
            if is_endless(response):
                return response
            data = b"".join([part async for part in response.stream])
            await response.stream.aclose()
        except httpx.TransportError as error:
            fail(started, request, error)
            raise
        return finish(started, request, response, data)

    module.HTTPTransport.handle_request = handle_request
    module.AsyncHTTPTransport.handle_async_request = handle_async_request


lines = {}


class Transport:
    """What aiohttp writes to."""

    def __init__(self, transport, line):
        self._transport, self._line = transport, line

    def write(self, data):
        self._transport.write(data)
        self._line.sent(data)

    def writelines(self, parts):
        parts = [bytes(part) for part in parts]
        self._transport.writelines(parts)
        self._line.sent(b"".join(parts))

    def __getattr__(self, name):
        return getattr(self._transport, name)


def patch_aiohttp(module):
    create = module.TCPConnector._create_connection

    async def created(self, request, *args, **options):
        host, port = request.url.host, request.url.port
        origin = origin_of("https" if request.url.scheme in ("https", "wss") else "http", host, port)
        try:
            protocol = await create(self, request, *args, **options)
        except Exception as error:
            save_no_connection(origin, error)
            raise
        if not is_own(host, port):
            line = lines[id(protocol)] = Line(origin)
            protocol.transport = Transport(protocol.transport, line)
        return protocol

    module.TCPConnector._create_connection = created


def patch_aiohttp_protocol(module):
    kind = module.ResponseHandler
    receive, lose = kind.data_received, kind.connection_lost

    def data_received(self, data):
        line = lines.get(id(self))
        if line:
            line.heard(data)
        return receive(self, data)

    def connection_lost(self, error):
        line = lines.pop(id(self), None)
        if line:
            line.failed(error) if error else line.heard(b"")
        return lose(self, error)

    kind.data_received, kind.connection_lost = data_received, connection_lost


# ---- Databases -----------------------------------------------------------------

JSON_TYPES = {114, 3802}
NUMBER_TYPES = {20, 21, 23, 26, 700, 701, 1700}
TIME_TYPES = {16, 1082, 1083, 1114, 1184, 1186, 1266}
TEXT_TYPES = {18, 19, 25, 114, 1042, 1043}
LIST_TYPES = {1009, 1014, 1015}


def tidy(sql):
    return api.SECRET_TEXT.sub(api.HIDDEN, " ".join(sql.split()))


@quietly
def save_query(started, kind, sql, values, answer):
    """`values` are None if they are part of the text."""
    text = tidy(sql)
    request = {"sql": text, "values": [], "kind": kind}
    if values is None:
        # The values in it can be private.
        shape = api.LITERAL.sub("?", text)
        request.update(sql=shape, text=api.fingerprint(text), shape=api.fingerprint(shape))
    else:
        request["values"] = [value if value is None else api.fingerprint(value, 8) for value in values]
    log({"started": started, "request": request, "answer": answer})


def save_connection(kind, settings=None):
    log({"started": now(), "request": {"sql": "CONNECT", "values": [], "kind": kind}, "answer": {"settings": settings} if settings else {}})


def unsaved_query(sql, reason):
    log({"unsaved": "the query {} ({})".format(api.LITERAL.sub("?", tidy(sql))[:200], reason)})


class Cutter:
    """Cuts a stream of PostgreSQL's messages."""

    def __init__(self, read):
        self.read, self.rest = read, b""

    def __call__(self, data):
        self.rest += data
        while len(self.rest) >= 5:
            end = int.from_bytes(self.rest[1:5], "big") + 1
            if end > len(self.rest):
                return
            message, self.rest = self.rest[:end], self.rest[end:]
            self.read(chr(message[0]), message[5:])


class HearPostgres:
    """Follows one connection, as `watchDatabase` in `api.cjs` does for Node.js."""

    def __init__(self):
        self.first, self.settings, self.ready = b"", {}, False
        self.statements, self.portals, self.queue = {}, {}, []
        self.cut_sent, self.cut_heard = Cutter(self.on_sent), Cutter(self.on_heard)

    def heard(self, data):
        """Returns what the app gets instead, if that is something else."""
        self.cut_heard(data)
        # The app does not know that the connection is encrypted, so it can't prove it.
        bound = b"SCRAM-SHA-256-PLUS\0"
        if data[:1] == b"R" and bound in data and not self.ready:
            size = int.from_bytes(data[1:5], "big") - len(bound)
            return b"R" + size.to_bytes(4, "big") + data[5:].replace(bound, b"", 1)
        return None

    def sent(self, data):
        if self.first is not None:
            # The first message has no kind.
            self.first += data
            size = int.from_bytes(self.first[:4], "big")
            if len(self.first) < max(size, 4):
                return
            data, self.first = self.first[size:], None
        self.cut_sent(data)

    @staticmethod
    def call(sql):
        return {"sql": sql, "started": now(), "control": api.is_control(sql)}

    def on_sent(self, kind, body):
        parts = api.Parts(body)
        if kind == "Q":
            self.queue.append((kind, dict(self.call(parts.text()), values=None), None))
        elif kind == "P":
            name = parts.text()
            statement = {"sql": parts.text()}
            statement["call"] = self.call(statement["sql"])
            self.statements[name] = statement
            self.queue.append((kind, statement["call"], statement))
        elif kind == "B":
            portal, statement = parts.text(), self.statements.get(parts.text())
            if not statement:
                return self.queue.append((kind, None, None))
            formats = parts.list(lambda: parts.number(2))
            values = [
                None if value is None else base64.b64encode(value).decode("ascii") if self.format(formats, i) else value.decode("utf-8", "replace")
                for i, value in enumerate(parts.list(parts.value))
            ]
            call = statement.pop("call", None) or self.call(statement["sql"])
            call.update(statement=statement, values=values, formats=parts.list(lambda: parts.number(2)))
            self.portals[portal] = call
            self.queue.append((kind, call, None))
        elif kind == "D":
            is_statement, name = parts.take(1) == b"S", parts.text()
            call = None if is_statement else self.portals.get(name)
            statement = self.statements.get(name) if is_statement else (call or {}).get("statement")
            self.queue.append((kind, statement.get("call") if is_statement and statement else call, statement))
        elif kind == "E":
            name = parts.text()
            call = self.portals.get(name)
            if call and call.get("asked"):
                # A cursor asks for the next rows of the same query.
                call = self.portals[name] = dict(
                    {key: call[key] for key in ("statement", "values", "formats")}, **self.call(call["sql"]))
            if call:
                call["asked"] = True
            self.queue.append((kind, call, None))
        elif kind in "SC":
            self.queue.append((kind, None, None))

    @staticmethod
    def format(formats, i):
        return formats[0] if len(formats) == 1 else formats[i] if i < len(formats) else 0

    def on_heard(self, kind, body):
        parts = api.Parts(body)
        if not self.ready:
            if kind == "S":
                name, value = parts.text(), parts.text()
                if name in api.Postgres.SETTINGS or name == "IntervalStyle":
                    self.settings[name] = value
            elif kind == "Z":
                self.ready = True
                save_connection("postgres", self.settings)
            elif kind == "E":
                not_noted("PostgreSQL", "the sign-in failed")
            return
        op, call, statement = self.queue[0] if self.queue else (None, None, None)
        if kind == "Z":
            # After an error, the rest was ignored up to here.
            while self.queue and self.queue[0][0] not in "SQ":
                self.queue.pop(0)
            if self.queue and self.queue.pop(0)[0] == "Q":
                self.finish(call)
        elif op is None:
            pass
        elif kind in "123":
            self.queue.pop(0)
        elif kind == "t":
            if statement:
                statement["types"] = parts.list(lambda: parts.number(4))
        elif kind in "Tn":
            columns = []
            for _ in range(parts.number(2) if kind == "T" else 0):
                name = parts.text()
                parts.take(6)
                type_ = parts.number(4)
                parts.take(6)
                columns.append([name, type_, parts.number(2)])
            if op == "D":
                if statement:
                    statement["columns"] = columns
                self.queue.pop(0)
            elif call:
                call.setdefault("sets", []).append({"columns": columns, "rows": []})
        elif kind == "D" and call:
            rows = self.open(op, call)["rows"]
            call["size"] = call.get("size", 0) + len(body)
            if call["size"] > MOST:
                call["large"] = "too large"
                rows.clear()
            else:
                rows.append(parts.list(parts.value))
        elif kind in "CIs" and call:
            self.open(op, call)["tag"] = parts.text() if kind == "C" else kind
            if op == "E":
                self.queue.pop(0)
                self.finish(call)
        elif kind == "E":
            fields = {}
            while body[parts.at] != 0:
                name = chr(parts.take(1)[0])
                fields[name] = parts.text()
            if call:
                call["error"] = fields
            if op != "Q":
                self.finish(call)
                while self.queue and self.queue[0][0] != "S":
                    self.queue.pop(0)
        elif kind in "GHW" and call:
            call["large"] = "it copies files"

    def open(self, op, call):
        """The rows that are coming in now."""
        sets = call.setdefault("sets", [])
        if not sets or "tag" in sets[-1]:
            columns = [] if op == "Q" else (call.get("statement") or {}).get("columns", [])
            sets.append({
                "columns": [column[:2] + [self.format(call.get("formats", []), i)] for i, column in enumerate(columns)], "rows": []})
        return sets[-1]

    def finish(self, call):
        if not call or call.get("saved") or call["control"] and "error" not in call:
            return
        if "large" in call:
            return unsaved_query(call["sql"], call["large"])
        if "sets" not in call and "error" not in call:
            return
        call["saved"] = True
        answer = {}
        if (call.get("statement") or {}).get("types"):
            answer["types"] = call["statement"]["types"]
        for part in call.get("sets", []):
            for i, (name, kind, _) in enumerate(part["columns"]):
                for row in part["rows"] if kind in JSON_TYPES or api.is_secret(name) else []:
                    text = (row[i] or b"").decode("utf-8", "replace")
                    learn_data(api.read_json(text) if kind in JSON_TYPES else text, name)
        if call.get("sets"):
            answer["sets"] = [
                {
                    "columns": [column if column[2] else column[:2] for column in part["columns"]],
                    "rows": [[self.shown(value, *(part["columns"][i] if i < len(part["columns"]) else ("", 25, 0))) for i, value in enumerate(row)]
                             for row in part["rows"]],
                    "tag": part.get("tag", ""),
                } for part in call["sets"]
            ]
        if "error" in call:
            answer["error"] = {
                "message": hide(call["error"].get("M", "")), "fields": {name: hide(text) for name, text in call["error"].items()}}
        save_query(call["started"], "postgres", call["sql"], call.get("values", []), answer)

    @staticmethod
    def shown(value, name, kind, form):
        """The text of a value, or its bytes if the app asked for them in another form."""
        if value is None:
            return None
        is_text = not form or kind in TEXT_TYPES
        if api.is_secret(name) and value and kind not in TIME_TYPES:
            if not is_text:
                return {"base64": base64.b64encode(bytes(len(value))).decode("ascii")}
            if kind in NUMBER_TYPES:
                return "0"
            return '"{}"'.format(api.HIDDEN) if kind in JSON_TYPES else "{" + api.HIDDEN + "}" if kind in LIST_TYPES else api.HIDDEN
        if not is_text:
            return {"base64": base64.b64encode(value).decode("ascii")}
        text = value.decode("utf-8", "replace")
        data = api.read_json(text) if kind in JSON_TYPES else None
        if data is None:
            return hide(text)
        hidden = hide_data(data)
        return text if hidden == data else json.dumps(hidden)


def cut_mysql(data):
    """The whole MySQL messages in `data`, and the rest."""
    messages = []
    while len(data) >= 4:
        end = int.from_bytes(data[:3], "little") + 4
        if end > len(data):
            break
        messages.append((data[3], data[4:end]))
        data = data[end:]
    return messages, data


class HearMySQL:
    """Follows one connection after its sign-in."""

    TEXT = {15, 245, 247, 248, 249, 250, 251, 252, 253, 254}
    NUMBERS = {0, 1, 2, 3, 4, 5, 8, 9, 246}

    def __init__(self):
        self.asked, self.come, self.call, self.off = b"", b"", None, False
        save_connection("mysql")

    def sent(self, data):
        messages, self.asked = cut_mysql(self.asked + data)
        for turn, body in messages:
            if turn or self.off or not body:
                continue
            self.call = None
            if body[0] == 3:
                sql = body[1:].decode("utf-8", "replace")
                self.call = {"sql": sql, "started": now(), "sets": [], "size": 0, "state": "first"}
            elif 0x16 <= body[0] <= 0x1a:
                self.off = True
                unsaved_query(body[1:].decode("utf-8", "replace") if body[0] == 0x16 else "?", "a prepared statement")

    @staticmethod
    def number(data, at):
        """A number with its size in front, and where it ends."""
        first = data[at]
        size = {0xfc: 2, 0xfd: 3, 0xfe: 8}.get(first)
        return (int.from_bytes(data[at + 1:at + 1 + size], "little"), at + 1 + size) if size else (first, at + 1)

    def text(self, data, at):
        size, at = self.number(data, at)
        return data[at:at + size], at + size

    def heard(self, data):
        messages, self.come = cut_mysql(self.come + data)
        for _, body in messages:
            if self.call and body:
                self.read(self.call, body)

    def read(self, call, body):
        state = call["state"]
        if body[0] == 0xff:
            has_state = body[3:4] == b"#"
            return self.finish({
                "message": hide(body[9 if has_state else 3:].decode("utf-8", "replace")),
                "fields": {"code": int.from_bytes(body[1:3], "little"), "state": body[4:9].decode() if has_state else "HY000"},
            })
        if state == "first":
            if body[0] == 0:
                changed, at = self.number(body, 1)
                id, at = self.number(body, at)
                call["sets"].append({"columns": [], "rows": [], "changed": changed, "id": id})
                if not body[at] & 8:
                    self.finish()
            elif body[0] == 0xfb:
                self.call = None
                unsaved_query(call["sql"], "it reads a file")
            else:
                call["sets"].append({"columns": [], "rows": []})
                call.update(state="columns", count=self.number(body, 0)[0], binary=[])
        elif state == "columns":
            if len(call["binary"]) == call["count"]:
                # The message after the last column.
                call["state"] = "rows"
                return
            at = 0
            for i in range(6):
                value, at = self.text(body, at)
                name = value if i == 4 else name if i > 4 else b""
            kind, flags, digits = body[at + 7], int.from_bytes(body[at + 8:at + 10], "little"), body[at + 10]
            call["sets"][-1]["columns"].append([name.decode("utf-8", "replace"), kind, flags, digits])
            call["binary"].append(kind == 16 or kind in self.TEXT and body[at + 1:at + 3] == b"\x3f\0")
        elif body[0] == 0xfe and len(body) < 9:
            if int.from_bytes(body[3:5], "little") & 8:
                call["state"] = "first"
            else:
                self.finish()
        else:
            call["size"] += len(body)
            if call["size"] > MOST:
                self.call = None
                return unsaved_query(call["sql"], "too large")
            row, at = [], 0
            while at < len(body):
                if body[at] == 0xfb:
                    value, at = None, at + 1
                else:
                    value, at = self.text(body, at)
                row.append(value)
            call["sets"][-1]["rows"].append(row)

    def finish(self, error=None):
        call, self.call = self.call, None
        if api.is_control(call["sql"]) and not error:
            return
        binary = call.get("binary", [])
        for part in call["sets"]:
            for i, column in enumerate(part["columns"]):
                name, kind = column[:2]
                for row in part["rows"]:
                    value = row[i]
                    if value is None:
                        continue
                    if api.is_secret(name) and value and (kind in self.TEXT or kind in self.NUMBERS):
                        learn(value.decode("utf-8", "replace"))
                        row[i] = "0" if kind in self.NUMBERS else api.HIDDEN
                    elif i < len(binary) and binary[i]:
                        row[i] = {"base64": base64.b64encode(value).decode("ascii")}
                    else:
                        text = value.decode("utf-8", "replace")
                        data = api.read_json(text) if kind == 245 else None
                        learn_data(data)
                        hidden = hide_data(data) if data is not None else None
                        row[i] = hide(text) if data is None else text if hidden == data else json.dumps(hidden)
        answer = {"sets": call["sets"]} if call["sets"] else {}
        if error:
            answer["error"] = error
        save_query(call["started"], "mysql", call["sql"], None, answer)


# ---- Between an app and its database -------------------------------------------


def relay(there, start):
    """The port here that stands in front of the connection `there`, for one use.
    `start(here)` signs in and returns what listens."""
    door = socket.socket()
    door.bind(("127.0.0.1", 0))
    real_listen(door, 1)
    port = door.getsockname()[1]

    def pump(source, target, note):
        try:
            while True:
                data = source.recv(65536)
                if not data:
                    break
                # First noted, because the answer can be faster than this thread.
                target.sendall(note(data) or data)
        except OSError:
            pass
        finally:
            for sock in (source, target):
                try:
                    sock.shutdown(socket.SHUT_RDWR)
                except OSError:
                    pass

    def serve():
        door.settimeout(60)
        here = None
        try:
            here, _ = door.accept()
            here.settimeout(None)
            there.settimeout(None)
            listener = start(here)
        except (OSError, ValueError, IndexError):
            there.close()
            if here:
                here.close()
            return
        finally:
            door.close()
        known = [listener]

        def safely(name):
            def note(data):
                try:
                    return getattr(listener, name)(data) if known else None
                except Exception as problem:
                    # Not what it looked like. The app goes on as before.
                    known.clear()
                    log({"unsaved": "a connection to a database ({}: {})".format(type(problem).__name__, problem)})

            return note

        back = threading.Thread(target=pump, args=(there, here, safely("heard")), daemon=True)
        back.start()
        pump(here, there, safely("sent"))
        back.join()
        here.close()
        there.close()

    threading.Thread(target=serve, daemon=True).start()
    return port


def unverified():
    import ssl

    context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
    context.check_hostname, context.verify_mode = False, ssl.CERT_NONE
    return context


def reach(host, port, name=""):
    """A connection to a real database."""
    paths = []
    if host and str(host).startswith("/"):
        paths = [host]
    elif not host and name and hasattr(socket, "AF_UNIX"):
        paths = ["/var/run/postgresql", "/tmp"]
    for path in paths:
        sock = socket.socket(socket.AF_UNIX)
        try:
            sock.connect(os.path.join(path, name) if name else path)
            return sock
        except OSError:
            sock.close()
            if host:
                raise
    return real_connect((host or "localhost", int(port)), 30)


def postgres_port(host, port, context, must):
    """`context` encrypts the connection. Without `must`, only if the database can."""
    port = int(port or 5432)
    there = reach(host, port, ".s.PGSQL.{}".format(port))
    if context and there.family != getattr(socket, "AF_UNIX", None):
        there.sendall((8).to_bytes(4, "big") + (80877103).to_bytes(4, "big"))
        if there.recv(1) == b"S":
            there = context.wrap_socket(there, server_hostname=host or "localhost")
        elif must:
            there.close()
            raise ConnectionError("The database has no encryption")

    def start(here):
        listener = HearPostgres()
        while True:
            first = here.recv(8, socket.MSG_WAITALL)
            if int.from_bytes(first[4:], "big") not in (80877103, 80877104):
                break
            # Encryption is not needed inside one computer.
            here.sendall(b"N")
        listener.sent(first)
        there.sendall(first)
        return listener

    return relay(there, start)


def libpq_port(found):
    """The same for the settings of libpq."""
    import ssl

    def setting(name, variable, default=None):
        return found.get(name) or os.environ.get(variable) or default

    if found.get("service") or os.environ.get("PGSERVICE"):
        raise ConnectionError("a service file names the database")
    mode = setting("sslmode", "PGSSLMODE", "prefer")
    context = None
    if mode in ("verify-ca", "verify-full"):
        root = setting("sslrootcert", "PGSSLROOTCERT")
        if not root:
            root = os.path.join(os.path.expanduser("~"), ".postgresql", "root.crt")
        context = ssl.create_default_context(cafile=None if root == "system" else root)
        context.check_hostname = mode == "verify-full"
    elif mode not in ("disable", "allow"):
        context = unverified()
    if context and found.get("sslcert"):
        context.load_cert_chain(found["sslcert"], found.get("sslkey"), found.get("sslpassword"))
    host = str(setting("hostaddr", "PGHOSTADDR") or setting("host", "PGHOST") or "").split(",")[0]
    port = str(setting("port", "PGPORT", 5432)).split(",")[0]
    return postgres_port(host, port, context, mode != "prefer")


def libpq_options(found):
    port = libpq_port(found)
    return dict(
        host="127.0.0.1", hostaddr="127.0.0.1", port=str(port), sslmode="disable", gssencmode="disable", channel_binding="disable")


def not_noted(kind, problem):
    log({"unsaved": "a connection to {} ({})".format(kind, problem)})


def patch_psycopg2(module):
    connect = module._connect

    def connected(dsn, *args, **options):
        try:
            found = module.extensions.parse_dsn(dsn)
            dsn = module.extensions.make_dsn(**dict(found, **libpq_options(found)))
        except Exception as problem:
            # The app gets the real error.
            not_noted("PostgreSQL", problem)
        return connect(dsn, *args, **options)

    module._connect = connected


def patch_psycopg(name):
    def patch(module):
        kind = getattr(module, name)
        real = kind._get_connection_params

        def change(found):
            try:
                return dict(found, **libpq_options(found))
            except Exception as problem:
                not_noted("PostgreSQL", problem)
                return found

        if inspect.iscoroutinefunction(inspect.unwrap(getattr(real, "__func__", real))):

            async def parameters(cls, *args, **options):
                return change(await real(*args, **options))
        else:

            def parameters(cls, *args, **options):
                return change(real(*args, **options))

        kind._get_connection_params = classmethod(parameters)

    return patch


def patch_asyncpg(module):
    connect = module._connect_addr

    async def connected(**options):
        address, found = options["addr"], options["params"]
        try:
            mode = getattr(getattr(found, "sslmode", None), "name", "")
            is_path = isinstance(address, str)
            host, port = (os.path.dirname(address), address.rpartition(".")[2]) if is_path else address
            port = postgres_port(host, port, found.ssl or None, mode not in ("prefer", "allow"))
            options = dict(options, addr=("127.0.0.1", port), params=found._replace(ssl=None))
        except Exception as problem:
            not_noted("PostgreSQL", problem)
        return await connect(**options)

    module._connect_addr = connected


def at_keywords(kind, find, fixed):
    """For a connection whose address is in its keywords, or comes first."""

    def wrap(real):
        @functools.wraps(real)
        def connected(self, *args, **options):
            given = [name for name in inspect.signature(real).parameters if name != "self"]
            found = dict(options, **dict(zip(given, args)))
            try:
                port = find(found)
            except Exception as problem:
                not_noted(kind, problem)
                return real(self, *args, **options)
            for name in [name for name in found if name.startswith("ssl")]:
                del found[name]
            return real(self, **dict(found, host="127.0.0.1", port=port, **fixed))

        return connected

    return wrap


def pg8000_port(found):
    import ssl

    context = found.get("ssl_context")
    must = bool(context)
    context = ssl.create_default_context() if context is True else unverified() if context is None else context or None
    host = found["unix_sock"].rpartition("/")[0] if found.get("unix_sock") else found.get("host", "localhost")
    return postgres_port(host, found.get("port") or 5432, context, must)


def mysql_port(prefers):
    """`prefers` says whether the library encrypts a connection when it can."""

    def find(found):
        given = found.get("ssl")
        encrypts = prefers or bool(given) or any(value for name, value in found.items() if name.startswith("ssl_") and name != "ssl_disabled")
        if found.get("ssl_disabled") or str(found.get("ssl_mode", "")).upper() == "DISABLED" or found.get("unix_socket"):
            encrypts = False
        if found.get("read_default_file") or found.get("option_files"):
            raise ConnectionError("a settings file names the database")
        import ssl

        options = dict(given) if isinstance(given, dict) else {}
        options.update({name[4:]: value for name, value in found.items() if name.startswith("ssl_") and value})
        if isinstance(given, ssl.SSLContext):
            context = given
        elif options.get("ca"):
            context = ssl.create_default_context(cafile=options["ca"])
            context.check_hostname = bool(options.get("check_hostname") or options.get("verify_identity"))
        else:
            context = unverified()
        if options.get("cert"):
            context.load_cert_chain(options["cert"], options.get("key"))
        host = found.get("host") or "localhost"
        password = found.get("password") or found.get("passwd") or ""
        password = password.encode("utf-8") if isinstance(password, str) else bytes(password)
        there = reach(found.get("unix_socket") or host, found.get("port") or 3306)
        return relay_mysql(there, context if encrypts else None, host, password)

    return find


# What a connection may not use, because its messages would look different: compression,
# encryption, another end of the rows and values beside a query.
NOT_READABLE = 0x20 | 0x800 | 1 << 24 | 1 << 26 | 1 << 27


def relay_mysql(there, context, host, password):
    def message(turn, body):
        return len(body).to_bytes(3, "little") + bytes([turn % 256]) + body

    def receive(sock, rest):
        while True:
            messages, _ = cut_mysql(rest[0])
            if messages:
                turn, body = messages[0]
                rest[0] = rest[0][len(body) + 4:]
                return turn, body
            data = sock.recv(65536)
            if not data:
                raise ConnectionError("The connection closed")
            rest[0] += data

    def start(here):
        """Sign in, and take care of the encryption."""
        nonlocal there
        from_there, from_here = [b""], [b""]
        turn, hello = receive(there, from_there)
        at = hello.index(b"\0", 1) + 1 + 13
        can = int.from_bytes(hello[at:at + 2] + hello[at + 5:at + 7], "little") if hello[0] == 10 else 0
        left = (can & ~NOT_READABLE).to_bytes(4, "little")
        here.sendall(message(turn, hello[:at] + left[:2] + hello[at + 2:at + 5] + left[2:] + hello[at + 7:]))
        turn, answer = receive(here, from_here)
        shift = 0
        if context and can & 0x800:
            # The app must not notice the message that starts the encryption.
            answer = (int.from_bytes(answer[:4], "little") | 0x800).to_bytes(4, "little") + answer[4:]
            there.sendall(message(turn, answer[:32]))
            there = secure[0] = context.wrap_socket(there, server_hostname=host)
            shift = 1
        there.sendall(message(turn + shift, answer))
        while True:
            turn, body = receive(there, from_there)
            if shift and body[:2] == b"\x01\x04":
                # The password itself may only pass an encrypted connection, which the app does not see.
                there.sendall(message(turn + 1, password + b"\0"))
                turn, body = receive(there, from_there)
                shift += 2
            if body[:1] == b"\xff":
                not_noted("MySQL", "the sign-in failed")
            here.sendall(message(turn - shift, body))
            if body[:1] == b"\xff":
                raise ConnectionError("The sign-in failed")
            if body[:1] == b"\0":
                return HearMySQL()
            if body[:2] != b"\x01\x03":
                turn, answer = receive(here, from_here)
                there.sendall(message(turn + shift, answer))

    secure = [there]

    class Upstream:
        """The connection, which can become an encrypted one while it starts."""

        def __getattr__(self, name):
            return getattr(secure[0], name)

    return relay(Upstream(), start)


def patch_sqlite(module):
    connect = module.connect

    def shown(value, name):
        if isinstance(value, (bytes, memoryview)):
            return {"base64": base64.b64encode(bytes(value)).decode("ascii")}
        if isinstance(value, bool):
            return {"bool": str(value)}
        if value is None or isinstance(value, (int, float)):
            return value
        if isinstance(value, str):
            data = api.read_json(value)
            if data is not None and not api.is_secret(name):
                learn_data(data)
                hidden = hide_data(data)
                return value if hidden == data else json.dumps(hidden)
            learn(value) if api.is_secret(name) else None
            return hide_data(value, name)
        kind = type(value).__name__
        if kind in ("date", "datetime", "time"):
            return {kind: value.isoformat()}
        if kind == "Decimal":
            return {kind: str(value)}
        raise ValueError("a value of the type " + kind)

    @quietly
    def note(started, sql, values, part=None, error=None):
        if api.is_control(sql) and not error:
            return
        values = [values[name] for name in sorted(values)] if isinstance(values, dict) else values
        values = [value if value is None or isinstance(value, str) else (
            value.decode("utf-8", "replace") if isinstance(value, bytes) else str(value)) for value in values]
        if error:
            answer = {"error": {
                "message": hide(str(error)), "fields": {"name": type(error).__name__, "code": getattr(error, "sqlite_errorcode", None)}}}
        else:
            names = [name for name, in part["columns"]]
            answer = {"sets": [dict(part, rows=[[shown(cell, names[i]) for i, cell in enumerate(row)] for row in part["rows"]])]}
        save_query(started, "sqlite", sql, values, answer)

    class Noted:
        """A cursor that reads every row at once."""

        _rows = None

        def _ask(self, run, sql, values):
            started, self._rows = now(), None
            try:
                run()
                rows = []
                if super().description:
                    factory, self.row_factory = self.row_factory, None
                    try:
                        while True:
                            row = super().fetchone()
                            if row is None:
                                break
                            rows.append(row)
                    finally:
                        self.row_factory = factory
            except module.Error as error:
                note(started, sql, values, error=error)
                raise
            columns = [[column[0]] for column in super().description or ()]
            self._rows = iter(rows)
            note(started, sql, values, {"columns": columns, "rows": rows, "changed": super().rowcount, "id": super().lastrowid or 0})
            return self

        def execute(self, sql, parameters=()):
            return self._ask(lambda: super(Noted, self).execute(sql, parameters), sql, parameters)

        def executemany(self, sql, parameters):
            parameters = list(parameters)
            return self._ask(lambda: super(Noted, self).executemany(sql, parameters), sql, parameters)

        def executescript(self, sql):
            return self._ask(lambda: super(Noted, self).executescript(sql), sql, ())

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
    def noted(factory):
        return type(factory.__name__, (Noted, factory), {})

    class Connected:
        def cursor(self, factory=module.Cursor):
            return super().cursor(noted(factory) if isinstance(factory, type) else factory)

        def execute(self, *args):
            return self.cursor().execute(*args)

        def executemany(self, *args):
            return self.cursor().executemany(*args)

        def executescript(self, *args):
            return self.cursor().executescript(*args)

    @functools.wraps(connect)
    def connected(database, *args, **options):
        if ":memory:" in str(database) or "mode=memory" in str(database) or str(database) == "":
            return connect(database, *args, **options)
        # The factory can also be the sixth one.
        args = list(args)
        factory = args[4] if len(args) > 4 else options.pop("factory", module.Connection)
        if isinstance(factory, type):
            factory = type(factory.__name__, (Connected, factory), {})
        if len(args) > 4:
            args[4] = factory
        else:
            options["factory"] = factory
        connection = connect(database, *args, **options)
        save_connection("sqlite")
        return connection

    for holder in (module, sys.modules.get("sqlite3")):
        if holder is not None:
            holder.connect = connected


# ---- Start ---------------------------------------------------------------------

real_listen = socket.socket.listen


def listen(self, *args):
    real_listen(self, *args)
    try:
        own_ports.add(self.getsockname()[1])
    except (OSError, IndexError, TypeError):
        pass


def method(name, wrap):
    def patch(module):
        *path, last = name.split(".")
        holder = functools.reduce(getattr, path, module)
        setattr(holder, last, wrap(getattr(holder, last)))

    return patch


def start():
    socket.socket.listen = listen
    crashed = sys.excepthook

    def excepthook(kind, error, trace):
        if isinstance(error, Exception):
            log({"crashed": hide(api.describe_error(error))})
        crashed(kind, error, trace)

    sys.excepthook = excepthook
    _, errors = api.watch_errors(lambda text: log({"caught": hide(text)}))
    pymysql = at_keywords("MySQL", mysql_port(False), {"unix_socket": None})
    api.after_import(dict(errors, **{
        "http.client": patch_http, "urllib3.connection": patch_http, "httpx._transports.default": patch_httpx,
        "aiohttp.connector": patch_aiohttp, "aiohttp.client_proto": patch_aiohttp_protocol, "sqlite3.dbapi2": patch_sqlite,
        "psycopg2": patch_psycopg2, "psycopg.connection": patch_psycopg("Connection"),
        "psycopg.connection_async": patch_psycopg("AsyncConnection"), "asyncpg.connect_utils": patch_asyncpg,
        "pg8000.core": method("CoreConnection.__init__", at_keywords("PostgreSQL", pg8000_port, {"unix_sock": None, "ssl_context": None})),
        "pymysql.connections": method("Connection.__init__", pymysql), "aiomysql.connection": method("Connection.__init__", pymysql),
        "MySQLdb.connections": method("Connection.__init__", at_keywords("MySQL", mysql_port(True), {"unix_socket": ""})),
        "mysql.connector.abstracts": method(
            "MySQLConnectionAbstract.config", at_keywords("MySQL", mysql_port(True), {"unix_socket": None, "ssl_disabled": True})),
    }))


start()

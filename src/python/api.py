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


def launch():
    """Run the command with this file loaded into every Python it starts."""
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


def install():
    """Take over the app's requests, and send it the saved one once it listens."""
    import http.client
    import logging
    import socket
    import sysconfig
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
                    self.rfile.read(1)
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
        with lock:
            if origin not in servers:
                server = Server(("127.0.0.1", 0), Answers)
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
            import asyncio

            try:
                port = stand_in(request.url.host, request.url.port)
            except OSError as error:
                raise module.ClientConnectorError(request.connection_key, error) from error
            _, protocol = await asyncio.get_running_loop().create_connection(self._factory, "127.0.0.1", port)
            return protocol

        module.TCPConnector._create_connection = create

    # ---- Every other connection ---------------------------------------------

    def refuse(host, port):
        log({"missed": "a connection to {}:{}".format(host, port)})
        say("The connection to {}:{} was refused".format(host, port))
        return "Repro has no saved answers of {}:{}".format(host, port)

    def connect_socket(real):
        def connect(self, address):
            if isinstance(address, tuple) and not is_local(address[0]):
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

    # ---- Errors that the app handles ----------------------------------------

    caught = []
    libraries = tuple(
        os.path.normcase(os.path.realpath(path)) + os.sep
        for name, path in sysconfig.get_paths().items() if name in ("stdlib", "platstdlib", "purelib", "platlib") and path
    )

    def is_own_code(file):
        path = os.path.normcase(os.path.realpath(file))
        return not (
            file.startswith("<") or file == __file__ or "site-packages" in path or "dist-packages" in path or path.startswith(libraries))

    def note(error):
        if not isinstance(error, BaseException) or getattr(error, "_repro_seen", False):
            return
        try:
            error._repro_seen = True
        except Exception:
            pass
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
        text += " (in {})".format(function) if function and function != "<module>" else ""
        caught.append(text)
        # The request may be answered by another process.
        log({"caught": text})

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
        "urllib3.connection": patch_urllib3, "httpx._transports.default": patch_httpx, "aiohttp.connector": patch_aiohttp,
        "wsgiref.handlers": patch_wsgiref, "flask.app": patch_flask,
        "bottle": patch_bottle, "socketserver": patch_socketserver,
    }
    if send:
        patches.update({
            "werkzeug.serving": patch_werkzeug, "django.utils.autoreload": patch_django, "uvicorn.config": patch_uvicorn,
            "hypercorn.run": patch_hypercorn,
        })
    after_import(patches)

    # ---- The request that failed --------------------------------------------

    if not send:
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
        import base64

        body = request.get("body") or ""
        body = base64.b64decode(body) if request.get("encoding") == "base64" else body.encode("utf-8")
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
            own = {"status": status}
            data = read_json(text)
            own.update({"text": text[:2000]} if data is None else {"json": hide_data(data)})
            found = notes()
            if found:
                own["caught"] = found[0]
            address = "http://localhost" + hide_url(url)
            log({"own": {"request": {"method": method, "url": address}, "answer": own}})
            # A page about the error says nothing new.
            text = "" if text.lstrip().startswith("<") else " ".join(text.split())[:200]
            say("{} {} -> {} {}".format(method, address, status, text).rstrip())
            for error in found[:1]:
                say(error)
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

    def notes():
        """Errors of this process, or of another one that belongs to the app."""
        if caught or not log_file or not os.path.exists(log_file):
            return caught
        with open(log_file, encoding="utf-8") as file:
            entries = [json.loads(line) for line in file if line.endswith("\n")]
        return [entry["caught"] for entry in entries if "caught" in entry]


if __name__ == "__main__":
    sys.exit(launch())

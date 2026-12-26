# Runs the project's tests with pytest or unittest and writes what failed.
# Arguments: the report file, the runner, and the test to run, if only one.
# With `serve` before them, it stays loaded and runs the test once for each
# line it reads.
import json
import os
import sys

serving = sys.argv[1] == "serve"
report, runner, only = (sys.argv[1 + serving:] + [None])[:3]
# `python -m pytest` looks for modules in the current folder first.
sys.path[0] = os.getcwd()
failed, passed = [], []
FILE = "(file)"


def add(file, name, message, frame=None):
    failed.append({"file": file, "name": name, "message": message, "frame": frame})


def describe(error, trace):
    """The error as a traceback ends, and the function that raised it."""
    text = str(error)
    message = type(error).__name__ + (": " + text if text else "")
    while trace and trace.tb_next:
        trace = trace.tb_next
    # An assertion belongs to the test itself.
    if not trace or isinstance(error, AssertionError):
        return message, None
    code = trace.tb_frame.f_code
    return message, [code.co_filename, trace.tb_lineno, code.co_name]


def split(nodeid):
    file, _, name = nodeid.partition("::")
    return file, name or FILE


def run_pytest():
    from importlib.util import find_spec

    import pytest

    class Plugin:
        @pytest.hookimpl(hookwrapper=True)
        def pytest_runtest_makereport(self, item, call):
            result = (yield).get_result()
            if result.passed and result.when == "call":
                passed.append(item.nodeid)
            if result.failed:
                if call.excinfo:
                    # Without the frames that `__tracebackhide__` hides.
                    found = describe(call.excinfo.value, call.excinfo.tb)
                else:
                    found = str(result.longrepr), None
                add(*split(item.nodeid), *found)

        def pytest_collectreport(self, report):
            if report.failed:
                lines = str(report.longrepr).splitlines()
                errors = [line[1:].strip() for line in lines if line.startswith("E  ")]
                add(split(report.nodeid)[0], FILE, "\n".join(errors or lines[-1:]))

    options = ["--rootdir=.", "-q", "--tb=no", "--maxfail=0", "--continue-on-collection-errors", "-p", "no:randomly"]
    # These would run tests in other processes, or slow every run down.
    options += ["-n0"] if find_spec("xdist") else []
    options += ["--no-cov"] if find_spec("pytest_cov") else []
    sys.argv = ["pytest"]
    return int(pytest.main(options + ([only] if only else []), plugins=[Plugin()]))


def run_unittest():
    import unittest
    from importlib import import_module

    files = {}
    for folder, folders, names in os.walk("."):
        folders[:] = sorted(name for name in folders if name.isidentifier() and name != "__pycache__")
        for name in sorted(names):
            if name.startswith("test") and name.endswith(".py"):
                path = os.path.relpath(os.path.join(folder, name)).replace(os.sep, "/")
                files[path[:-3].replace("/", ".")] = path
    wanted, _, selected = (only or "").partition("::")

    class Result(unittest.TestResult):
        def place(self, test):
            name = test.id()
            return self.path, name[len(self.module) + 1:] if name.startswith(self.module + ".") else name

        def addSuccess(self, test):
            passed.append("::".join(self.place(test)))

        def addFailure(self, test, error):
            add(*self.place(test), *describe(error[1], error[2]))

        addError = addFailure

        def addSubTest(self, test, subtest, error):
            if error:
                self.addFailure(test, error)

        def addUnexpectedSuccess(self, test):
            add(*self.place(test), "Unexpected success")

    sys.argv = ["unittest"]
    result = Result()
    loader = unittest.TestLoader()
    for module, path in files.items():
        if wanted and wanted != path:
            continue
        result.module, result.path = module, path
        try:
            loaded = import_module(module)
        except (Exception, SystemExit) as error:
            add(path, FILE, *describe(error, error.__traceback__))
            continue
        # A failed `setUpClass` has a name such as "setUpClass (CartTest)".
        if selected and "(" not in selected:
            try:
                tests = loader.loadTestsFromName(selected, loaded)
            except AttributeError:
                continue
        else:
            tests = loader.loadTestsFromModule(loaded)
        tests.run(result)
    return 0


def run():
    del failed[:], passed[:]
    code = run_pytest() if runner == "pytest" else run_unittest()
    with open(report, "w", encoding="utf-8") as file:
        json.dump({"code": code, "failed": failed, "passed": passed}, file)


def is_local(module, root):
    """Whether a module comes from the copy, and not from a package."""
    try:
        places = [module.__file__] if getattr(module, "__file__", None) else list(module.__path__)
        return any(os.path.normcase(os.path.abspath(place)).startswith(root) for place in places)
    except Exception:
        return False


def serve():
    """Answers end with a line that holds a record separator and a status
    code. 64 means that only a new process can tell."""
    import importlib
    import io
    import linecache

    if runner == "pytest":
        import pytest
    # Tests may print, also from other programs they start.
    answers = os.fdopen(os.dup(1), "w", encoding="utf-8", newline="\n")
    os.dup2(os.open(os.devnull, os.O_WRONLY), 1)
    root = os.path.normcase(os.getcwd()) + os.sep
    before = dict(os.environ), list(sys.path), list(sys.meta_path), os.getcwd()
    outputs = sys.stdout, sys.stderr
    left_copy = getattr(sys, "repro_left_copy", bool)
    for _ in sys.stdin:
        errors = sys.stderr = io.StringIO()
        try:
            run()
            code = 64 if left_copy() else 0
        except BaseException as error:
            print(type(error).__name__, error, file=errors)
            code = 70
        sys.stdout, sys.stderr = outputs
        # The next run has to load the project's files again.
        for name, module in list(sys.modules.items()):
            if name != "__main__" and is_local(module, root):
                del sys.modules[name]
        os.chdir(before[3])
        os.environ.clear()
        os.environ.update(before[0])
        sys.path[:], sys.meta_path[:] = before[1], before[2]
        importlib.invalidate_caches()
        linecache.clearcache()
        answers.write("{}\n\x1e{}\n".format(errors.getvalue().replace("\x1e", ""), code))
        answers.flush()


serve() if serving else run()

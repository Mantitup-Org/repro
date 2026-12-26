# Python runs this file, as `sitecustomize`, before a command in a copy of the
# project. It keeps the copy apart from the original: an editable install
# would otherwise import the original's files, and any smaller copy would seem
# to work. It also hides packages while dependencies are removed.
import os
import sys


def repro():
    here = os.path.dirname(os.path.abspath(__file__))
    normal = lambda path: os.path.normcase(os.path.abspath(path))
    sys.path[:] = [path for path in sys.path if not path or normal(path) != normal(here)]
    copy = os.environ.get("REPRO_COPY")
    if not copy:
        return
    settings = {}
    with open(os.path.join(here, "settings"), encoding="utf-8") as file:
        for line in file:
            name, *values = line.rstrip("\n").split("\t")
            settings.setdefault(name, []).append(values)
    root = settings["root"][0][0]
    sites = {normal(path) for path, in settings.get("site", [])}
    kept = [normal(path) for path, in settings.get("keep", [])] + sorted(sites)

    def within(path, folder):
        return path == folder or path.startswith(folder.rstrip(os.sep) + os.sep)

    def moved(path):
        """The place in the copy of a path in the original."""
        full = normal(path)
        if not within(full, normal(root)) or any(within(full, folder) for folder in kept):
            return None
        return os.path.join(copy, os.path.relpath(os.path.abspath(path), root))

    sys.path[:] = [path and moved(path) or path for path in sys.path]
    for place, in settings.get("place", []):
        sys.path.append(os.path.normpath(os.path.join(copy, place)))
    # setuptools finds some editable packages through a table of folders.
    for finder in sys.meta_path:
        table = getattr(sys.modules.get(getattr(finder, "__module__", "")), "MAPPING", None)
        if isinstance(table, dict):
            for name, path in table.items():
                table[name] = moved(path) or path

    packages = {name: modules.split(",") for name, modules in settings.get("package", [])}
    hidden = set()
    try:
        with open(os.path.join(copy, ".repro-hidden"), encoding="utf-8") as file:
            hidden = set(file.read().split())
    except OSError:
        pass
    modules = {name for package in hidden for name in packages.get(package, [])}
    modules -= {name for package, names in packages.items() if package not in hidden for name in names}
    modules |= {name for name, in settings.get("own", [])}
    if modules:
        hide(modules, hidden, lambda path: normal(path) in sites)

    import atexit

    @atexit.register
    def left_copy():
        for module in list(sys.modules.values()):
            path = getattr(module, "__file__", None)
            if isinstance(path, str) and moved(path):
                with open(os.path.join(copy, ".repro-outside"), "w", encoding="utf-8") as file:
                    file.write(path)
                return True
        return False

    sys.repro_left_copy = left_copy
    script = os.environ.get("REPRO_API_SCRIPT")
    if script:
        # Gives the program saved answers instead of a network (`api.py`).
        from importlib.util import module_from_spec, spec_from_file_location

        spec = spec_from_file_location("repro_api", script)
        module = sys.modules["repro_api"] = module_from_spec(spec)
        spec.loader.exec_module(module)
        module.install()


def hide(modules, packages, in_site):
    """Make installed packages look as if they were not installed."""
    from importlib.machinery import PathFinder

    find_spec = PathFinder.find_spec
    find_distributions = PathFinder.find_distributions

    def spec(cls, fullname, path=None, target=None):
        if path is None and fullname in modules:
            path = [entry for entry in sys.path if not in_site(entry)]
        return find_spec(fullname, path, target)

    def distributions(cls, *args, **kwargs):
        for package in find_distributions(*args, **kwargs):
            folder = os.path.basename(str(getattr(package, "_path", "")))
            name = folder.split("-")[0].replace("_", "-").replace(".", "-").lower()
            if name not in packages:
                yield package

    PathFinder.find_spec = classmethod(spec)
    PathFinder.find_distributions = classmethod(distributions)


repro()
del repro, hide

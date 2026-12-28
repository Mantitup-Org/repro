# Runs inside the project's own Python, 3.8 or later, so files are read with
# the parser of the version that runs them. It only needs the standard library.
import ast
import io
import json
import keyword
import os
import re
import sys
import tokenize

OPEN, CLOSE = "([{", ")]}"
SKIPPED = {
    tokenize.COMMENT, tokenize.NL, tokenize.NEWLINE, tokenize.INDENT, tokenize.DEDENT, tokenize.ENDMARKER,
}
FUNCTIONS = (ast.FunctionDef, ast.AsyncFunctionDef)


class Source:
    """One parsed file, with positions in UTF-8 bytes."""

    def __init__(self, text):
        self.base = 0
        if text.startswith("\ufeff"):
            text, self.base = text[1:], 3
        if "\r" in text.replace("\r\n", "") or "\f" in text:
            raise ValueError("it has line breaks Repro cannot count")
        self.tree = ast.parse(text)
        self.data = text.encode()
        self.lines = text.split("\n")
        self.starts = [0]
        for line in self.lines:
            self.starts.append(self.starts[-1] + len(line.encode()) + 1)
        self.tokens = []
        for token in tokenize.generate_tokens(io.StringIO(text, newline="").readline):
            self.tokens.append((token.type, token.string, self.char(token.start), self.char(token.end)))
        self.comments = {}
        for kind, _, start, end in self.tokens:
            if kind == tokenize.COMMENT:
                self.comments[self.row(start)] = (start, end)

    def char(self, position):
        row, column = position
        if row > len(self.lines):
            return len(self.data)
        return self.starts[row - 1] + len(self.lines[row - 1][:column].encode())

    def row(self, at):
        """The line that holds a byte, counted from zero."""
        low, high = 0, len(self.starts) - 1
        while low < high:
            middle = (low + high + 1) // 2
            if self.starts[middle] <= at:
                low = middle
            else:
                high = middle - 1
        return low

    def first(self, node):
        return self.starts[node.lineno - 1] + node.col_offset

    def start(self, node):
        """The first byte, with decorators."""
        decorators = getattr(node, "decorator_list", None)
        return self.data.rindex(b"@", 0, self.first(decorators[0])) if decorators else self.first(node)

    def end(self, node):
        return self.starts[node.end_lineno - 1] + node.end_col_offset

    def end_of_line(self, node):
        """The end of a statement, with a comment that follows it."""
        end = self.end(node)
        comment = self.comments.get(self.row(end))
        between = self.data[end:comment[0]] if comment and comment[0] >= end else b"x"
        return comment[1] if not between.strip(b" \t;") else end

    def lead(self, start, floor):
        """Move up over the comment lines that belong to a statement."""
        row = self.row(start)
        column = start - self.starts[row]
        if self.data[self.starts[row]:start].strip():
            return start
        while row > 0 and row - 1 in self.comments:
            above = self.comments[row - 1][0]
            if above - self.starts[row - 1] != column or above < floor:
                break
            if self.data[self.starts[row - 1]:above].strip():
                break
            row, start = row - 1, above
        return start


def suites(tree):
    """Every list of statements, with the header it cannot exist without.

    Yields (statements, clause). A clause, such as `else:`, can go together
    with its statements. The others need at least one statement.
    """
    for node in ast.walk(tree):
        body = getattr(node, "body", None)
        if isinstance(body, list) and body and not isinstance(node, ast.ExceptHandler):
            if type(node).__name__ != "match_case":
                yield node, body, None
        previous = body[-1] if isinstance(body, list) and body else None
        for handler in getattr(node, "handlers", []):
            yield node, handler.body, previous
            previous = handler.body[-1]
        for name in ("orelse", "finalbody"):
            clause = getattr(node, name, None)
            if isinstance(clause, list) and clause:
                yield node, clause, previous
                previous = clause[-1]
        for case in getattr(node, "cases", []):
            yield node, case.body, case.pattern


def is_elif(source, node, statements):
    return (
        isinstance(node, ast.If)
        and statements is node.orelse
        and len(statements) == 1
        and isinstance(statements[0], ast.If)
        and source.data[source.start(statements[0]):].startswith(b"elif")
    )


def spans(source, statements):
    """The bytes each statement owns: up to the next one, or to the end of
    its line. Removing one leaves the indentation for what follows."""
    starts = []
    floor = 0
    for statement in statements:
        starts.append(source.lead(source.start(statement), floor))
        floor = source.end(statement)
    ends = starts[1:] + [source.end_of_line(statements[-1])]
    return list(zip(starts, ends))


def find_statements(source, pieces, blocks):
    for node, statements, before in suites(source.tree):
        # A `try` needs one `except` or `finally`.
        clauses = len(getattr(node, "handlers", [])) + bool(getattr(node, "finalbody", []))
        if before is not None and (clauses != 1 or statements is getattr(node, "orelse", None)):
            end = source.end_of_line(statements[-1])
            if isinstance(before, ast.stmt):
                pieces.append(("statement", source.end_of_line(before), end))
            else:
                # `case pattern:` starts where its own line starts.
                start = source.data.rindex(b"case", 0, source.start(before))
                pieces.append(("statement", start, end))
        if is_elif(source, node, statements):
            continue
        owned = spans(source, statements)
        if len(owned) == 1 and isinstance(statements[0], ast.Pass):
            continue
        pieces.extend(("statement", start, end) for start, end in owned)
        if not isinstance(node, ast.Module):
            blocks.append(owned)
    for node in ast.walk(source.tree):
        decorators = getattr(node, "decorator_list", None) or []
        starts = [source.data.rindex(b"@", 0, source.first(decorator)) for decorator in decorators]
        # A decorated definition itself begins at `def` or `class`.
        starts.append(source.first(node) if decorators else 0)
        pieces.extend(("statement", a, b) for a, b in zip(starts, starts[1:]))


def is_stub(body):
    if len(body) != 1:
        return False
    only = body[0]
    if isinstance(only, ast.Raise):
        return isinstance(only.exc, ast.Name) and only.exc.id == "NotImplementedError"
    return isinstance(only, ast.Pass)


def find_bodies(source, pieces):
    colons = [(start, end) for kind, text, start, end in source.tokens if kind == tokenize.OP and text == ":"]
    for node in ast.walk(source.tree):
        if isinstance(node, FUNCTIONS) and not is_stub(node.body):
            first = source.start(node.body[0])
            end = max(end for start, end in colons if start < first)
            pieces.append(("body", end, source.end_of_line(node.body[-1])))


def find_lists(source, pieces):
    """Items between brackets, found by their commas: parameters, arguments,
    elements, keys and imported names."""
    strings = {getattr(tokenize, name, None) for name in ("FSTRING_START", "TSTRING_START")} - {None}
    string_ends = {getattr(tokenize, name, None) for name in ("FSTRING_END", "TSTRING_END")} - {None}
    # Each open bracket: its text, whether it follows a name, and where its
    # items begin. Replacements in f-strings use braces too, but hold no items.
    stack = []
    # The same for `from a import b, c`, which needs no brackets.
    names = None
    kind_before, before, end_before = None, "", 0
    filled = False
    for kind, text, start, end in source.tokens:
        if kind in SKIPPED:
            if names and kind in (tokenize.NEWLINE, tokenize.COMMENT) and not stack:
                if len(names) > 1:
                    # No comma may be left at the end, so all but the first
                    # own the comma before them. The first has its turn next.
                    pieces.append(("later", names[0], names[1]))
                    starts = [comma - 1 for comma in names[1:]]
                    pieces.extend(("list", a, b) for a, b in zip(starts, starts[1:] + [end_before]))
                names = None
            continue
        if kind in strings:
            stack.append(("", False, []))
        elif kind in string_ends:
            stack.pop()
            filled = True
        elif kind == tokenize.OP and text in OPEN:
            follows = kind_before == tokenize.NAME and not keyword.iskeyword(before) or before in (")", "]")
            in_string = bool(stack) and not stack[-1][0]
            stack.append((text, follows, None if in_string else [end]))
            names, filled = None, False
        elif kind == tokenize.OP and text in CLOSE and stack:
            opened, follows, marks = stack.pop()
            if marks is not None:
                single = len(marks) == 1
                if filled:
                    marks.append(start)
                # `a[0]` needs its index, and `(a + b)` its contents.
                needed = single and (opened == "(" and not follows or opened == "[" and follows)
                if not needed:
                    pieces.extend(("list", a, b) for a, b in zip(marks, marks[1:]))
            filled = True
        elif kind == tokenize.OP and text == ",":
            marks = stack[-1][2] if stack else names
            if marks is not None:
                marks.append(end)
            filled = False
        else:
            filled = True
            if text == "import" and not stack:
                names = [end]
        kind_before, before, end_before = kind, text, end


def find_annotations(source, pieces):
    for node in ast.walk(source.tree):
        if isinstance(node, ast.arg) and node.annotation:
            start = source.start(node) + len(node.arg.encode())
            pieces.append(("list", start, source.end(node.annotation)))
        elif isinstance(node, FUNCTIONS) and node.returns:
            start = source.data.rindex(b"->", 0, source.start(node.returns))
            while source.data[start - 1:start] in (b" ", b"\t"):
                start -= 1
            end = source.data.index(b":", source.end(node.returns))
            pieces.append(("list", start, end))
        elif isinstance(node, ast.AnnAssign) and node.value and isinstance(node.target, ast.Name):
            pieces.append(("list", source.end(node.target), source.end(node.annotation)))


def nest(pieces):
    """Add how many pieces of the same kind hold each one."""
    result = []
    for kind in ("body", "statement", "list"):
        inside = []
        for start, end in sorted({(s, e) for k, s, e in pieces if k == kind and s < e}, key=lambda p: (p[0], -p[1])):
            while inside and inside[-1] <= start:
                inside.pop()
            if inside and inside[-1] < end:
                continue
            result.append([kind, len(inside), start, end])
            inside.append(end)
    return result + [["list", 1, start, end] for kind, start, end in pieces if kind == "later"]


def dotted(node):
    parts = []
    while isinstance(node, ast.Attribute):
        parts.append(node.attr)
        node = node.value
    if not isinstance(node, ast.Name):
        return None
    return ".".join([node.id] + parts[::-1])


def base_name(node):
    return "." * (node.level or 0) + (node.module or "")


def member(base, name):
    return base + name if not base or base.endswith(".") else base + "." + name


def find_imports(source):
    """Every module an import could name. `from a import b` can name `a/b.py`."""
    found = []

    def add(node, name):
        dots = len(name) - len(name.lstrip("."))
        parts = [part for part in name[dots:].split(".") if part]
        for count in range(0 if dots else 1, len(parts) + 1):
            item = [source.base + source.start(node), source.base + source.end(node), "." * dots + ".".join(parts[:count])]
            if item not in found:
                found.append(item)

    for node in ast.walk(source.tree):
        if isinstance(node, ast.Import):
            for alias in node.names:
                add(node, alias.name)
        elif isinstance(node, ast.ImportFrom):
            for alias in node.names:
                add(node, member(base_name(node), alias.name if alias.name != "*" else ""))
        elif isinstance(node, ast.Call) and node.args and (dotted(node.func) or "").endswith("import_module"):
            if isinstance(node.args[0], ast.Constant) and isinstance(node.args[0].value, str):
                add(node, node.args[0].value)
    return found


def own_nodes(function):
    """The nodes of a function without those of functions inside it."""
    waiting = list(function.body)
    while waiting:
        node = waiting.pop()
        yield node
        if not isinstance(node, FUNCTIONS + (ast.Lambda, ast.ClassDef)):
            waiting.extend(ast.iter_child_nodes(node))


def is_none(node):
    return node is None or isinstance(node, ast.Constant) and node.value is None


def ends(body):
    """How a block always ends: with a "value", with an "error", or None."""
    for node in body:
        if isinstance(node, ast.Return):
            return None if is_none(node.value) else "value"
        if isinstance(node, ast.Raise):
            return "error"
        found = None
        if isinstance(node, ast.If):
            found = both([node.body, node.orelse])
        elif isinstance(node, (ast.With, ast.AsyncWith)):
            found = ends(node.body)
        elif isinstance(node, ast.Try):
            normal = ends(node.body) or ends(node.orelse)
            found = ends(node.finalbody) or normal and both([[*node.body, *node.orelse]] + [h.body for h in node.handlers])
        elif type(node).__name__ == "Match":
            last = node.cases[-1]
            complete = last.guard is None and getattr(last.pattern, "pattern", 0) is None
            found = both([case.body for case in node.cases]) if complete else None
        elif isinstance(node, ast.While) and isinstance(node.test, ast.Constant) and node.test.value:
            found = "value"
        if found:
            return found
    return None


def both(bodies):
    found = [ends(body) for body in bodies]
    if not all(found):
        return None
    return "value" if "value" in found else "error"


def find_facts(source):
    """What the code sets, reads, returns and passes. See `hollow.rs`."""
    facts = {"returning": set(), "silent": set(), "fields": set(), "read": set()}
    calls, parameters = {}, {}

    def text(node):
        return node.value if isinstance(node, ast.Constant) and isinstance(node.value, str) else None

    def visit(node, scope, in_class):
        for child in ast.iter_child_nodes(node):
            inner, class_body = scope, False
            if isinstance(child, ast.ClassDef):
                inner, class_body = scope + child.name + ".", True
                fields = [item for item in child.body if isinstance(item, ast.AnnAssign)]
                if child.decorator_list and fields:
                    parameters[child.name] = len(fields)
            elif isinstance(child, FUNCTIONS):
                inner = scope + child.name + "."
                own = list(own_nodes(child))
                yields = any(isinstance(n, (ast.Yield, ast.YieldFrom)) for n in own)
                answers = yields or any(isinstance(n, ast.Return) and not is_none(n.value) for n in own)
                end = "value" if yields else ends(child.body)
                if end != "error":
                    # A lookup that sometimes gives `None` still has to look.
                    facts["returning" if answers else "silent"].add(scope + child.name)
                    facts["returning" if end else "silent"].add(scope + child.name + " always")
                a = child.args
                count = len(getattr(a, "posonlyargs", [])) + len(a.args) + len(a.kwonlyargs)
                static = any(dotted(d) == "staticmethod" for d in child.decorator_list)
                count -= 1 if in_class and not static and count else 0
                parameters[scope.split(".")[-2] if child.name == "__init__" and in_class else child.name] = count
            elif isinstance(child, ast.Dict):
                facts["fields"].update(map(text, child.keys))
            elif isinstance(child, ast.Subscript) and isinstance(child.ctx, ast.Store):
                # Python 3.8 wraps the key once more.
                key = child.slice if isinstance(child.slice, ast.Constant) else getattr(child.slice, "value", None)
                facts["fields"].add(text(key))
            elif isinstance(child, ast.Call):
                facts["fields"].update(k.arg for k in child.keywords if k.arg)
                name = (dotted(child.func) or "").split(".")[-1] or getattr(child.func, "attr", "")
                if name in ("get", "pop") and child.args:
                    facts["read"].add(text(child.args[0]))
                elif name == "getattr" and len(child.args) > 1:
                    facts["read"].add(text(child.args[1]))
                spread = any(isinstance(a, ast.Starred) for a in child.args) or any(k.arg is None for k in child.keywords)
                if name and not spread:
                    count = len(child.args) + len(child.keywords)
                    # Another function may call it without what matters here.
                    place = scope + " " + name
                    calls[place] = min(count, calls.get(place, count))
            elif isinstance(child, ast.Attribute) and isinstance(child.ctx, ast.Store):
                facts["fields"].add(child.attr)
            visit(child, inner, class_body)

    visit(source.tree, "", False)
    for found in facts.values():
        found.discard(None)
    return {**{name: sorted(found) for name, found in facts.items()}, "calls": calls, "parameters": parameters}


def outline(text):
    source = Source(text)
    pieces, blocks = [], []
    find_statements(source, pieces, blocks)
    find_bodies(source, pieces)
    find_lists(source, pieces)
    find_annotations(source, pieces)
    base = source.base
    return {
        "edits": [[kind, depth, base + start, base + end] for kind, depth, start, end in nest(pieces)],
        "blocks": [[[base + start, base + end] for start, end in block] for block in blocks],
        "imports": find_imports(source),
        "facts": find_facts(source),
    }


class CannotMerge(Exception):
    pass


def is_main_block(node):
    return (
        isinstance(node, ast.If)
        and isinstance(node.test, ast.Compare)
        and isinstance(node.test.left, ast.Name)
        and node.test.left.id == "__name__"
    )


def written(alias):
    return alias.name + (" as " + alias.asname if alias.asname else "")


def merge(files):
    """One file from several. Each comes after the files it imports, and the
    last is the one that stays. Imports between them are dropped, other
    imports go to the top, and `cart.total()` becomes `total()`."""
    futures, imports, parts = set(), [], []
    for number, (_, text, local) in enumerate(files):
        last = number == len(files) - 1
        source = Source(text)
        local = set(local)
        modules, edits, names = set(), [], []
        for node, statements, _ in suites(source.tree):
            top = isinstance(node, ast.Module)
            changed = {}
            for index, item in enumerate(statements):
                docstring = index == 0 and isinstance(item, ast.Expr) and isinstance(item.value, ast.Constant)
                if top and not last and (is_main_block(item) or docstring and isinstance(item.value.value, str)):
                    changed[index] = ""
                if not isinstance(item, (ast.Import, ast.ImportFrom)):
                    continue
                kept, aliases = [], []
                if isinstance(item, ast.ImportFrom) and item.module == "__future__":
                    futures.update(alias.name for alias in item.names)
                    changed[index] = ""
                    continue
                for alias in item.names:
                    if isinstance(item, ast.Import):
                        if alias.name in local:
                            modules.add(alias.asname or alias.name)
                        else:
                            kept.append(written(alias))
                        continue
                    base = base_name(item)
                    if member(base, alias.name) in local:
                        modules.add(alias.asname or alias.name)
                    elif base in local:
                        if alias.asname and alias.asname != alias.name:
                            aliases.append(alias.asname + " = " + alias.name)
                    else:
                        kept.append(written(alias))
                if kept:
                    head = "import " if isinstance(item, ast.Import) else "from " + base_name(item) + " import "
                    line = head + ", ".join(kept)
                    if not top:
                        aliases.insert(0, line)
                    elif line not in imports:
                        imports.append(line)
                if top or len(kept) < len(item.names):
                    changed[index] = "; ".join(aliases)
            if not top and changed and len(changed) == len(statements) and not any(changed.values()):
                changed[0] = "pass"
            for index, new in changed.items():
                start, end = source.start(statements[index]), source.end_of_line(statements[index])
                if not new:
                    row = source.starts[source.row(start)]
                    if not source.data[row:start].strip() and source.data[end:end + 1] in (b"\n", b"\r", b""):
                        start, end = row, min(end + (2 if source.data[end:end + 1] == b"\r" else 1), len(source.data))
                edits.append((start, end, new))
        whole = set()
        for node in ast.walk(source.tree):
            if isinstance(node, ast.Attribute):
                name = dotted(node.value)
                if name in modules:
                    edits.append((source.start(node), source.end(node) - len(node.attr.encode()), ""))
                    whole.update(id(part) for part in ast.walk(node.value))
        for node in ast.walk(source.tree):
            if isinstance(node, ast.Name) and node.id in modules and id(node) not in whole:
                raise CannotMerge(node.id + " is used as a value")
        data, at = [], 0
        for start, end, new in sorted(edits):
            if start < at:
                continue
            data += [source.data[at:start], new.encode()]
            at = end
        data.append(source.data[at:])
        part = b"".join(data).decode().strip("\r\n")
        if part.strip():
            parts.append(part)
    if futures:
        imports.insert(0, "from __future__ import " + ", ".join(sorted(futures)))
    if imports:
        parts.insert(0, "\n".join(imports))
    return "\n\n".join(parts) + "\n"


class CannotIsolate(Exception):
    pass


# Methods and functions that a test runner calls by itself.
CALLED = re.compile(r"_?(async)?_?(setup|teardown)|pytest|load_tests$|runtest$|__", re.IGNORECASE)


def mentions(node):
    """Every word a piece of code could use to reach something by its name.
    Fixtures are parameters, and `patch("shop.total")` has a name in a text."""
    words = set()
    for child in ast.walk(node):
        if isinstance(child, ast.Name):
            words.add(child.id)
        elif isinstance(child, ast.Attribute):
            words.add(child.attr)
        elif isinstance(child, ast.arg):
            words.add(child.arg)
        elif isinstance(child, (ast.Global, ast.Nonlocal)):
            words.update(child.names)
        elif isinstance(child, ast.Constant) and isinstance(child.value, str):
            words.update(re.findall(r"\w+", child.value))
    return words


def has_tests(node):
    return isinstance(node, ast.ClassDef) and any(
        isinstance(item, FUNCTIONS) and item.name.startswith("test") or has_tests(item) for item in node.body
    )


def is_test(node):
    return isinstance(node, FUNCTIONS) and node.name.startswith("test") or has_tests(node)


class Unit:
    """A statement of a file or a test class, or one name that it imports."""

    def __init__(self, node, body, path, alias=None):
        self.node, self.body, self.alias = node, body, alias
        self.names, self.fixed = set(), False
        self.words = set() if alias else mentions(node)
        if alias:
            self.names = {alias.asname or alias.name.split(".")[0]}
            self.fixed = alias.name == "*" or getattr(node, "module", "") == "__future__"
        elif isinstance(node, FUNCTIONS + (ast.ClassDef,)):
            self.names = {node.name}
            self.path = path + [node.name]
            fixture = all((dotted(getattr(d, "func", d)) or "").endswith("fixture") for d in node.decorator_list)
            automatic = any(k.arg == "autouse" for d in node.decorator_list for k in getattr(d, "keywords", []))
            self.fixed = CALLED.match(node.name) or automatic or not fixture and not is_test(node)
        elif isinstance(node, (ast.Assign, ast.AnnAssign)) and not path:
            targets = node.targets if isinstance(node, ast.Assign) else [node.target]
            self.names = {target.id for target in targets if isinstance(target, ast.Name)}
            self.fixed = len(self.names) < len(targets)
        else:
            self.fixed = True


def isolate(text, test):
    """The file with one of its tests. Only other tests and what nothing else
    uses are left out. A failure cannot tell which steps of a test the right
    code would need, so the test itself stays as it is."""
    source = Source(text)
    wanted = re.split(r"::|\.", test.partition("[")[0])
    units = []

    def collect(node, path):
        for item in node.body:
            if isinstance(item, (ast.Import, ast.ImportFrom)) and not path:
                units.extend(Unit(item, node.body, path, alias) for alias in item.names)
            elif not is_main_block(item):
                unit = Unit(item, node.body, path)
                units.append(unit)
                if has_tests(item):
                    # What a class holds counts only if that part stays.
                    unit.words = set().union(*map(mentions, item.bases + item.decorator_list), *map(mentions, item.keywords))
                    collect(item, unit.path)

    collect(source.tree, [])
    chosen = [unit for unit in units if getattr(unit, "path", None) and wanted[:len(unit.path)] == unit.path]
    if len(chosen) < max(1, len(wanted) - 1) or not is_test(chosen[-1].node):
        raise CannotIsolate("the test is not at the top of the file")
    # A test can come from a class this one builds on.
    inherited = [unit for unit in units if len(chosen) < len(wanted) and wanted[-1] in unit.names]
    holders = {id(unit.node.body): unit for unit in units if has_tests(unit.node)}
    kept, words = set(), set()

    def keep(wanted):
        """These, and everything they use. A class comes before its parts."""
        waiting = list(wanted)
        while waiting:
            unit = waiting.pop(0)
            holder = holders.get(id(unit.body))
            if unit in kept or holder and holder not in kept:
                continue
            kept.add(unit)
            words.update(unit.words)
            waiting += [
                other for other in units
                if other not in kept and (other.fixed or other in inherited or other.names & words)
            ]

    keep(chosen)
    keep(unit for unit in units if unit.fixed)
    # Nobody uses these by name, so they may be there for what they do. A test
    # that passes its own module on could use any of them.
    whole = words & {"__name__", "globals", "modules"}
    keep([
        unit for unit in units
        if not is_test(unit.node) and (whole or not any(unit.names & by.words for by in units if by is not unit))
    ])

    edits = []
    for unit in units:
        node, holder = unit.node, holders.get(id(unit.body))
        if unit in kept or holder and holder not in kept:
            continue
        if unit.alias:
            left = [written(other.alias) for other in units if other.node is node and other in kept]
            if unit.alias is not next(a for a in node.names if written(a) not in left):
                continue
            if left:
                head = "import " if isinstance(node, ast.Import) else "from " + base_name(node) + " import "
                edits.append((source.start(node), source.end(node), head + ", ".join(left)))
                continue
        start, end = source.row(source.start(node)), source.row(source.end(node))
        before = source.data[source.starts[start]:source.start(node)]
        after = source.data[source.end_of_line(node):source.starts[end + 1]]
        # Something else is on the same line.
        if before.strip() or after.strip():
            continue
        while start and source.lines[start - 1].startswith(before.decode() + "#"):
            start -= 1
        end += 1
        # The empty lines on one side are enough, and none may start a block.
        above = start
        while end < len(source.lines) and not source.lines[end].strip():
            line = source.lines[above - 1].strip() if above else ""
            if line and not line.endswith(":"):
                break
            above, end = max(above - (not line), 0), end + 1
        edits.append((source.starts[start], min(source.starts[end], len(source.data)), ""))
    data, at = [], 0
    for start, end, new in sorted(edits):
        data += [source.data[at:start], new.encode()]
        at = end
    data.append(source.data[at:])
    result = b"".join(data).decode().strip("\r\n") + "\n"
    ast.parse(result)
    return result


def normal(name):
    return re.sub(r"[-_.]+", "-", name).lower()


def modules_of(files):
    """The names people import from an installed package."""
    names = set()
    for file in files:
        parts = str(file).replace("\\", "/").split("/")
        first = parts[0]
        if first in ("..", ".", "__pycache__", "bin") or first.endswith((".dist-info", ".egg-info", ".data", ".pth")):
            continue
        if len(parts) > 1 or first.endswith((".py", ".so", ".pyd")):
            name = first.split(".")[0]
            if name.isidentifier():
                names.add(name)
    return sorted(names)


def uses(requires, installed):
    """The installed packages one needs. Nothing records which extras were
    asked for, so an extra counts if everything in it is installed."""
    needed, extras = set(), {}
    for line in requires:
        name = normal(re.match(r"[\w.-]+", line.strip()).group())
        marker = line.partition(";")[2].strip()
        extra = re.search(r"""extra\s*==\s*["']([^"']+)""", marker)
        if not extra:
            needed.add(name)
        elif name in installed or marker.startswith("extra"):
            extras.setdefault(extra.group(1), set()).add(name)
    for names in extras.values():
        if all(name in installed for name in names):
            needed |= names
    return sorted(name for name in needed if name in installed)


def inspect(root):
    """The version, and what is installed where the project runs."""
    from importlib import metadata
    from urllib.parse import urlparse
    from urllib.request import url2pathname

    here = os.path.dirname(os.path.abspath(__file__))
    paths = [path for path in sys.path if path and os.path.abspath(path) != here]
    real = lambda path: os.path.normcase(os.path.realpath(path))
    inside = lambda path: (real(path) + os.sep).startswith(real(root) + os.sep)
    packages, own, places, installed = {}, [], set(), False
    for package in metadata.distributions(path=paths):
        name = package.metadata["Name"]
        if not name or normal(name) in packages:
            continue
        url = json.loads(package.read_text("direct_url.json") or "{}")
        modules = modules_of(package.files or [])
        if url.get("url", "").startswith("file:") and inside(url2pathname(urlparse(url["url"]).path)):
            # The project itself. A copy of it must win over this one.
            installed = True
            if not url.get("dir_info", {}).get("editable"):
                own += modules
                for module in modules:
                    for base in ("", "src", "lib", "python"):
                        path = os.path.join(root, base, module)
                        if os.path.isdir(path) or os.path.isfile(path + ".py"):
                            places.add(base)
            continue
        packages[normal(name)] = {"version": package.version, "modules": modules, "uses": package.requires or []}
    for package in packages.values():
        package["uses"] = uses(package["uses"], packages)
    return {
        "version": ".".join(map(str, sys.version_info[:3])),
        "sites": [path for path in paths if path.rstrip("\\/").endswith(("site-packages", "dist-packages"))],
        "own": sorted(set(own)),
        "places": sorted(places),
        "installed": installed,
        "packages": packages,
    }


# Answers end with a line that holds a record separator and a status code.
def serve():
    for line in sys.stdin.buffer:
        try:
            request = json.loads(line.decode())
            if request["task"] == "outline":
                answer, code = outline(request["text"]), 0
            elif request["task"] == "isolate":
                answer, code = isolate(request["text"], request["test"]), 0
            else:
                answer, code = merge(request["files"]), 0
            answer = json.dumps(answer)
        except SyntaxError as error:
            answer, code = "{} on line {}".format(error.msg, error.lineno), 65
        except (CannotMerge, CannotIsolate, ValueError) as error:
            answer, code = str(error), 65
        except Exception as error:
            answer, code = "{}: {}".format(type(error).__name__, error), 70
        sys.stdout.buffer.write("{}\n\x1e{}\n".format(answer, code).encode())
        sys.stdout.buffer.flush()


if __name__ == "__main__":
    if sys.argv[1] == "inspect":
        sys.stdout.buffer.write(json.dumps(inspect(sys.argv[2])).encode())
    else:
        serve()

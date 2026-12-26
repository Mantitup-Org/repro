//! The files in which Python projects name their dependencies.

use std::ops::Range;

use crate::project::Files;

/// Tools whose lockfiles say how a project is installed and run. Repro cannot
/// update these lockfiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manager {
    Uv,
    Poetry,
    Pdm,
    Pipenv,
}

const LOCKFILES: &[(&str, Manager)] = &[
    ("uv.lock", Manager::Uv),
    ("poetry.lock", Manager::Poetry),
    ("pdm.lock", Manager::Pdm),
    ("Pipfile.lock", Manager::Pipenv),
];

impl Manager {
    pub fn detect(files: &Files) -> Option<Self> {
        LOCKFILES
            .iter()
            .find(|(name, _)| files.contains_key(*name))
            .map(|(_, manager)| *manager)
    }

    /// Install the locked versions. Without `package`, the project's own code
    /// is not a package any more, only files.
    pub fn install_command(self, package: bool) -> &'static str {
        match (self, package) {
            (Self::Uv, true) => "uv sync --frozen",
            (Self::Uv, false) => "uv sync --frozen --no-install-project",
            (Self::Poetry, true) => "poetry install",
            (Self::Poetry, false) => "poetry install --no-root",
            (Self::Pdm, true) => "pdm sync",
            (Self::Pdm, false) => "pdm sync --no-self",
            (Self::Pipenv, _) => "pipenv sync --dev",
        }
    }

    /// What goes before a command to run it with the installed packages.
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Uv => "uv run --no-sync ",
            Self::Poetry => "poetry run ",
            Self::Pdm => "pdm run ",
            Self::Pipenv => "pipenv run ",
        }
    }
}

/// Files that decide how Python, its tools and its packages run.
pub fn is_configuration(name: &str) -> bool {
    is_requirements(name)
        || LOCKFILES.iter().any(|(lockfile, _)| *lockfile == name)
        || [
            "pyproject.toml",
            "setup.py",
            "setup.cfg",
            "Pipfile",
            "MANIFEST.in",
            "pytest.ini",
            "tox.ini",
            "mypy.ini",
            "pyrightconfig.json",
        ]
        .contains(&name)
}

/// `requirements.txt`, `requirements-dev.txt` or `dev-requirements.txt`.
pub fn is_requirements(name: &str) -> bool {
    name.ends_with(".txt") && name.contains("requirements")
}

/// The files at the top of the project that name dependencies.
pub fn manifests(files: &Files) -> Vec<String> {
    files
        .iter()
        .filter(|(name, _)| !name.contains('/'))
        .filter(|(name, text)| !entries(name, &String::from_utf8_lossy(text)).is_empty())
        .map(|(name, _)| name.clone())
        .collect()
}

/// What `pip install` needs for the packages `files` names. With `package`,
/// the project's own code is installed too.
pub fn installs(files: &Files, package: bool) -> Vec<String> {
    let mut words = Vec::new();
    for name in manifests(files) {
        if name != "pyproject.toml" {
            words.extend(["-r".to_owned(), name]);
            continue;
        }
        let entries = entries(&name, &String::from_utf8_lossy(&files[&name]));
        let mut extras: Vec<&str> = Vec::new();
        for entry in &entries {
            // Installing the project brings its dependencies and extras.
            match entry.section.strip_prefix("project.") {
                Some(section) if package => {
                    if let Some(extra) = section.strip_prefix("optional-dependencies.")
                        && !extras.contains(&extra)
                    {
                        extras.push(extra);
                    }
                }
                _ => words.push(entry.requirement.clone()),
            }
        }
        if !extras.is_empty() {
            words.extend(["-e".to_owned(), format!(".[{}]", extras.join(","))]);
        }
    }
    if package && !words.iter().any(|word| word == "-e") {
        words.extend(["-e".to_owned(), ".".to_owned()]);
    }
    words
}

/// Whether some of the project's own package is left: code in `src`, or in a
/// folder with an `__init__.py` that does not hold tests.
pub fn has_package(files: &Files) -> bool {
    files.keys().any(|name| {
        name.ends_with(".py")
            && name.split_once('/').is_some_and(|(folder, _)| {
                folder == "src"
                    || !folder.starts_with("test")
                        && files.contains_key(&format!("{folder}/__init__.py"))
            })
    })
}

/// `words` as people type them in a shell.
pub fn quoted(words: &[String]) -> String {
    let word =
        |word: &String| match word.contains([' ', '<', '>', ';', '[', '*', '&', '|', '"', '!']) {
            true => format!("\"{}\"", word.replace('"', "'")),
            false => word.clone(),
        };
    words.iter().map(word).collect::<Vec<_>>().join(" ")
}

/// One dependency in a manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// For example `project.optional-dependencies.dev`, or "" for a line in
    /// a requirements file.
    pub section: String,
    /// The normalized name of the package.
    pub name: String,
    /// As written, such as `requests>=2.31`.
    pub requirement: String,
    /// What to remove, with the comma or line break after it.
    range: Range<usize>,
}

pub fn entries(file: &str, text: &str) -> Vec<Entry> {
    if file == "pyproject.toml" {
        pyproject(text)
    } else if is_requirements(file) {
        requirements(text)
    } else {
        Vec::new()
    }
}

/// `text` without the entries that `remove` accepts.
pub fn without(file: &str, text: &str, remove: impl Fn(&Entry) -> bool) -> String {
    let mut result = String::with_capacity(text.len());
    let mut at = 0;
    for entry in entries(file, text).iter().filter(|entry| remove(entry)) {
        result.push_str(&text[at..entry.range.start]);
        at = entry.range.end;
    }
    result.push_str(&text[at..]);
    result
}

/// Package names are the same with `-`, `_` and `.`, in any case.
pub fn normalize(name: &str) -> String {
    let mut result = String::with_capacity(name.len());
    for c in name.chars() {
        if !matches!(c, '-' | '_' | '.') {
            result.extend(c.to_lowercase());
        } else if !result.ends_with('-') {
            result.push('-');
        }
    }
    result
}

/// The normalized name at the start of `requests[socks]>=2 ; python_version > "3"`.
fn name_of(requirement: &str) -> Option<String> {
    let end = requirement
        .find(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_' | '.'))
        .unwrap_or(requirement.len());
    let name = &requirement[..end];
    let is_path = requirement[end..].starts_with([':', '/', '\\']);
    (name.starts_with(|c: char| c.is_ascii_alphanumeric()) && !is_path).then(|| normalize(name))
}

/// One requirement per line. Options such as `-r base.txt` and paths stay.
fn requirements(text: &str) -> Vec<Entry> {
    let mut found = Vec::new();
    let mut lines = text.split_inclusive('\n');
    let mut start = 0;
    while let Some(line) = lines.next() {
        let mut end = start + line.len();
        // A backslash continues the line, as with `--hash`.
        let mut last = line;
        while last.trim_end().ends_with('\\')
            && let Some(next) = lines.next()
        {
            end += next.len();
            last = next;
        }
        let requirement = line.split(" #").next().unwrap_or_default().trim();
        if let Some(name) = name_of(requirement) {
            found.push(Entry {
                section: String::new(),
                name,
                requirement: requirement.trim_end_matches('\\').trim_end().to_owned(),
                range: start..end,
            });
        }
        start = end;
    }
    found
}

/// The lists of `[project]`, `[project.optional-dependencies]` and
/// `[dependency-groups]`. Everything else in the file keeps its layout.
fn pyproject(text: &str) -> Vec<Entry> {
    let mut found = Vec::new();
    let mut table = String::new();
    let mut at = 0;
    while at < text.len() {
        let line_end = text[at..].find('\n').map_or(text.len(), |end| at + end + 1);
        let line = &text[at..line_end];
        let trimmed = line.trim_start();
        if trimmed.starts_with('[') {
            table = trimmed
                .trim_start_matches('[')
                .split(']')
                .next()
                .unwrap_or_default()
                .replace([' ', '"', '\''], "");
            at = line_end;
            continue;
        }
        let Some((key, value)) = line.split_once('=').filter(|_| !trimmed.starts_with('#')) else {
            at = line_end;
            continue;
        };
        if !value.trim_start().starts_with('[') {
            at = line_end;
            continue;
        }
        let open = at + key.len() + 1 + value.find('[').unwrap_or_default();
        let key = key.trim().trim_matches(['"', '\'']);
        let wanted = match table.as_str() {
            "project" => key == "dependencies",
            "project.optional-dependencies" | "dependency-groups" => true,
            _ => false,
        };
        let (strings, end) = array(text, open);
        if wanted {
            for (inside, range) in strings {
                if let Some(name) = name_of(&text[inside.clone()]) {
                    found.push(Entry {
                        section: format!("{table}.{key}"),
                        name,
                        requirement: text[inside].to_owned(),
                        range,
                    });
                }
            }
        }
        at = end;
    }
    found
}

/// The text of a string in an array, and what to remove with it.
type Item = (Range<usize>, Range<usize>);

/// The strings in the array that opens at `open`, and where the array ends.
/// Each comes with the range to remove: from the end of the item before it
/// to its own comma. Tables inside the array are skipped.
fn array(text: &str, open: usize) -> (Vec<Item>, usize) {
    let bytes = text.as_bytes();
    let mut strings = Vec::new();
    let mut depth = 0;
    let mut from = open + 1;
    let mut last: Option<Range<usize>> = None;
    let mut at = open;
    while at < bytes.len() {
        match bytes[at] {
            b'#' => at = text[at..].find('\n').map_or(text.len(), |end| at + end),
            quote @ (b'"' | b'\'') => {
                let start = at + 1;
                at = start;
                while at < bytes.len() && bytes[at] != quote {
                    at += if bytes[at] == b'\\' && quote == b'"' {
                        2
                    } else {
                        1
                    };
                }
                if depth == 1 {
                    last = Some(start..at.min(text.len()));
                }
            }
            b'[' | b'{' => depth += 1,
            b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    if let Some(inside) = last {
                        let end = inside.end + 1;
                        strings.push((inside, from..end));
                    }
                    return (strings, at + 1);
                }
            }
            b',' if depth == 1 => {
                if let Some(inside) = last.take() {
                    strings.push((inside, from..at + 1));
                }
                from = at + 1;
            }
            _ => {}
        }
        at += 1;
    }
    (Vec::new(), text.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(file: &str, text: &str) -> Vec<String> {
        entries(file, text)
            .iter()
            .map(|e| format!("{}:{}", e.section, e.requirement))
            .collect()
    }

    #[test]
    fn edits_requirements_files_line_by_line() {
        let text = "# base\n-r base.txt\nrequests[socks]>=2 ; python_version > \"3\"  # http\n\
                    Flask_Login==0.6 \\\n    --hash=sha256:aa\n./local\npkg @ https://x.org/p.whl\n";
        assert_eq!(
            names("requirements.txt", text),
            [
                ":requests[socks]>=2 ; python_version > \"3\"",
                ":Flask_Login==0.6",
                ":pkg @ https://x.org/p.whl"
            ]
        );
        assert_eq!(
            without("requirements.txt", text, |e| e.name == "flask-login"),
            text.replace("Flask_Login==0.6 \\\n    --hash=sha256:aa\n", "")
        );
    }

    #[test]
    fn edits_the_lists_in_pyproject() {
        let text = r#"[project]
name = "app"
keywords = ["requests"]
dependencies = [
    "requests>=2",  # http
    'rich',
]

[project.optional-dependencies]
dev = ["pytest", "mypy>=1"]

[dependency-groups]
lint = [{include-group = "dev"}, "ruff"]

[tool.other]
dependencies = ["no"]
"#;
        assert_eq!(
            names("pyproject.toml", text),
            [
                "project.dependencies:requests>=2",
                "project.dependencies:rich",
                "project.optional-dependencies.dev:pytest",
                "project.optional-dependencies.dev:mypy>=1",
                "dependency-groups.lint:ruff",
            ]
        );
        let fewer = without("pyproject.toml", text, |e| {
            ["rich", "pytest", "ruff"].contains(&e.name.as_str())
        });
        assert!(
            fewer.contains("dependencies = [\n    \"requests>=2\",\n]"),
            "{fewer}"
        );
        assert!(fewer.contains("dev = [ \"mypy>=1\"]"), "{fewer}");
        assert!(
            fewer.contains("lint = [{include-group = \"dev\"},]"),
            "{fewer}"
        );
        assert!(fewer.contains("dependencies = [\"no\"]"), "{fewer}");
    }

    #[test]
    fn installs_what_the_manifests_name() {
        let project = "[project]\ndependencies = [\"requests>=2\"]\n\
                       [project.optional-dependencies]\ndev = [\"pytest\"]\n\
                       [dependency-groups]\nlint = [\"ruff\"]\n";
        let files = |list: &[(&str, &str)]| -> Files {
            list.iter()
                .map(|(name, text)| ((*name).to_owned(), text.as_bytes().into()))
                .collect()
        };
        let own = files(&[("pyproject.toml", project), ("src/shop/cart.py", "")]);
        assert!(has_package(&own));
        assert_eq!(quoted(&installs(&own, true)), "ruff -e \".[dev]\"");
        assert_eq!(
            quoted(&installs(&own, false)),
            "\"requests>=2\" pytest ruff"
        );
        let plain = files(&[
            ("requirements.txt", "requests\n"),
            ("requirements-dev.txt", "# none left\n"),
            ("tests/__init__.py", ""),
        ]);
        assert!(!has_package(&plain));
        assert_eq!(quoted(&installs(&plain, false)), "-r requirements.txt");
    }

    #[test]
    fn knows_configuration_from_code() {
        for name in [
            "pyproject.toml",
            "requirements-dev.txt",
            "uv.lock",
            "setup.py",
        ] {
            assert!(is_configuration(name), "{name}");
        }
        for name in ["main.py", "notes.txt", "conftest.py"] {
            assert!(!is_configuration(name), "{name}");
        }
        assert_eq!(normalize("Foo._-Bar"), "foo-bar");
    }
}

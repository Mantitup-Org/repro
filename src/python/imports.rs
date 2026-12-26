//! Which file a Python import names.

use crate::project::Files;

/// The project file for `specifier`, such as `shop.cart` or `..money`, when
/// `from` imports it.
///
/// Where Python looks depends on how it was started. This tries the folders
/// that usually are on the import path: those above `from` that are not
/// packages themselves, then `src`, then anything that fits. A wrong guess
/// only costs a trial.
pub fn resolve(from: &str, specifier: &str, files: &Files) -> Option<String> {
    let folder = from.rsplit_once('/').map_or("", |(folder, _)| folder);
    let name = specifier.trim_start_matches('.');
    let level = specifier.len() - name.len();
    let path = name.replace('.', "/");
    let find = |folder: &str| {
        let base = join(folder, &path);
        [format!("{base}.py"), join(&base, "__init__.py")]
            .into_iter()
            .find(|name| files.contains_key(name))
    };
    if level > 0 {
        let mut base = folder;
        for _ in 1..level {
            if base.is_empty() {
                return None;
            }
            base = base.rsplit_once('/').map_or("", |(above, _)| above);
        }
        return find(base);
    }
    let mut above = vec![folder];
    while let Some(last) = above.last().filter(|last| !last.is_empty()) {
        above.push(last.rsplit_once('/').map_or("", |(above, _)| above));
    }
    let (packages, plain): (Vec<&str>, Vec<&str>) = above
        .into_iter()
        .partition(|folder| files.contains_key(&join(folder, "__init__.py")));
    plain
        .into_iter()
        .chain(["src"])
        .chain(packages)
        .find_map(find)
        .or_else(|| {
            let ends = [format!("/{path}.py"), format!("/{path}/__init__.py")];
            files
                .keys()
                .filter(|name| ends.iter().any(|end| name.ends_with(end)))
                .min_by_key(|name| name.len())
                .cloned()
        })
}

fn join(folder: &str, name: &str) -> String {
    match (folder.is_empty(), name.is_empty()) {
        (true, _) => name.to_owned(),
        (_, true) => folder.to_owned(),
        _ => format!("{folder}/{name}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_modules_where_python_looks() {
        let files: Files = [
            "main.py",
            "utils.py",
            "shop/__init__.py",
            "shop/cart.py",
            "shop/utils.py",
            "shop/api/__init__.py",
            "shop/api/views.py",
            "src/lib/core.py",
            "tests/helpers.py",
            "tests/test_cart.py",
            "backend/app/models.py",
        ]
        .iter()
        .map(|name| ((*name).to_owned(), b""[..].into()))
        .collect();
        let found = |from: &str, name: &str| resolve(from, name, &files).unwrap_or_default();
        assert_eq!(found("main.py", "shop"), "shop/__init__.py");
        assert_eq!(found("main.py", "shop.cart"), "shop/cart.py");
        // A package's own files are not on the import path.
        assert_eq!(found("shop/cart.py", "utils"), "utils.py");
        assert_eq!(found("shop/cart.py", ".utils"), "shop/utils.py");
        assert_eq!(found("shop/api/views.py", "..cart"), "shop/cart.py");
        assert_eq!(found("shop/api/views.py", "."), "shop/api/__init__.py");
        assert_eq!(found("shop/api/views.py", ".."), "shop/__init__.py");
        assert_eq!(found("tests/test_cart.py", "helpers"), "tests/helpers.py");
        assert_eq!(found("tests/test_cart.py", "lib.core"), "src/lib/core.py");
        assert_eq!(
            found("tests/test_cart.py", "app.models"),
            "backend/app/models.py"
        );
        assert_eq!(found("main.py", "json"), "");
        assert_eq!(found("main.py", "...x"), "");
    }
}

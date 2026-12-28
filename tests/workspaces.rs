//! Projects with several packages, which npm, pnpm and Yarn link to their
//! folders. They need only Node.js.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use repro::project::{Files, Workspace};

const BOOM: &str = "function boom() {\n  throw new Error('shared is broken');\n}\n\
                    function unused() {}\nmodule.exports = { boom };\n";

/// `packages/app` uses `@shop/shared`, and `left`, which is installed at the
/// top.
struct Shop(Workspace);

impl Shop {
    fn new(shared: &str, files: &[(&str, &str)]) -> Self {
        let shop = Self(Workspace::new(&Files::new()).unwrap());
        shop.write(
            "package.json",
            r#"{"private": true, "workspaces": ["packages/*"]}"#,
        );
        shop.write(
            "packages/app/package.json",
            r#"{"name": "@shop/app", "dependencies": {"@shop/shared": "1.0.0", "left": "1.0.0"}}"#,
        );
        shop.write("packages/shared/package.json", shared);
        shop.write("node_modules/left/package.json", r#"{"name": "left"}"#);
        shop.write("node_modules/left/index.js", "module.exports = 1;\n");
        for (name, text) in files {
            shop.write(name, text);
        }
        link(&shop.root());
        shop
    }

    fn root(&self) -> PathBuf {
        self.0.path().join("shop")
    }

    fn out(&self) -> PathBuf {
        self.0.path().join("small")
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.root().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn repro(&self, command: &str, folder: &str, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_repro"))
            .arg(command)
            .arg(self.root().join(folder))
            .args(args)
            .arg("--out")
            .arg(self.out())
            .output()
            .unwrap()
    }
}

/// What `npm install` does for a package of the workspace.
fn link(root: &Path) {
    let script = "const fs = require('fs'); fs.mkdirSync('node_modules/@shop', { recursive: true }); \
                  fs.symlinkSync(require('path').resolve('packages/shared'), \
                  'node_modules/@shop/shared', 'junction')";
    let done = Command::new("node")
        .args(["--eval", script])
        .current_dir(root)
        .status();
    assert!(done.unwrap().success());
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// What the result prints for somebody who only has the exported folder.
fn elsewhere(out: &Path, script: &str) -> String {
    link(out);
    let output = Command::new("node").arg(script).current_dir(out).output();
    stderr(&output.unwrap())
}

const APP: &str = "const { boom } = require('@shop/shared');\nconst spare = 1;\nboom();\n";

#[test]
fn keeps_the_code_of_a_package_the_failure_needs() {
    let shop = Shop::new(
        r#"{"name": "@shop/shared", "main": "index.js"}"#,
        &[
            ("packages/app/index.js", APP),
            ("packages/shared/index.js", BOOM),
        ],
    );
    let output = shop.repro("reduce", "", &["--run", "node packages/app/index.js"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let shared = fs::read_to_string(shop.out().join("packages/shared/index.js")).unwrap();
    assert!(shared.contains("shared is broken"), "{shared}");
    assert!(!shared.contains("function unused"), "{shared}");
    let error = elsewhere(&shop.out(), "packages/app/index.js");
    assert!(error.contains("Error: shared is broken"), "{error}");
    let original = fs::read_to_string(shop.root().join("packages/shared/index.js"));
    assert_eq!(original.unwrap(), BOOM);
}

#[test]
fn keeps_the_built_code_of_a_package_that_runs_from_it() {
    let shop = Shop::new(
        r#"{"name": "@shop/shared", "exports": {".": {"require": "./dist/index.js"}}}"#,
        &[
            ("packages/app/index.js", APP),
            ("packages/shared/src/index.ts", "export const source = 1;\n"),
            ("packages/shared/dist/index.js", BOOM),
            ("packages/app/dist/old.js", "stale\n"),
        ],
    );
    let output = shop.repro("reduce", "", &["--run", "cd packages/app && node index.js"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let error = elsewhere(&shop.out(), "packages/app/index.js");
    assert!(error.contains("Error: shared is broken"), "{error}");
    assert!(!shop.out().join("packages/shared/src").exists());
    assert!(!shop.out().join("packages/app/dist").exists());
}

#[test]
fn never_keeps_another_error_for_a_part_that_needs_the_rest() {
    let shop = Shop::new(
        r#"{"name": "@shop/shared", "main": "index.js"}"#,
        &[
            ("packages/app/index.js", APP),
            (
                "packages/app/left.js",
                "require('left');\nthrow new Error('mine');\n",
            ),
            ("packages/app/alone.js", "throw new Error('mine');\n"),
            ("packages/app/lost.js", "require('nowhere');\n"),
            ("packages/shared/index.js", BOOM),
        ],
    );
    let root = shop.root();
    for (script, package) in [("index.js", "@shop/shared"), ("left.js", "left")] {
        let run = format!("node {script}");
        for command in ["reduce", "scan"] {
            let output = shop.repro(command, "packages/app", &["--run", &run]);
            let text = stderr(&output);
            assert!(!output.status.success(), "{text}");
            assert!(!text.contains("Verified"), "{text}");
            assert!(
                text.contains(&format!("The project uses {package}, ")),
                "{text}"
            );
            let how = format!(
                "Run Repro on {} with --run \"cd packages/app && {run}\".",
                root.display()
            );
            assert!(text.contains(&how), "{text}");
            assert!(!shop.out().exists());
        }
    }
    // These need nothing from above, also when a package is really missing.
    for script in ["alone.js", "lost.js"] {
        let output = shop.repro(
            "reduce",
            "packages/app",
            &["--run", &format!("node {script}")],
        );
        assert!(output.status.success(), "{}", stderr(&output));
        fs::remove_dir_all(shop.out()).unwrap();
    }
}

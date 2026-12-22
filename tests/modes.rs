//! Reduce runtime errors, failing tests and build errors.
//!
//! The runtime example needs only Node.js. The others need their packages:
//!
//! ```text
//! npm ci --ignore-scripts --prefix examples/pricing
//! npm ci --ignore-scripts --prefix examples/gallery
//! cargo test --test modes -- --include-ignored
//! ```

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use repro::project::{Workspace, canonical};

fn example(name: &str) -> PathBuf {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    canonical(&examples.join(name)).unwrap()
}

/// Run `repro reduce` on an example and return the exported folder, which
/// lives as long as the returned workspace.
fn reduce(name: &str, args: &[&str]) -> (Workspace, PathBuf) {
    let temporary = Workspace::new(&Default::default()).unwrap();
    let out = temporary.path().join("small");
    let output: Output = Command::new(env!("CARGO_BIN_EXE_repro"))
        .arg("reduce")
        .arg(example(name))
        .args(args)
        .arg("--out")
        .arg(&out)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    (temporary, out)
}

/// Code files in the exported folder, with forward slashes.
fn code_files(out: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for dir in ["src", "tests"] {
        let Ok(entries) = fs::read_dir(out.join(dir)) else {
            continue;
        };
        for entry in entries {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            found.push(format!("{dir}/{name}"));
        }
    }
    found.sort();
    found
}

fn read(out: &Path, name: &str) -> String {
    fs::read_to_string(out.join(name)).unwrap()
}

#[test]
fn reduces_an_uncaught_error_to_one_file() {
    let (_temporary, out) = reduce("orders", &["--run", "node src/index.js"]);
    assert_eq!(code_files(&out), ["src/index.js"]);
    let code = read(&out, "src/index.js");
    assert!(code.contains("order.coupon.code"), "{code}");
    assert!(code.lines().count() <= 25, "{code}");
    let readme = read(&out, "README.md");
    assert!(readme.contains("node src/index.js"), "{readme}");
    assert!(readme.contains("at discountFor"), "{readme}");

    // The folder fails the same way on its own.
    let run = Command::new("node")
        .arg("src/index.js")
        .current_dir(&out)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(
        stderr.contains("Cannot read properties of undefined (reading 'code')"),
        "{stderr}"
    );
}

#[test]
#[ignore = "needs `npm ci` in examples/pricing"]
fn reduces_a_failing_vitest_test_and_its_dependencies() {
    let (_temporary, out) = reduce("pricing", &["--test", "discount code"]);
    assert_eq!(code_files(&out), ["tests/cart.test.ts"]);
    let code = read(&out, "tests/cart.test.ts");
    for needed in ["Math.floor", "toBe(240)"] {
        assert!(code.contains(needed), "{needed} in {code}");
    }
    let manifest = read(&out, "package.json");
    assert!(manifest.contains("\"vitest\""), "{manifest}");
    assert!(!manifest.contains("\"typescript\""), "{manifest}");
    let readme = read(&out, "README.md");
    assert!(
        readme.contains("cart totals > applies a discount code"),
        "{readme}"
    );
}

#[test]
#[ignore = "needs `npm ci` in examples/gallery"]
fn reduces_a_vite_build_error() {
    let (_temporary, out) = reduce("gallery", &["--build", "npx vite build"]);
    let card = read(&out, "src/card.ts");
    assert!(
        card.contains("import { formatDate } from \"./dates\""),
        "{card}"
    );
    assert!(!code_files(&out).contains(&"src/filters.ts".to_owned()));
    let manifest = read(&out, "package.json");
    assert!(!manifest.contains("nanoid"), "{manifest}");
    assert!(manifest.contains("\"vite\""), "{manifest}");
    let readme = read(&out, "README.md");
    assert!(readme.contains("is not exported by"), "{readme}");
}

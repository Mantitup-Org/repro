//! End-to-end checks for the free local investigation tools.
use repro::json::Value;
use repro::project::Workspace;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn temp() -> Workspace {
    Workspace::new(&Default::default()).unwrap()
}
fn repro() -> Command {
    Command::new(env!("CARGO_BIN_EXE_repro"))
}
fn success(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}
fn git(root: &Path, args: &[&str]) -> String {
    success(
        Command::new("git")
            .current_dir(root)
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgSign=false",
                "-c",
                "core.hooksPath=.empty-hooks",
            ])
            .args(args)
            .output()
            .unwrap(),
    )
}

#[test]
fn bisect_finds_transition_and_preserves_index_and_worktree() {
    let work = temp();
    let root = work.path();
    git(root, &["init", "-q"]);
    let mut commits = Vec::new();
    let entry = root.join("main.js");
    for n in 0..5 {
        let code = if n < 2 {
            "void 0;"
        } else {
            "throw new Error('checkout failed');"
        };
        fs::write(&entry, format!("// {n}\n{code}\n")).unwrap();
        git(root, &["add", "main.js"]);
        git(root, &["commit", "-qm", "fixture"]);
        commits.push(git(root, &["rev-parse", "HEAD"]));
    }
    fs::write(&entry, "staged").unwrap();
    git(root, &["add", "main.js"]);
    fs::write(&entry, "unstaged").unwrap();
    let run = |good: &str| {
        repro()
            .arg("bisect")
            .arg(root)
            .args(["--good", good, "--run", "node main.js"])
            .output()
            .unwrap()
    };
    assert_eq!(success(run(&commits[0])), commits[2]);
    let invalid = run(&commits[2]);
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("already has"));
    assert_eq!(git(root, &["rev-parse", "HEAD"]), commits[4]);
    assert_eq!(git(root, &["show", ":main.js"]), "staged");
    assert_eq!(fs::read_to_string(entry).unwrap(), "unstaged");
}

#[test]
fn issue_keeps_the_verification_warning_and_does_not_read_source() {
    let work = temp();
    fs::write(work.path().join("README.md"),"# Reproduction of TS2322\n\nRun these commands in this folder.\n\nExpected failure:\n\nTS2322\n\n**Status** · UNVERIFIED.").unwrap();
    fs::write(work.path().join("private.js"), "Not for sharing").unwrap();
    let draft = success(repro().arg("issue").arg(work.path()).output().unwrap());
    assert!(draft.contains("## Actual behavior") && draft.contains("UNVERIFIED"));
    assert!(!draft.contains("Not for sharing"));
}

#[test]
fn mcp_runs_scoped_tools_and_refuses_commands() {
    let work = temp();
    let dir = work.path().join("shop");
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join("package.json"),
        r#"{"name":"fixture","scripts":{"build":"node fail.js"}}"#,
    )
    .unwrap();
    fs::write(dir.join("fail.js"), "throw new Error('missing price');").unwrap();
    let mut child = repro()
        .arg("mcp")
        .arg(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let input = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"fixture","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"repro_scan","arguments":{"run":"echo nope"}}}
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"repro_scan","arguments":{}}}
{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"repro_reduce","arguments":{"pick":1}}}
"#;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let text = success(child.wait_with_output().unwrap());
    let messages: Vec<_> = text
        .lines()
        .map(|line| Value::parse(line).unwrap())
        .collect();
    assert_eq!(messages.len(), 5, "{text}");
    assert_eq!(
        messages[1]
            .get("result")
            .unwrap()
            .get("tools")
            .unwrap()
            .items()
            .len(),
        2
    );
    assert!(messages[2].get("error").is_some());
    for msg in &messages[3..] {
        let result = msg.get("result").unwrap();
        assert_eq!(result.get("isError"), Some(&Value::Bool(false)), "{text}");
        assert!(result.write("").contains("missing price"), "{text}");
    }
    assert!(
        fs::read_dir(work.path())
            .unwrap()
            .flatten()
            .any(|f| f.path().join("1-build/README.md").is_file()),
        "{text}"
    );
}

#[test]
fn mcp_rejects_changed_selections_and_incomplete_scans() {
    let work = temp();
    let dir = work.path().join("app");
    fs::create_dir(&dir).unwrap();
    let manifest = dir.join("package.json");
    fs::write(
        &manifest,
        r#"{"name":"fixture","scripts":{"build":"node fail.js"}}"#,
    )
    .unwrap();
    let script = dir.join("fail.js");
    fs::write(&script, "throw new Error('missing first');").unwrap();
    let mut child = repro()
        .arg("mcp")
        .arg(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut call = |id: u8, method: &str, params: &str| {
        writeln!(
            input,
            r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{params}}}"#
        )
        .unwrap();
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        Value::parse(&line).unwrap().get("result").unwrap().clone()
    };
    let scan = r#"{"name":"repro_scan"}"#;
    let reduce = r#"{"name":"repro_reduce","arguments":{"pick":1}}"#;
    call(1, "initialize", "{}");
    assert_eq!(
        call(2, "tools/call", reduce).get("isError"),
        Some(&Value::Bool(true))
    );
    let first = call(3, "tools/call", scan);
    assert!(first.write("").contains("first"), "{first:?}");
    fs::write(&script, "throw new Error('missing second');").unwrap();
    let stale = call(4, "tools/call", reduce);
    assert_eq!(stale.get("isError"), Some(&Value::Bool(true)));
    assert!(
        stale.write("").contains("selected failure changed"),
        "{stale:?}"
    );
    fs::write(manifest, "{}").unwrap();
    let runner = dir.join("node_modules/vitest");
    fs::create_dir_all(&runner).unwrap();
    fs::write(runner.join("package.json"), r#"{"bin":"index.js"}"#).unwrap();
    fs::write(runner.join("index.js"), "process.exit(1)").unwrap();
    let incomplete = call(5, "tools/call", scan);
    assert_eq!(incomplete.get("isError"), Some(&Value::Bool(true)));
    assert!(
        incomplete.write("").contains("Scan incomplete"),
        "{incomplete:?}"
    );
    assert!(!incomplete.write("").contains("No failures found"));
    drop(input);
    assert!(child.wait().unwrap().success());
    assert!(
        !fs::read_dir(work.path())
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("repro-export-"))
    );
}

fn npm(dir: &Path, action: &str) {
    let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
    success(
        Command::new(npm)
            .current_dir(dir)
            .args([
                action,
                "--ignore-scripts",
                "--no-audit",
                "--no-fund",
                "--offline",
            ])
            .output()
            .unwrap(),
    );
}

#[test]
fn detective_replays_local_tarballs_without_network_or_project_edits() {
    let work = temp();
    let root = work.path().join("app");
    fs::create_dir(&root).unwrap();
    let previous = work.path().join("old.json");
    for major in [1, 2] {
        let pkg = temp();
        fs::write(
            pkg.path().join("package.json"),
            format!(r#"{{"name":"repro-fixture","version":"{major}.0.0"}}"#),
        )
        .unwrap();
        fs::write(
            pkg.path().join("index.js"),
            format!("module.exports = {major};"),
        )
        .unwrap();
        npm(pkg.path(), "pack");
        let archive = format!("repro-fixture-{major}.0.0.tgz");
        fs::copy(pkg.path().join(&archive), root.join(&archive)).unwrap();
        fs::write(
            root.join("package.json"),
            format!(r#"{{"name":"shop","dependencies":{{"repro-fixture":"file:{archive}"}}}}"#),
        )
        .unwrap();
        npm(&root, "install");
        if major == 1 {
            fs::copy(root.join("package-lock.json"), &previous).unwrap();
            git(&root, &["init", "-q"]);
            git(&root, &["add", "package-lock.json"]);
            git(&root, &["commit", "-qm", "before update"]);
        }
    }
    fs::write(
        root.join("main.js"),
        "if(require('repro-fixture')===2) throw new Error('regression');",
    )
    .unwrap();
    let before = fs::read(root.join("package-lock.json")).unwrap();
    for source in [previous.as_path(), Path::new("HEAD")] {
        let answer = success(
            repro()
                .arg("dependencies")
                .arg(&root)
                .arg("--from")
                .arg(source)
                .args(["--run", "node main.js"])
                .output()
                .unwrap(),
        );
        assert_eq!(answer, "repro-fixture@1.0.0");
    }
    assert_eq!(fs::read(root.join("package-lock.json")).unwrap(), before);
    assert_eq!(
        fs::read_to_string(root.join("node_modules/repro-fixture/index.js")).unwrap(),
        "module.exports = 2;"
    );
}

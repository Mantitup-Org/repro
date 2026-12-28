//! Bisect first-parent history without checking out anything in the user's tree.
use repro::project::{Files, Project, Workspace, built_files, write_files};
use repro::runner::{self, Limits};
use repro::typescript::Compiler;
use std::io;
use std::path::Path;

use super::{ReduceOptions, Ui, fails, npm, observe, reduce};

fn git(root: &Path, args: &[&str], index: Option<&Path>) -> io::Result<String> {
    let mut cmd = runner::command("git", &["HOME", "USERPROFILE"]);
    cmd.current_dir(root).args(args);
    if let Some(path) = index {
        cmd.env("GIT_INDEX_FILE", path);
    }
    let output = runner::run(&mut cmd, Limits::seconds(60))?;
    Ok(output
        .success()
        .map_err(io::Error::other)?
        .trim_end()
        .to_owned())
}

fn resolve(root: &Path, rev: &str) -> io::Result<String> {
    git(
        root,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{rev}^{{commit}}"),
        ],
        None,
    )
}

/// Read a tracked lockfile relative to this project, including a package in a monorepo.
pub(super) fn lockfile(root: &Path, revision: &str) -> io::Result<Vec<u8>> {
    let hash = resolve(root, revision)?;
    let blob = format!("{hash}:./package-lock.json");
    Ok(git(root, &["cat-file", "blob", &blob], None)?.into_bytes())
}

fn snapshot(
    root: &Path,
    hash: &str,
    built: &Files,
    check: &ReduceOptions,
) -> io::Result<Workspace> {
    let scratch = Workspace::new(&Files::new())?;
    let index = scratch.path().join("index");
    let work = Workspace::new(&Files::new())?;
    // The index is disposable and checkout-index only writes below the prefix.
    git(root, &["read-tree", hash], Some(&index))?;
    let prefix = format!(
        "--prefix={}/",
        work.path().to_string_lossy().replace('\\', "/")
    );
    git(root, &["checkout-index", "--all", &prefix], Some(&index))?;
    if work.path().join("node_modules").exists() {
        return Err(io::Error::other("Tracked node_modules is unsupported."));
    }
    if check.settings.install {
        if !work.path().join("package.json").is_file() {
            return Err(io::Error::other(
                "--install works with npm projects. Without it, every revision uses the packages \
                 that are installed now.",
            ));
        }
        npm(&work, "ci", check)?;
    } else if root.join("node_modules").is_dir() {
        let compiler = Compiler::new(
            root.to_owned(),
            &check.config,
            "",
            Limits::seconds(check.settings.timeout),
        );
        write_files(work.path(), built)?;
        work.link_packages(&compiler, &[String::new()])?;
    }
    Ok(work)
}

pub(super) fn search(
    root: &Path,
    good: &str,
    bad: &str,
    check: &ReduceOptions,
    ui: &Ui,
) -> io::Result<()> {
    if !git(root, &["rev-parse", "--show-prefix"], None)?.is_empty() {
        return Err(io::Error::other(
            "Choose the Git repository root for bisect.",
        ));
    }
    let good = resolve(root, good)?;
    let bad = resolve(root, bad)?;
    let range = format!("{good}..{bad}");
    let list = git(
        root,
        &["rev-list", "--first-parent", "--reverse", &range],
        None,
    )?;
    let commits: Vec<_> = list.lines().collect();
    if commits.is_empty() || resolve(root, &format!("{}^1", commits[0]))? != good {
        return Err(io::Error::other(
            "--good must be an earlier first-parent ancestor of --bad.",
        ));
    }
    ui.banner("bisect", format!("/   {} commits", commits.len()));
    ui.info(if check.settings.install {
        "Running npm ci per revision"
    } else {
        "Using current installed packages for all revisions"
    });
    // Git does not have the build output of workspace packages. Like the
    // installed packages, it is the current one in every revision.
    let mut built = Files::new();
    if !check.settings.install && root.join("node_modules").is_dir() {
        let output = built_files(root, &Project::scan(root)?)?;
        built.extend(output.fixed);
        built.extend(output.sources);
    }
    let report = observe((&snapshot(root, &bad, &built, check)?, root), check, None)?;
    let target = reduce::choose(&report, check)?;
    ui.info(format!("Tracking {target}"));
    let probe = |hash: &str| -> io::Result<bool> {
        let result = snapshot(root, hash, &built, check)
            .and_then(|work| observe((&work, root), check, Some(target)))
            .and_then(|report| fails(&report, target))
            .map_err(|err| io::Error::other(format!("Cannot classify {hash}: {err}")))?;
        ui.info(format!(
            "{}  {}",
            &hash[..10],
            if result { "FAIL" } else { "PASS" }
        ));
        Ok(result)
    };
    if probe(&good)? {
        return Err(io::Error::other(
            "The --good commit already has the selected failure.",
        ));
    }
    let (mut lo, mut hi) = (0, commits.len() - 1);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if probe(commits[mid])? {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    let previous = if lo == 0 { &good } else { commits[lo - 1] };
    ui.ok(format!("Passing parent: {previous}"));
    ui.ok(format!(
        "First failing commit (assuming one transition): {}",
        commits[lo]
    ));
    repro::say!("{}", commits[lo]);
    Ok(())
}

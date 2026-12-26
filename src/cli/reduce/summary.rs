//! The final screen of `repro reduce`.

use std::path::Path;
use std::time::Duration;

use repro::oracle::Failure;
use repro::project::{Files, count_lines};

use crate::cli::ui::{self, Color, Ui};

const BAR: usize = 30;
const SHARE_BAR: usize = 18;

pub struct Summary<'a> {
    /// For example `TS2322` or `failing test`.
    pub title: &'a str,
    /// The target at its final position.
    pub target: &'a Failure,
    /// What stayed the same, such as "same file, code and message".
    pub kept: &'a str,
    pub before: &'a Files,
    pub after: &'a Files,
    pub trials: usize,
    pub elapsed: Duration,
    /// How the clean check went, or why it failed.
    pub verified: Result<&'a str, &'a str>,
    /// For example `TypeScript 5.9.3`.
    pub tool: &'a str,
    /// Dependencies removed from the manifests.
    pub removed_dependencies: &'a [String],
    /// The names of the manifests, such as `package.json`.
    pub manifests: &'a str,
    pub out: &'a Path,
    /// Commands a maintainer runs in the folder.
    pub commands: &'a [String],
}

pub fn print(ui: &Ui, summary: &Summary) {
    let (files_before, files_after) = (summary.before.len(), summary.after.len());
    let (lines_before, lines_after) = (count_lines(summary.before), count_lines(summary.after));

    ui.blank();
    ui.section(&format!("Result  /  {} reproduction", summary.title));
    let status = match summary.verified {
        Ok(_) => ui.paint(Color::Good, "Verified"),
        Err(_) => ui.paint(Color::Bad, "Unverified"),
    };
    repro::note!(
        "{status}   {} · {} · {} in {}   {}",
        ui::count(files_after, "file"),
        ui::count(lines_after, "line"),
        ui::count(summary.trials, "trial"),
        ui::duration(summary.elapsed),
        ui.paint(Color::Dim, summary.tool.to_lowercase())
    );
    let detail = summary.verified.unwrap_or_else(|reason| reason);
    repro::note!("  {}", ui.paint(Color::Dim, detail));

    ui.blank();
    let fraction = |lines: usize| lines as f64 / lines_before.max(1) as f64;
    let size = |files: usize, lines: usize| {
        format!(
            "{:>9} {:>12}",
            ui::count(files, "file"),
            ui::count(lines, "line")
        )
    };
    repro::note!(
        "Before  {}   {}",
        ui.bar(1.0, BAR, Color::Dim),
        size(files_before, lines_before)
    );
    repro::note!(
        "After   {}   {}   {}",
        ui.bar(fraction(lines_after), BAR, Color::Good),
        size(files_after, lines_after),
        ui.paint(
            Color::Good,
            format!("-{:.1}% lines", reduction(lines_before, lines_after))
        )
    );
    if summary.verified.is_ok() {
        ui.ok(format!(
            "{} · replayed twice · your project is unchanged",
            summary.kept
        ));
    }

    ui.blank();
    ui.section("The error");
    print_error(ui, summary.target);

    ui.blank();
    ui.section("What's left");
    print_files(ui, summary.after, lines_after);
    let removed = files_before.saturating_sub(files_after);
    if removed > 0 {
        repro::note!(
            "{}",
            ui.paint(
                Color::Dim,
                format!("{} removed", ui::count(removed, "file"))
            )
        );
    }
    if !summary.removed_dependencies.is_empty() {
        repro::note!(
            "{}",
            ui.paint(
                Color::Dim,
                format!(
                    "{} removed from {}: {}",
                    ui::count(summary.removed_dependencies.len(), "dependency"),
                    summary.manifests,
                    summary.removed_dependencies.join(", ")
                )
            )
        );
    }

    ui.blank();
    let folder = quote(summary.out);
    ui.hint("Open the reproduction", &[format!("code {folder}")]);
    let mut steps = vec![format!("cd {folder}")];
    steps.extend(summary.commands.iter().cloned());
    ui.hint("Check it like a maintainer", &steps);
}

fn print_error(ui: &Ui, target: &Failure) {
    let mut lines = target.text.lines();
    repro::note!(
        "{} {}",
        ui.paint(Color::Bad, "×"),
        ui.paint(Color::Bold, lines.next().unwrap_or_default())
    );
    for line in lines {
        repro::note!("  {}", ui.paint(Color::Dim, line));
    }
}

/// Each remaining file with its share of the remaining lines, largest first.
fn print_files(ui: &Ui, files: &Files, total: usize) {
    let mut sizes: Vec<(&String, usize)> = files
        .iter()
        .map(|(name, content)| (name, String::from_utf8_lossy(content).lines().count()))
        .collect();
    sizes.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    for (name, lines) in sizes {
        let share = lines as f64 / total.max(1) as f64;
        repro::note!(
            "{}   {:>5.1}%   {:>4} lines   {name}",
            ui.bar(share, SHARE_BAR, Color::Accent),
            share * 100.0,
            lines
        );
    }
}

fn reduction(before: usize, after: usize) -> f64 {
    if before == 0 {
        return 0.0;
    }
    (before - after.min(before)) as f64 * 100.0 / before as f64
}

fn quote(path: &Path) -> String {
    let path = path.display().to_string();
    if path.contains(' ') {
        format!("\"{path}\"")
    } else {
        path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_the_share_of_lines_removed() {
        assert_eq!(format!("{:.1}", reduction(240, 63)), "73.8");
        assert_eq!(reduction(0, 0), 0.0);
        assert_eq!(quote(Path::new("C:/my app")), "\"C:/my app\"");
    }
}

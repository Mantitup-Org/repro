//! How Repro looks. In a terminal it uses color and redraws its progress
//! line. In a pipe or a log the same messages arrive as plain text.

mod progress;
mod style;

use std::fmt::Display;
use std::io::IsTerminal;
use std::time::Duration;

pub use progress::Progress;
pub use style::{Color, Style};

/// The width of section rules.
pub const WIDTH: usize = 64;

const LOGO: [&str; 3] = [
    "█▀▀▄ █▀▀▀ █▀▀▄ █▀▀▄ ▄▀▀▄",
    "█▄▄▀ █▄▄  █▄▄▀ █▄▄▀ █  █",
    "█  █ █▄▄▄ █    █  █ ▀▄▄▀",
];

pub struct Ui {
    pub style: Style,
    /// Show the logo. Logs and pipes go without it unless colors are forced.
    banner: bool,
    /// Standard error is a terminal, where a line can be redrawn in place.
    pub live: bool,
}

impl Ui {
    pub fn new() -> Self {
        let style = Style::for_stderr();
        let terminal = std::io::stderr().is_terminal();
        Self {
            style,
            banner: terminal || style::forced(),
            live: terminal && style.ansi,
        }
    }

    pub fn paint(&self, color: Color, text: impl Display) -> String {
        self.style.paint(color, text)
    }

    /// The logo and the command. Logs and pipes go without it.
    pub fn banner(&self, command: &str, subject: impl Display) {
        if self.banner {
            repro::note!("{}\n", heading(self.style, command, subject));
        }
    }

    pub fn ok(&self, text: impl Display) {
        repro::note!("{} {text}", self.paint(Color::Good, "✓"));
    }

    pub fn info(&self, text: impl Display) {
        repro::note!("{} {text}", self.paint(Color::Accent, "◆"));
    }

    pub fn warn(&self, text: impl Display) {
        repro::note!("{} {text}", self.paint(Color::Warn, "!"));
    }

    pub fn error(&self, message: impl Display) {
        let message = message.to_string();
        let mut lines = message.lines();
        let first = lines.next().unwrap_or_default();
        if self.banner {
            self.blank();
        }
        repro::note!(
            "{} {}",
            self.paint(Color::Bad, "× Error:"),
            self.paint(Color::Bold, first)
        );
        for line in lines {
            repro::note!("{line}");
        }
    }

    pub fn blank(&self) {
        repro::note!("");
    }

    /// A bold title followed by a rule to the full width.
    pub fn section(&self, title: &str) {
        let rule = "─".repeat(WIDTH.saturating_sub(title.chars().count() + 1));
        repro::note!(
            "{} {}",
            self.paint(Color::Bold, title),
            self.paint(Color::Dim, rule)
        );
    }

    /// A suggested next step and the commands for it, one per line.
    pub fn hint(&self, title: &str, commands: &[String]) {
        repro::note!("{}", self.paint(Color::Good, title));
        for command in commands {
            repro::note!("{command}");
        }
    }

    /// A horizontal bar `width` characters long, filled by `fraction`.
    pub fn bar(&self, fraction: f64, width: usize, color: Color) -> String {
        let filled = filled_cells(fraction, width);
        format!(
            "{}{}",
            self.paint(color, "━".repeat(filled)),
            self.paint(Color::Dim, "─".repeat(width - filled))
        )
    }
}

/// The logo with the version, the command and what it works on.
pub fn heading(style: Style, command: &str, subject: impl Display) -> String {
    let logo = LOGO.map(|line| style.paint(Color::Accent, line)).join("\n");
    format!(
        "{logo}\n{}   {}   {}",
        style.paint(Color::Dim, concat!("v", env!("CARGO_PKG_VERSION"))),
        style.paint(Color::Bold, command),
        style.paint(Color::Dim, subject)
    )
}

/// For example `1 error` or `3 errors`.
pub fn count(number: usize, word: &str) -> String {
    // "dependency" becomes "dependencies", but "day" becomes "days".
    let consonant_y = word.ends_with('y')
        && !matches!(word.chars().rev().nth(1), Some('a' | 'e' | 'i' | 'o' | 'u'));
    match number {
        1 => format!("1 {word}"),
        _ if consonant_y => format!("{number} {}ies", &word[..word.len() - 1]),
        _ => format!("{number} {word}s"),
    }
}

/// For example `8.4 s` or `2 min 5 s`.
pub fn duration(time: Duration) -> String {
    let seconds = time.as_secs_f64();
    if seconds < 60.0 {
        format!("{seconds:.1} s")
    } else {
        let whole = time.as_secs();
        format!("{} min {} s", whole / 60, whole % 60)
    }
}

/// Anything above zero shows at least one cell, so it never looks empty.
fn filled_cells(fraction: f64, width: usize) -> usize {
    let fraction = fraction.clamp(0.0, 1.0);
    let cells = (fraction * width as f64).round() as usize;
    cells.max(usize::from(fraction > 0.0)).min(width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bars_round_but_never_hide_a_small_share() {
        assert_eq!(filled_cells(0.0, 10), 0);
        assert_eq!(filled_cells(0.01, 10), 1);
        assert_eq!(filled_cells(0.26, 10), 3);
        assert_eq!(filled_cells(1.5, 10), 10);
        let plain = Ui {
            style: Style::default(),
            banner: false,
            live: false,
        };
        assert_eq!(plain.bar(0.5, 4, Color::Good), "━━──");
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(duration(Duration::from_millis(8_420)), "8.4 s");
        assert_eq!(duration(Duration::from_secs(125)), "2 min 5 s");
        assert_eq!(count(1, "error"), "1 error");
        assert_eq!(count(0, "error"), "0 errors");
        assert_eq!(count(2, "dependency"), "2 dependencies");
        assert_eq!(count(2, "day"), "2 days");
    }
}

//! One line that redraws itself while the search runs.

use std::io::{self, Write};
use std::time::Instant;

use super::{Color, Style, Ui};

const FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

pub struct Progress {
    style: Style,
    live: bool,
    started: Instant,
    frame: usize,
    start: (usize, usize),
    best: (usize, usize),
    drawn: bool,
}

impl Progress {
    /// Draws only in a terminal that can redraw a line. Logs stay quiet.
    pub fn new(ui: &Ui, files: usize, lines: usize) -> Self {
        Self {
            style: ui.style,
            live: ui.live,
            started: Instant::now(),
            frame: 0,
            start: (files, lines),
            best: (files, lines),
            drawn: false,
        }
    }

    /// Called after each compiler run, with the new size if it was accepted.
    pub fn update(&mut self, trials: usize, accepted: Option<(usize, usize)>) {
        if let Some(best) = accepted {
            self.best = best;
        }
        if !self.live {
            return;
        }
        self.frame = (self.frame + 1) % FRAMES.len();
        let line = self.line(trials, self.started.elapsed().as_secs());
        let _ = write!(io::stderr(), "\r\x1b[2K{line}");
        self.drawn = true;
    }
}

impl Progress {
    fn line(&self, trials: usize, seconds: u64) -> String {
        let style = self.style;
        format!(
            "{} {}   {}   {} → {} files   {} → {} lines   {}",
            style.paint(Color::Accent, FRAMES[self.frame]),
            style.paint(Color::Bold, "Searching"),
            style.paint(Color::Bold, format!("{trials} trials")),
            self.start.0,
            style.paint(Color::Good, self.best.0),
            self.start.1,
            style.paint(Color::Good, self.best.1),
            style.paint(Color::Dim, format!("{}:{:02}", seconds / 60, seconds % 60)),
        )
    }
}

impl Drop for Progress {
    fn drop(&mut self) {
        if self.drawn {
            let _ = write!(io::stderr(), "\r\x1b[2K");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_the_best_size_so_far() {
        let mut progress = Progress {
            style: Style::default(),
            live: false,
            started: Instant::now(),
            frame: 0,
            start: (13, 240),
            best: (13, 240),
            drawn: false,
        };
        progress.update(7, Some((6, 120)));
        progress.update(8, None);
        assert_eq!(
            progress.line(8, 75),
            "⠋ Searching   8 trials   13 → 6 files   240 → 120 lines   1:15"
        );
        assert!(!progress.drawn);
    }
}

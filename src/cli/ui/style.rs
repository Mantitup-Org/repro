//! Colors, and whether the terminal can show them.

use std::fmt::Display;
use std::io::IsTerminal;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Accent,
    Good,
    Bad,
    Warn,
    Dim,
    Bold,
}

impl Color {
    /// 256-color codes, which every current terminal supports.
    fn code(self) -> &'static str {
        match self {
            Self::Accent => "1;38;5;208",
            Self::Good => "38;5;79",
            Self::Bad => "1;38;5;203",
            Self::Warn => "38;5;221",
            Self::Dim => "38;5;244",
            Self::Bold => "1",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    /// The output is a terminal that reads escape codes, so lines can be redrawn.
    pub ansi: bool,
    /// Colors are wanted too. Setting `NO_COLOR` turns them off.
    pub color: bool,
}

impl Style {
    pub fn for_stderr() -> Self {
        Self::detect(std::io::stderr().is_terminal(), ansi::STDERR)
    }

    pub fn for_stdout() -> Self {
        Self::detect(std::io::stdout().is_terminal(), ansi::STDOUT)
    }

    fn detect(terminal: bool, stream: u32) -> Self {
        let dumb = std::env::var_os("TERM").is_some_and(|term| term == "dumb");
        let ansi = forced() || (terminal && !dumb && ansi::enable(stream));
        let color = ansi && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty());
        Self { ansi, color }
    }

    pub fn paint(&self, color: Color, text: impl Display) -> String {
        if self.color {
            format!("\x1b[{}m{text}\x1b[0m", color.code())
        } else {
            text.to_string()
        }
    }
}

/// `CLICOLOR_FORCE=1` asks for colors in logs and pipes, as in other tools.
pub fn forced() -> bool {
    std::env::var_os("CLICOLOR_FORCE").is_some_and(|value| !value.is_empty() && value != "0")
}

#[cfg(windows)]
mod ansi {
    use std::ffi::c_void;

    pub const STDOUT: u32 = -11i32 as u32;
    pub const STDERR: u32 = -12i32 as u32;
    const VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(stream: u32) -> *mut c_void;
        fn GetConsoleMode(console: *mut c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(console: *mut c_void, mode: u32) -> i32;
    }

    /// A Windows console reads escape codes only when asked. Other terminals,
    /// such as Git Bash, are not consoles and always read them.
    pub fn enable(stream: u32) -> bool {
        // SAFETY: the handle comes from the system and `mode` outlives the calls.
        unsafe {
            let console = GetStdHandle(stream);
            let mut mode = 0;
            if GetConsoleMode(console, &mut mode) == 0 {
                return true;
            }
            mode & VIRTUAL_TERMINAL_PROCESSING != 0
                || SetConsoleMode(console, mode | VIRTUAL_TERMINAL_PROCESSING) != 0
        }
    }
}

#[cfg(not(windows))]
mod ansi {
    pub const STDOUT: u32 = 1;
    pub const STDERR: u32 = 2;

    pub fn enable(_: u32) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paints_only_when_colors_are_wanted() {
        let color = Style {
            ansi: true,
            color: true,
        };
        assert_eq!(color.paint(Color::Bold, "x"), "\x1b[1mx\x1b[0m");
        assert_eq!(Style::default().paint(Color::Bold, "x"), "x");
    }
}

//! Print without stopping when nobody reads the output.
//!
//! `println!` and `eprintln!` panic if the terminal or pipe has closed, for
//! example after `| head -1`. A run is still worth finishing then, because
//! its result is written to disk.

/// Like `println!`, for results on standard output.
#[macro_export]
macro_rules! say {
    ($($arg:tt)*) => {{
        use ::std::io::Write as _;
        let _ = ::std::writeln!(::std::io::stdout(), $($arg)*);
    }};
}

/// Like `eprintln!`, for progress and errors on standard error.
#[macro_export]
macro_rules! note {
    ($($arg:tt)*) => {{
        use ::std::io::Write as _;
        let _ = ::std::writeln!(::std::io::stderr(), $($arg)*);
    }};
}

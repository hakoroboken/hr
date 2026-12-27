use std::io::IsTerminal;

/// Wraps `text` in an ANSI color only when stderr is a terminal.
pub fn paint(code: &str, text: &str) -> String {
    if std::io::stderr().is_terminal() {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text.to_string()
    }
}

#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => { println!("[HR][INFO] {}", format!($($arg)*)) };
}

#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => {
        eprintln!("[HR][WARN] {}", $crate::log::paint("33", &format!($($arg)*)))
    };
}

#[macro_export]
macro_rules! log_err {
    ($($arg:tt)*) => {
        eprintln!("[HR][ERROR] {}", $crate::log::paint("31", &format!($($arg)*)))
    };
}

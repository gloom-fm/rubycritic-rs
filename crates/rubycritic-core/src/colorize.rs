//! `Colorize`: ANSI colours, whether or not stdout is a terminal.

/// `colorize(text, color_code)`.
pub fn colorize(text: &str, color_code: u8) -> String {
    format!("\x1b[{color_code}m{text}\x1b[0m")
}

pub fn red(text: &str) -> String {
    colorize(text, 31)
}

pub fn green(text: &str) -> String {
    colorize(text, 32)
}

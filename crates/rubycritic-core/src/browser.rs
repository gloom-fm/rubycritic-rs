//! `Browser`: opens the HTML report.
//!
//! Ruby uses Launchy. The binary runs the first command in `BROWSER` (a
//! `:`-separated list; `%s` is replaced by the report's location, or the
//! location is appended), or else `xdg-open` (`open` on macOS), without
//! waiting for it.

use std::process::{Command, Stdio};

/// `Browser.new(report_path).open`.
pub fn open(report_path: &str) {
    let mut command = browser_command(report_path);
    let result = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Err(error) = result {
        println!("Attempted to open {report_path} and failed because {error}");
    }
}

fn browser_command(report_path: &str) -> Command {
    let configured = std::env::var("BROWSER").ok().and_then(|browsers| {
        browsers
            .split(':')
            .map(str::trim)
            .find(|browser| !browser.is_empty())
            .map(str::to_string)
    });
    match configured {
        Some(browser) => {
            let mut words = browser
                .split_whitespace()
                .map(|word| word.replace("%s", report_path))
                .collect::<Vec<_>>();
            if !browser.contains("%s") {
                words.push(report_path.to_string());
            }
            let mut command = Command::new(&words[0]);
            command.args(&words[1..]);
            command
        }
        None => {
            let mut command = Command::new(if cfg!(target_os = "macos") {
                "open"
            } else {
                "xdg-open"
            });
            command.arg(report_path);
            command
        }
    }
}

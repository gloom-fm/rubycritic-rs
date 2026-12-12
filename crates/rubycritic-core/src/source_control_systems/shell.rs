//! Ruby's backticks: the command runs through `/bin/sh -c`, its stdout is
//! captured and its stderr goes to the terminal.

use std::process::{Command, Stdio};

use crate::error::{Error, Result};

/// The captured stdout (lossily decoded) and whether the command succeeded
/// (`$CHILD_STATUS.success?`).
pub struct Output {
    pub stdout: String,
    pub success: bool,
}

/// `` `command` ``.
pub fn backticks(command: &str) -> Result<Output> {
    let output = Command::new("/bin/sh")
        .arg("-c")
        .arg(command)
        .stdin(Stdio::inherit())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| Error::io(&error, "rb_f_backquote", command))?;
    Ok(Output {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        success: output.status.success(),
    })
}

/// `TTY::Which.which(name)`: the first executable file named `name` in
/// `PATH`.
pub fn which(name: &str) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).find_map(|directory| {
        let candidate = directory.join(name);
        let metadata = std::fs::metadata(&candidate).ok()?;
        (metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
            .then(|| candidate.to_string_lossy().into_owned())
    })
}

/// Ruby's `String#shellescape`.
pub fn shellescape(text: &str) -> String {
    if text.is_empty() {
        return "''".to_string();
    }
    let mut escaped = String::new();
    for c in text.chars() {
        match c {
            '\n' => escaped.push_str("'\n'"),
            c if c.is_ascii_alphanumeric() || "_-.,:+/@".contains(c) || !c.is_ascii() => {
                escaped.push(c)
            }
            c => {
                escaped.push('\\');
                escaped.push(c);
            }
        }
    }
    escaped
}

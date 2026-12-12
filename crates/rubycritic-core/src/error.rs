//! How a run ends early, as the Ruby code ends it.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// `OptionParser::InvalidOption`, which `Cli::Application#execute`
    /// rescues: it prints `Error: #{message}` to stderr and returns 1.
    InvalidOption(String),
    /// `Kernel#abort(message)`: the message goes to stderr and the exit
    /// status is 1.
    Abort(String),
    /// Any other exception. Nothing rescues it, so Ruby prints it with its
    /// backtrace and exits with status 1.
    Exception { class: String, message: String },
}

impl Error {
    pub fn exception(class: &str, message: impl Into<String>) -> Self {
        Error::Exception {
            class: class.to_string(),
            message: message.into(),
        }
    }

    /// `Errno::*` from an I/O error, with Ruby's `"#{strerror} @ #{function} - #{path}"`.
    pub fn io(error: &std::io::Error, function: &str, path: &str) -> Self {
        let class = match error.kind() {
            std::io::ErrorKind::NotFound => "Errno::ENOENT",
            std::io::ErrorKind::PermissionDenied => "Errno::EACCES",
            std::io::ErrorKind::AlreadyExists => "Errno::EEXIST",
            _ => "SystemCallError",
        };
        let strerror = flay_core::read_error_message(error, path);
        let message = match strerror.split_once(" @ ") {
            Some((strerror, _)) => format!("{strerror} @ {function} - {path}"),
            None => strerror,
        };
        Error::exception(class, message)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidOption(message) | Error::Abort(message) => write!(formatter, "{message}"),
            Error::Exception { class, message } => write!(formatter, "{message} ({class})"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

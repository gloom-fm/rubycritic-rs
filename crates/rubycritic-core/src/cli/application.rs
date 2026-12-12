//! `Cli::Application`: runs RubyCritic and gives the exit status.

use std::io::Write;
use std::path::Path;

use super::{file, options};
use crate::commands;
use crate::configuration::Configuration;
use crate::error::{Error, Result};

/// `STATUS_ERROR`.
pub const STATUS_ERROR: i32 = 1;

/// `Application.new(argv).execute`, with what Ruby does when an exception
/// ends the run. `posixly_correct` is whether `POSIXLY_CORRECT` is set.
pub fn execute(argv: Vec<String>, posixly_correct: bool) -> i32 {
    let status = match run(argv, posixly_correct) {
        Ok(status) => status,
        Err(error) => {
            std::io::stdout().flush().ok();
            report_error(&error);
            STATUS_ERROR
        }
    };
    std::io::stdout().flush().ok();
    status
}

fn run(argv: Vec<String>, posixly_correct: bool) -> Result<i32> {
    let parsed_options = options::parse(argv, posixly_correct, Path::new(file::FILENAME))?;
    let current_directory =
        std::env::current_dir().map_err(|error| Error::io(&error, "getcwd", "."))?;
    let mut configuration = Configuration::set(&parsed_options, &current_directory)?;
    let reporter = commands::execute(&parsed_options, &mut configuration)?;
    // `print(reporter.status_message)`: `puts nil` prints an empty line.
    println!("{}", reporter.status_message.as_deref().unwrap_or_default());
    Ok(reporter.status)
}

/// `rescue OptionParser::InvalidOption`, `abort`, and Ruby's report of an
/// uncaught exception (without the backtrace).
fn report_error(error: &Error) {
    match error {
        Error::InvalidOption(message) => eprintln!("Error: {message}"),
        Error::Abort(message) => eprintln!("{message}"),
        Error::Exception { class, message } => {
            let (first_line, rest) = message.split_once('\n').unwrap_or((message, ""));
            eprintln!("rubycritic: {first_line} ({class})");
            if !rest.is_empty() {
                eprintln!("{rest}");
            }
        }
    }
}

//! `CommandFactory` and `Command`.

pub mod build_number_file;
pub mod compare;
pub mod default;
pub mod status_reporter;

use crate::cli::options::Options;
use crate::configuration::{Configuration, Mode};
use crate::error::Result;
use status_reporter::StatusReporter;

/// `CommandFactory.create(options).execute`: the command for `Config.mode`,
/// with the status reporter it returns.
pub fn execute(options: &Options, configuration: &mut Configuration) -> Result<StatusReporter> {
    let mut status_reporter = StatusReporter::new(options.minimum_score.clone());
    match configuration.mode {
        // `Command::Version`.
        Mode::Version => println!("RubyCritic {}", crate::VERSION),
        // `Command::Help`: `puts options[:help_text]`.
        Mode::Help => print!("{}", options.help_text),
        Mode::Default => {
            let mut command = default::Default::new(configuration)?;
            command.execute(configuration, &mut status_reporter)?;
        }
        Mode::CompareBranches | Mode::Ci => {
            let mut command = compare::Compare::new(configuration)?;
            command.execute(configuration, &mut status_reporter)?;
        }
    }
    Ok(status_reporter)
}

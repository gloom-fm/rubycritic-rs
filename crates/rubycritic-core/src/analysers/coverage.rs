//! `Analyser::Coverage`: each file's line coverage from SimpleCov's
//! `.resultset.json`.

use std::io::Write;

use reek_core::yaml::Value;

use super::simple_cov::SimpleCovResult;
use super::{end_progress, print_progress};
use crate::configuration::Configuration;
use crate::core::AnalysedModulesCollection;
use crate::error::{Error, Result};
use crate::source_control_systems::git::current_directory;

pub struct Coverage {
    /// `results.first`.
    result: Option<SimpleCovResult>,
}

impl Coverage {
    /// `Coverage.new`: reads the resultset from `Config.coverage_path`, or
    /// `coverage` in the current directory.
    pub fn new(configuration: &Configuration) -> Result<Self> {
        let coverage_dir = match &configuration.coverage_path {
            Value::Nil | Value::Bool(false) => None,
            Value::Str(path) => Some(path.as_str()),
            other => {
                return Err(Error::exception(
                    "TypeError",
                    format!(
                        "no implicit conversion of {} into String",
                        other.class_name()
                    ),
                ))
            }
        };
        let loaded = SimpleCovResult::load(&current_directory()?, coverage_dir)?;
        let mut stdout = std::io::stdout().lock();
        for line in &loaded.stdout {
            // `puts`: a newline unless the line ends with one.
            stdout.write_all(line).ok();
            if !line.ends_with(b"\n") {
                stdout.write_all(b"\n").ok();
            }
        }
        Ok(Coverage {
            result: loaded.result,
        })
    }

    pub fn run(&self, analysed_modules: &mut AnalysedModulesCollection) -> Result<()> {
        for analysed_module in analysed_modules.iter_mut() {
            analysed_module.coverage = self.find_coverage_percentage(analysed_module.path())?;
            print_progress();
        }
        end_progress();
        Ok(())
    }

    /// The source file's `covered_percent`, or 0.
    fn find_coverage_percentage(&self, path: &str) -> Result<f64> {
        match &self.result {
            None => Ok(0.0),
            Some(result) => Ok(result.covered_percent(path)?.unwrap_or(0.0)),
        }
    }
}

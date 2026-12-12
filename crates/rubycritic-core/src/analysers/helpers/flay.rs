//! `RubyCritic::Flay`: Flay over the given paths, without the files listed
//! in `.flayignore`.

use std::path::Path;

use flay_core::process::ProcessFilesOptions;
use flay_core::{Flay, ProcessOptions, DEFAULT_MASS};

use crate::configuration::Configuration;
use crate::error::{Error, Result};
use crate::path_expander;
use crate::smell_settings::{FlaySettings, SmellSettings};

/// The options RubyCritic gives Flay: the duplication threshold and
/// fuzziness `.rubycritic.yml` sets (`Flay: Mass` and `Flay: Fuzzy`), or
/// Flay's defaults.
pub fn flay_options(smell_settings: &SmellSettings) -> ProcessOptions {
    let FlaySettings { mass, fuzzy } = smell_settings.engines().flay();
    ProcessOptions {
        mass_threshold: mass.unwrap_or(DEFAULT_MASS),
        fuzzy,
    }
}

/// `Flay::DEFAULT_IGNORE`.
pub const DEFAULT_IGNORE: &str = ".flayignore";

/// `Flay.new(paths)`: processed and analysed. Flay's warnings go to stderr.
pub fn new(paths: &[String], configuration: &Configuration) -> Result<Flay> {
    let files = path_expander::filter_files(paths.to_vec(), Path::new(DEFAULT_IGNORE))
        .map_err(|error| Error::io(&error, "rb_sysopen", DEFAULT_IGNORE))?;
    let mut flay = Flay::new();
    let options = ProcessFilesOptions {
        process: flay_options(&configuration.smell_settings),
        erb_plugin_loaded: false,
        filters: &[],
        verbose: false,
        ruby_version: &configuration.ruby_version,
    };
    let report = flay
        .process(&files, &options)
        .map_err(|error| Error::exception("ThreadError", error.to_string()))?;
    for warning in &report.warnings {
        eprintln!("{warning}");
    }
    if let Some(exception) = report.exception {
        return Err(Error::exception(exception.class, exception.message));
    }
    flay.analyze(false);
    Ok(flay)
}

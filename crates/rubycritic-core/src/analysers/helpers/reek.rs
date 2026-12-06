//! `RubyCritic::Reek`: Reek's examiner for one file, with the configuration
//! Reek finds from the current directory.

use reek_core::config::AppConfiguration;
use reek_core::detectors::SmellWarning;
use reek_core::examiner::{examine, examine_file, ExamineError, ExaminerError};
use reek_core::source::SourceError;

use crate::error::{Error, Result};
use crate::ruby_file::{expand_path, glob};

/// `Reek.configuration`, with the excluded paths `Dir[]` expands when the
/// configuration loads.
pub struct ReekConfiguration {
    configuration: AppConfiguration,
    excluded_paths: Vec<String>,
}

impl ReekConfiguration {
    /// `Reek.configuration`: loads `.reek.yml`.
    pub fn load() -> Result<Self> {
        let app_configuration = AppConfiguration::from_default_path()
            .map_err(|error| Error::exception(error.class, error.message))?;
        let excluded_paths = app_configuration.exclude_paths().iter().flat_map(|path| glob(path)).collect();
        Ok(ReekConfiguration { configuration: app_configuration, excluded_paths })
    }

    /// `path_excluded?(path)`: the expanded path is one of the expanded
    /// excluded paths.
    pub fn path_excluded(&self, path: &str) -> bool {
        let expanded = expand_path(path);
        self.excluded_paths.iter().any(|excluded| expand_path(excluded) == expanded)
    }

    /// `Reek.new(pathname).smells`. Reek's errors are not rescued.
    pub fn smells(&self, path: &str) -> Result<Vec<SmellWarning>> {
        examine_file(path, &self.configuration, &[]).map_err(|error| Error::exception(&error.class, error.message))
    }

    /// `smells(path)` on source in memory, without reading the file.
    /// Returns `None` when the source does not parse; Reek's other errors
    /// are not rescued.
    pub fn smells_in_source(&self, path: &str, source: &[u8]) -> Result<Option<Vec<SmellWarning>>> {
        let directive = self
            .configuration
            .directive_for(path)
            .map_err(|error| Error::exception(error.class, error.message))?;
        match examine(source, path, &directive, &[]) {
            Ok(smells) => Ok(Some(smells)),
            Err(ExamineError::Source(SourceError::Syntax(_))) => Ok(None),
            Err(error) => {
                let error = ExaminerError::from_examine(error, path);
                Err(Error::exception(&error.class, error.message))
            }
        }
    }
}

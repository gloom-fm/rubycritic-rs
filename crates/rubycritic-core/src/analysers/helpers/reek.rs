//! `RubyCritic::Reek`: Reek's examiner for one file, with the configuration
//! Reek finds from the current directory and the options `.rubycritic.yml`
//! sets (see `smell_settings`).

use reek_core::config::AppConfiguration;
use reek_core::detectors::SmellWarning;
use reek_core::examiner::{examine, Directive, ExamineError, ExaminerError};
use reek_core::source::SourceError;

use crate::error::{Error, Result};
use crate::ruby_file::{expand_path, glob};
use crate::smell_settings::SmellSettings;

/// `Reek.configuration`, with the excluded paths `Dir[]` expands when the
/// configuration loads, and the `Reek/<Detector>` options of
/// `.rubycritic.yml` as a second configuration whose directives win over
/// the file's per option.
pub struct ReekConfiguration {
    configuration: AppConfiguration,
    /// `.rubycritic.yml`'s `Reek/<Detector>` options, `None` when it sets
    /// none.
    settings: Option<AppConfiguration>,
    excluded_paths: Vec<String>,
}

impl ReekConfiguration {
    /// `Reek.configuration`: loads `.reek.yml`, and turns the
    /// `Reek/<Detector>` options of `.rubycritic.yml` into another
    /// configuration.
    pub fn load(smell_settings: &SmellSettings) -> Result<Self> {
        let configuration = AppConfiguration::from_default_path()
            .map_err(|error| Error::exception(error.class, error.message))?;
        let settings = match smell_settings.engines().reek_detectors() {
            Some(detectors) => {
                let mut values = indexmap::IndexMap::new();
                values.insert("detectors".to_string(), detectors);
                Some(
                    AppConfiguration::from_file_values(reek_core::yaml::Value::Hash(values))
                        .map_err(|error| Error::exception(error.class, error.message))?,
                )
            }
            None => None,
        };
        let excluded_paths = configuration.exclude_paths().iter().flat_map(|path| glob(path)).collect();
        Ok(ReekConfiguration { configuration, settings, excluded_paths })
    }

    /// `path_excluded?(path)`: the expanded path is one of the expanded
    /// excluded paths.
    pub fn path_excluded(&self, path: &str) -> bool {
        let expanded = expand_path(path);
        self.excluded_paths.iter().any(|excluded| expand_path(excluded) == expanded)
    }

    /// The detector options for `path`: `.reek.yml`'s, with the
    /// `Reek/<Detector>` options of `.rubycritic.yml` merged into
    /// each detector's options.
    fn directive(&self, path: &str) -> Result<Directive> {
        let mut directive = self
            .configuration
            .directive_for(path)
            .map_err(|error| Error::exception(error.class, error.message))?;
        if let Some(settings) = &self.settings {
            let settings_directive = settings
                .directive_for(path)
                .map_err(|error| Error::exception(error.class, error.message))?;
            for (name, options) in settings_directive {
                let detector_options = directive.entry(name).or_default();
                for (key, value) in options {
                    detector_options.insert(key, value);
                }
            }
        }
        Ok(directive)
    }

    /// `Reek.new(pathname).smells`. Reek's errors are not rescued.
    pub fn smells(&self, path: &str) -> Result<Vec<SmellWarning>> {
        let directive = self.directive(path)?;
        let source = std::fs::read(path).map_err(|error| {
            let error = ExaminerError::from_examine(ExamineError::Source(SourceError::Incomprehensible(error.to_string())), path);
            Error::exception(error.class.as_str(), error.message)
        })?;
        examine(&source, path, &directive, &[]).map_err(|error| {
            let error = ExaminerError::from_examine(error, path);
            Error::exception(error.class.as_str(), error.message)
        })
    }

    /// `smells(path)` on source in memory, without reading the file.
    /// Returns `None` when the source does not parse; Reek's other errors
    /// are not rescued.
    pub fn smells_in_source(&self, path: &str, source: &[u8]) -> Result<Option<Vec<SmellWarning>>> {
        let directive = self.directive(path)?;
        match examine(source, path, &directive, &[]) {
            Ok(smells) => Ok(Some(smells)),
            Err(ExamineError::Source(SourceError::Syntax(_))) => Ok(None),
            Err(error) => {
                let error = ExaminerError::from_examine(error, path);
                Err(Error::exception(error.class.as_str(), error.message))
            }
        }
    }
}

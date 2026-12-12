//! `Analyser::ReekSmells`: Reek's smells.

use reek_core::detectors::SmellWarning;

use super::helpers::reek::ReekConfiguration;
use super::{end_progress, print_progress};
use crate::configuration::Configuration;
use crate::core::{AnalysedModulesCollection, Analyser, Location, Smell, SmellStatus};
use crate::error::Result;

pub struct ReekSmells {
    /// `Reek.configuration`, which is loaded (and the engine checked) only
    /// when there is a module to check against its excluded paths.
    configuration: Option<ReekConfiguration>,
    /// The modules Reek's configuration does not exclude.
    module_indexes: Vec<usize>,
}

impl ReekSmells {
    pub fn new(
        analysed_modules: &AnalysedModulesCollection,
        configuration: &Configuration,
    ) -> Result<Self> {
        if analysed_modules.modules.is_empty() {
            return Ok(ReekSmells {
                configuration: None,
                module_indexes: Vec::new(),
            });
        }
        let reek_configuration = ReekConfiguration::load(&configuration.smell_settings)?;
        let module_indexes = analysed_modules
            .iter()
            .enumerate()
            .filter(|(_, analysed_module)| {
                !reek_configuration.path_excluded(&analysed_module.pathname)
            })
            .map(|(index, _)| index)
            .collect();
        Ok(ReekSmells {
            configuration: Some(reek_configuration),
            module_indexes,
        })
    }

    pub fn run(&self, analysed_modules: &mut AnalysedModulesCollection) -> Result<()> {
        for &index in &self.module_indexes {
            let configuration = self
                .configuration
                .as_ref()
                .expect("loaded when there are modules");
            let analysed_module = &mut analysed_modules.modules[index];
            for smell in configuration.smells(&analysed_module.pathname)? {
                analysed_module.smells.push(create_smell(&smell));
            }
            print_progress();
        }
        end_progress();
        Ok(())
    }
}

pub(crate) fn create_smell(smell: &SmellWarning) -> Smell {
    Smell {
        context: smell.context.clone(),
        cost: 0,
        locations: smell_locations(&smell.source, &smell.lines),
        message: smell.message.clone(),
        score: None,
        status: SmellStatus::New,
        smell_type: smell.smell_type.to_string(),
        analyser: Analyser::Reek,
    }
}

/// A location for each distinct line, sorted.
fn smell_locations(file_path: &str, file_lines: &[usize]) -> Vec<Location> {
    let mut lines: Vec<usize> = Vec::new();
    for line in file_lines {
        if !lines.contains(line) {
            lines.push(*line);
        }
    }
    let mut locations: Vec<Location> = lines
        .into_iter()
        .map(|line| Location::new(file_path, line as i64))
        .collect();
    locations.sort();
    locations
}

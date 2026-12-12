//! `Command::Default`: analyse the paths and report.

use super::status_reporter::StatusReporter;
use crate::analysers;
use crate::configuration::Configuration;
use crate::core::AnalysedModulesCollection;
use crate::error::Result;
use crate::source_control_systems::SourceControlSystem;
use crate::{reporter, revision_comparator};

pub struct Default {
    paths: Vec<String>,
}

impl Default {
    /// `Default.new(options)`: sets `Config.source_control_system`.
    pub fn new(configuration: &mut Configuration) -> Result<Self> {
        let source_control_system = SourceControlSystem::create(
            &configuration.paths,
            configuration.churn_after.as_deref(),
        )?;
        configuration.source_control_system = Some(source_control_system);
        Ok(Default {
            paths: configuration.paths.clone(),
        })
    }

    pub fn execute(
        &mut self,
        configuration: &mut Configuration,
        status_reporter: &mut StatusReporter,
    ) -> Result<()> {
        let analysed_modules = critique(&self.paths, configuration)?;
        report(&analysed_modules, configuration, status_reporter)
    }
}

/// `critique`: the analysed modules, with the statuses of their smells.
pub fn critique(
    paths: &[String],
    configuration: &mut Configuration,
) -> Result<AnalysedModulesCollection> {
    let mut analysed_modules = analysers::run(paths, configuration)?;
    revision_comparator::set_statuses(paths, &mut analysed_modules, configuration)?;
    Ok(analysed_modules)
}

/// `report(analysed_modules)`.
pub fn report(
    analysed_modules: &AnalysedModulesCollection,
    configuration: &Configuration,
    status_reporter: &mut StatusReporter,
) -> Result<()> {
    reporter::generate_report(analysed_modules, configuration)?;
    status_reporter.set_score(analysed_modules.score())
}

impl Default {
    pub fn paths(&self) -> &[String] {
        &self.paths
    }
}

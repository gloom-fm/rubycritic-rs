//! `Analyser::Churn`: each file's commit count and last commit date.

use super::{end_progress, print_progress};
use crate::configuration::Configuration;
use crate::core::AnalysedModulesCollection;
use crate::error::Result;

pub fn run(
    analysed_modules: &mut AnalysedModulesCollection,
    configuration: &mut Configuration,
) -> Result<()> {
    let source_control_system = configuration
        .source_control_system
        .as_mut()
        .expect("Command::Default sets the source control system");
    for analysed_module in analysed_modules.iter_mut() {
        analysed_module.churn = source_control_system.revisions_count(analysed_module.path())?;
        analysed_module.committed_at =
            source_control_system.date_of_last_commit(analysed_module.path())?;
        print_progress();
    }
    end_progress();
    Ok(())
}

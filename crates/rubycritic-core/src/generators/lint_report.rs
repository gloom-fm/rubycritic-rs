//! `Generator::LintReport` and `Generator::Text::Lint`: `lint.txt`.

use super::{sorted_modules, write_file};
use crate::configuration::Configuration;
use crate::core::{AnalysedModule, AnalysedModulesCollection};
use crate::error::Result;
use crate::ruby_file::join;

/// `Text::Lint::FILE_NAME`.
pub const FILE_NAME: &str = "lint.txt";

/// `LintReport.new(analysed_modules).generate_report`: each module's lines,
/// sorted by rating, joined with newlines.
pub fn generate_report(
    analysed_modules: &AnalysedModulesCollection,
    configuration: &Configuration,
) -> Result<()> {
    let reports: Vec<String> = sorted_modules(analysed_modules)
        .into_iter()
        .map(render)
        .collect();
    let file_directory = &configuration.root;
    write_file(
        file_directory,
        &join(file_directory, FILE_NAME),
        reports.join("\n").as_bytes(),
    )
}

/// `templates/lint.erb`: `location: smell` for each smell.
fn render(analysed_module: &AnalysedModule) -> String {
    analysed_module
        .smells
        .iter()
        .map(|smell| {
            let location = smell
                .locations
                .first()
                .map(|location| location.to_s())
                .unwrap_or_default();
            format!("{location}: {}\n", smell.to_s())
        })
        .collect()
}

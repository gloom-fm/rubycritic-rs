//! `Analyser::Attributes`: each file's method count and module name.

use super::helpers::{methods_counter, modules_locator};
use super::{end_progress, print_progress};
use crate::core::AnalysedModulesCollection;
use crate::error::Result;

/// `ruby_version` picks the parser, as `RUBY_VERSION` does in `RubyCritic::Parser`.
pub fn run(analysed_modules: &mut AnalysedModulesCollection, ruby_version: &str) -> Result<()> {
    for analysed_module in analysed_modules.iter_mut() {
        analysed_module.methods_count =
            methods_counter::count(analysed_module.path(), ruby_version)?;
        analysed_module.name = modules_locator::first_name(&analysed_module.pathname);
        print_progress();
    }
    end_progress();
    Ok(())
}

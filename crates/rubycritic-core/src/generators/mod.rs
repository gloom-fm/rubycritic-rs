//! `Generator`: the reports.

pub mod console_report;
pub mod html;
pub mod json_report;
pub mod lint_report;

use crate::ruby_sort::ruby_qsort;

use crate::core::{AnalysedModule, AnalysedModulesCollection};
use crate::error::{Error, Result};

/// `analysed_modules.sort`: by rating, then name, with Ruby's unstable
/// sort.
pub fn sorted_modules(analysed_modules: &AnalysedModulesCollection) -> Vec<&AnalysedModule> {
    let mut sorted: Vec<&AnalysedModule> = analysed_modules.iter().collect();
    ruby_qsort(&mut sorted, |a, b| a.cmp_by_rating(b));
    sorted
}

/// `FileUtils.mkdir_p(directory)` then `File.write(path, contents)`.
pub(crate) fn write_file(directory: &str, path: &str, contents: &[u8]) -> Result<()> {
    std::fs::create_dir_all(directory)
        .map_err(|error| Error::io(&error, "rb_dir_s_mkdir", directory))?;
    std::fs::write(path, contents).map_err(|error| Error::io(&error, "rb_sysopen", path))
}

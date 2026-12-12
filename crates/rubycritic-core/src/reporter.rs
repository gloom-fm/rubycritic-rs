//! `Reporter`: each report format, then each custom formatter.

use crate::configuration::{Configuration, Format};
use crate::core::AnalysedModulesCollection;
use crate::error::{Error, Result};
use crate::generators::{console_report, html, json_report, lint_report};

/// `Reporter.generate_report(analysed_modules)`: each distinct format (a
/// missing format reports as HTML, separately from `html`).
pub fn generate_report(
    analysed_modules: &AnalysedModulesCollection,
    configuration: &Configuration,
) -> Result<()> {
    let mut formats: Vec<Option<Format>> = Vec::new();
    for format in &configuration.formats {
        if !formats.contains(format) {
            formats.push(*format);
        }
    }
    for format in formats {
        match format {
            Some(Format::Json) => json_report::generate_report(analysed_modules, configuration)?,
            Some(Format::Console) => console_report::generate_report(analysed_modules),
            Some(Format::Lint) => lint_report::generate_report(analysed_modules, configuration)?,
            Some(Format::Html) | None => html::generate_report(analysed_modules, configuration)?,
        }
    }
    if let Some(formatter) = configuration.formatters.first() {
        return Err(match formatter {
            None => Error::exception("NoMethodError", "undefined method 'sub' for nil"),
            Some(formatter) => Error::exception(
                "NotImplementedError",
                format!("custom formatters are Ruby classes, which the rubycritic binary cannot load: {formatter}"),
            ),
        });
    }
    Ok(())
}

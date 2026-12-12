//! `Generator::JsonReport` and `Generator::Json::Simple`: `report.json`.

use super::write_file;
use crate::configuration::Configuration;
use crate::core::AnalysedModulesCollection;
use crate::error::Result;
use crate::ruby_file::join;
use crate::ruby_json::Json;
use crate::VERSION;

/// `Json::Simple::FILE_NAME`.
pub const FILE_NAME: &str = "report.json";

/// `JsonReport.new(analysed_modules).generate_report`.
pub fn generate_report(
    analysed_modules: &AnalysedModulesCollection,
    configuration: &Configuration,
) -> Result<()> {
    let file_directory = &configuration.root;
    write_file(
        file_directory,
        &join(file_directory, FILE_NAME),
        render(analysed_modules).as_bytes(),
    )
}

/// `Json::Simple#render`: `JSON.dump(data)`.
fn render(analysed_modules: &AnalysedModulesCollection) -> String {
    let version = Json::Object(vec![("version".to_string(), Json::from(VERSION))]);
    let data = Json::Object(vec![
        (
            "metadata".to_string(),
            Json::Object(vec![("rubycritic".to_string(), version)]),
        ),
        ("analysed_modules".to_string(), analysed_modules.to_json()),
        ("score".to_string(), Json::Float(analysed_modules.score())),
    ]);
    data.dump()
}

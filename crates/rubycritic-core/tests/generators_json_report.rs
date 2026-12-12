//! Ports `test/lib/rubycritic/generators/json_report_test.rb`.

mod report_support;

use report_support::{analyse, configuration, project_copy, CurrentDirectory, ENVIRONMENT};
use rubycritic_core::generators::json_report;
use rubycritic_core::ruby_file::glob;

#[test]
fn creates_a_report_file_with_json_data_inside() {
    let _lock = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let directory = project_copy("generators-json-report");
    let current_directory = CurrentDirectory::change_to(&directory);
    let mut sample_files = glob("test/samples/**/*.rb");
    let mut configuration = configuration(&["-p", "test/samples"]);
    let analysed_modules = analyse("test/samples/", &mut configuration);

    json_report::generate_report(&analysed_modules, &configuration).unwrap();

    let data: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string("test/samples/report.json").unwrap())
            .unwrap();
    let mut analysed_files: Vec<String> = data["analysed_modules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|analysed_module| analysed_module["path"].as_str().unwrap().to_string())
        .collect();
    analysed_files.sort();
    analysed_files.dedup();
    sample_files.sort();
    assert_eq!(sample_files.len(), 16);
    assert_eq!(analysed_files, sample_files);
    drop(current_directory);
    std::fs::remove_dir_all(directory).unwrap();
}

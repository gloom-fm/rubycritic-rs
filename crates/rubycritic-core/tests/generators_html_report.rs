//! Ports `test/lib/rubycritic/generators/html_report_test.rb`.

mod report_support;

use report_support::{analyse, configuration, project_copy, CurrentDirectory, ENVIRONMENT};
use rubycritic_core::configuration::Mode;
use rubycritic_core::core::AnalysedModulesCollection;
use rubycritic_core::generators::html;

#[test]
fn compares_branches_when_the_base_branch_does_not_contain_the_compared_file() {
    let _lock = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let directory = project_copy("generators-html-report");
    let current_directory = CurrentDirectory::change_to(&directory);
    let mut configuration = configuration(&["-p", "test/samples", "--no-browser"]);
    configuration.base_root_directory = Some("test/samples".to_string());
    configuration.feature_root_directory = Some("test/samples".to_string());
    configuration.compare_root_directory = Some("test/samples".to_string());
    let base_branch_locator = rubycritic_core::analysers::source_locator(
        &["test/sample/base_branch_file.rb".to_string()],
        &rubycritic_core::analysers::source_locator_options(&configuration),
    )
    .unwrap();
    configuration.base_branch_collection =
        Some(AnalysedModulesCollection::new(&base_branch_locator));
    configuration.mode = Mode::CompareBranches;
    let analysed_modules = analyse("test/samples/feature_branch_file.rb", &mut configuration);

    html::generate_report(&analysed_modules, &configuration).unwrap();

    assert!(directory.join("test/samples/overview.html").exists());
    drop(current_directory);
    std::fs::remove_dir_all(directory).unwrap();
}

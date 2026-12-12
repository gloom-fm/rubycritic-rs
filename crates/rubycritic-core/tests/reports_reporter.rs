//! Ports `test/lib/rubycritic/reporter_test.rb`.

mod report_support;

use report_support::{analyse, configuration, project_copy, CurrentDirectory, ENVIRONMENT};
use rubycritic_core::reporter;

#[test]
fn creates_multiple_reports() {
    let _lock = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let directory = project_copy("reporter");
    let current_directory = CurrentDirectory::change_to(&directory);
    let mut configuration = configuration(&[
        "-p",
        "./test/samples",
        "--no-browser",
        "-f",
        "json",
        "-f",
        "lint",
        "-f",
        "html",
    ]);
    let analysed_modules = analyse("test/samples/", &mut configuration);

    reporter::generate_report(&analysed_modules, &configuration).unwrap();

    for report in [
        "report.json",
        "lint.txt",
        "overview.html",
        "simple_cov_index.html",
    ] {
        assert!(
            directory.join("test/samples").join(report).exists(),
            "{report} is missing"
        );
    }
    drop(current_directory);
    std::fs::remove_dir_all(directory).unwrap();
}

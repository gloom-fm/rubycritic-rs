//! Ports `test/lib/rubycritic/generators/lint_report_test.rb`.

mod report_support;

use report_support::{analyse, configuration, project_copy, CurrentDirectory, ENVIRONMENT};
use rubycritic_core::generators::lint_report;
use rubycritic_core::ruby_file::glob;

#[test]
fn the_report_file_has_a_line_for_each_file_with_smells() {
    let _lock = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let directory = project_copy("generators-lint-report");
    let current_directory = CurrentDirectory::change_to(&directory);
    let mut sample_files: Vec<String> = glob("test/samples/**/*.rb")
        .into_iter()
        .filter(|file| std::fs::metadata(file).unwrap().len() > 0 && !file.contains("excluded"))
        .collect();
    let mut configuration = configuration(&["-p", "test/samples"]);
    let analysed_modules = analyse("test/samples/", &mut configuration);

    lint_report::generate_report(&analysed_modules, &configuration).unwrap();

    let report = std::fs::read_to_string("test/samples/lint.txt").unwrap();
    let mut analysed_files: Vec<String> = Vec::new();
    for line in report
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        let file = line.split(':').next().unwrap().to_string();
        if !analysed_files.contains(&file) {
            analysed_files.push(file);
        }
    }
    analysed_files.sort();
    sample_files.sort();
    assert_eq!(sample_files.len(), 10);
    assert_eq!(analysed_files, sample_files);
    drop(current_directory);
    std::fs::remove_dir_all(directory).unwrap();
}

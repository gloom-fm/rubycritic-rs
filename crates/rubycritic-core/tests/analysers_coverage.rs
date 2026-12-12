//! `test/lib/rubycritic/analysers/coverage_test.rb`. Instead of FakeFS,
//! `tests/coverage/.resultset.json` (SimpleCov 0.21 and later), with the
//! project directory in its paths, is written to a temporary coverage
//! directory. The tests run from the project directory, `SimpleCov.root`.

mod analysers_common;

use analysers_common::{
    configuration, lock_process_state, project_path, TempDir, WorkingDirectory,
};
use reek_core::yaml::Value;
use rubycritic_core::analysers::coverage::Coverage;
use rubycritic_core::core::{AnalysedModule, AnalysedModulesCollection};
use rubycritic_core::reek_core;

/// `Coverage.new([analysed_module]).run` for the module at `path`.
fn coverage_of(name: &str, path: &str) -> f64 {
    let _lock = lock_process_state();
    let coverage_directory = TempDir::new(name);
    let sample = std::fs::read_to_string(
        project_path().join("crates/rubycritic-core/tests/coverage/.resultset.json"),
    )
    .unwrap();
    let resultset = sample.replace("[REPLACE_ME]", project_path().to_str().unwrap());
    std::fs::write(coverage_directory.path.join(".resultset.json"), resultset).unwrap();
    let _working_directory = WorkingDirectory::change_to(&project_path());

    let mut configuration = configuration();
    configuration.coverage_path = Value::Str(coverage_directory.path.to_str().unwrap().to_string());
    let mut analysed_modules = AnalysedModulesCollection {
        modules: vec![AnalysedModule::new(path)],
    };
    Coverage::new(&configuration)
        .unwrap()
        .run(&mut analysed_modules)
        .unwrap();
    analysed_modules.modules[0].coverage
}

#[test]
fn calculates_the_coverage_of_a_file_with_no_test_coverage_as_0() {
    assert_eq!(coverage_of("coverage-none", "some_file.rb"), 0.0);
}

#[test]
fn calculates_the_coverage_of_a_file_with_some_test_coverage() {
    assert_eq!(
        coverage_of(
            "coverage-some",
            "crates/rubycritic-core/tests/coverage/double.rb"
        ),
        75.0
    );
}

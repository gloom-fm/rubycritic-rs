//! `test/lib/rubycritic/analysers/smells/flog_test.rb`.

mod analysers_common;

use analysers_common::{configuration, lock_process_state, project_path, WorkingDirectory};
use rubycritic_core::analysers::flog_smells::FlogSmells;
use rubycritic_core::core::{AnalysedModule, AnalysedModulesCollection, Smell};

/// The smells of `test/samples/flog/smelly.rb`, analysed from the project
/// directory as the Ruby test is.
fn smells_of_a_complex_file() -> Vec<Smell> {
    let _lock = lock_process_state();
    let _working_directory = WorkingDirectory::change_to(&project_path());
    let mut analysed_modules = AnalysedModulesCollection {
        modules: vec![AnalysedModule::new("test/samples/flog/smelly.rb")],
    };
    FlogSmells::new(&configuration())
        .unwrap()
        .run(&mut analysed_modules)
        .unwrap();
    analysed_modules.modules.remove(0).smells
}

#[test]
fn detects_the_smells_of_a_complex_file() {
    assert_eq!(smells_of_a_complex_file().len(), 1);
}

#[test]
fn creates_smells_with_messages() {
    assert_eq!(
        smells_of_a_complex_file()[0].message,
        "has a flog score of 27"
    );
}

#[test]
fn creates_smells_with_scores() {
    assert_eq!(smells_of_a_complex_file()[0].score, Some(27));
}

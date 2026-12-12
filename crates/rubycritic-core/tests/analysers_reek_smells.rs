//! `test/lib/rubycritic/analysers/smells/reek_test.rb`. The tests run from
//! the project directory, whose `.reek.yml` excludes
//! `test/samples/reek/excluded.rb`.

mod analysers_common;

use analysers_common::{configuration, lock_process_state, project_path, WorkingDirectory};
use rubycritic_core::analysers::reek_smells::ReekSmells;
use rubycritic_core::core::{AnalysedModule, AnalysedModulesCollection};

/// `ReekSmells.new([smelly, excluded]).run`.
fn analyse_smelly_and_excluded_files() -> AnalysedModulesCollection {
    let _lock = lock_process_state();
    let _working_directory = WorkingDirectory::change_to(&project_path());
    let mut analysed_modules = AnalysedModulesCollection {
        modules: vec![
            AnalysedModule::new("test/samples/reek/smelly.rb"),
            AnalysedModule::new("test/samples/reek/excluded.rb"),
        ],
    };
    ReekSmells::new(&analysed_modules, &configuration())
        .unwrap()
        .run(&mut analysed_modules)
        .unwrap();
    analysed_modules
}

#[test]
fn detects_the_smells_of_a_smelly_file() {
    assert_eq!(
        analyse_smelly_and_excluded_files().modules[0].smells.len(),
        2
    );
}

#[test]
fn respects_the_reek_configuration() {
    let analysed_modules = analyse_smelly_and_excluded_files();

    assert!(!analysed_modules.modules[0]
        .smells
        .iter()
        .any(|smell| smell.message == "has the parameter name 'a'"));
}

#[test]
fn ignores_excluded_files() {
    assert!(analyse_smelly_and_excluded_files().modules[1]
        .smells
        .is_empty());
}

#[test]
fn creates_smells_with_messages() {
    let analysed_modules = analyse_smelly_and_excluded_files();
    let smells = &analysed_modules.modules[0].smells;

    assert_eq!(
        smells.first().unwrap().message,
        "has boolean parameter 'reek'"
    );
    assert_eq!(smells.last().unwrap().message, "has no descriptive comment");
}

//! `test/lib/rubycritic/analysers/smells/flay_test.rb`. Each test runs in a
//! temporary directory holding copies of `test/samples/flay`, so that a
//! `.flayignore` there does not reach the checkout.

mod analysers_common;

use analysers_common::{
    configuration, lock_process_state, project_path, TempDir, WorkingDirectory,
};
use rubycritic_core::analysers::flay_smells::FlaySmells;
use rubycritic_core::core::{AnalysedModule, AnalysedModulesCollection};

const SAMPLES: [&str; 2] = [
    "test/samples/flay/smelly.rb",
    "test/samples/flay/smelly2.rb",
];

/// `FlaySmells.new(analysed_modules).run` over the two samples, with
/// `.flayignore` in the working directory when `flayignore` is true.
fn analyse_flay_samples(name: &str, flayignore: bool) -> AnalysedModulesCollection {
    let _lock = lock_process_state();
    let directory = TempDir::new(name);
    std::fs::create_dir_all(directory.path.join("test/samples/flay")).unwrap();
    for sample in SAMPLES {
        std::fs::copy(project_path().join(sample), directory.path.join(sample)).unwrap();
    }
    if flayignore {
        std::fs::copy(
            project_path().join("test/samples/flay/.flayignore"),
            directory.path.join(".flayignore"),
        )
        .unwrap();
    }
    let _working_directory = WorkingDirectory::change_to(&directory.path);

    let mut analysed_modules = AnalysedModulesCollection {
        modules: SAMPLES.map(AnalysedModule::new).to_vec(),
    };
    FlaySmells::new(&analysed_modules, &configuration())
        .unwrap()
        .run(&mut analysed_modules);
    analysed_modules
}

#[test]
fn detects_the_smells_of_duplicate_code() {
    let analysed_modules = analyse_flay_samples("flay-smells", false);

    assert!(!analysed_modules.modules[0].smells.is_empty());
}

#[test]
fn creates_smells_with_messages() {
    let analysed_modules = analyse_flay_samples("flay-messages", false);

    assert_eq!(
        analysed_modules.modules[0].smells[0].message,
        "found in 3 nodes"
    );
}

#[test]
fn creates_smells_with_scores() {
    let analysed_modules = analyse_flay_samples("flay-scores", false);

    assert_eq!(analysed_modules.modules[0].smells[0].score, Some(54));
}

#[test]
fn creates_smells_with_more_than_one_location() {
    let analysed_modules = analyse_flay_samples("flay-locations", false);
    let smell = &analysed_modules.modules[0].smells[0];

    assert!(smell.multiple_locations());
}

#[test]
fn calculates_the_mass_of_duplicate_code() {
    let analysed_modules = analyse_flay_samples("flay-mass", false);

    assert_eq!(analysed_modules.modules[0].duplication, 18);
}

#[test]
fn does_not_detect_smells_for_files_in_flayignore() {
    let analysed_modules = analyse_flay_samples("flay-ignored", true);

    assert!(analysed_modules.modules[0].smells.is_empty());
}

#[test]
fn still_detects_smells_for_files_not_in_flayignore() {
    let analysed_modules = analyse_flay_samples("flay-not-ignored", true);

    assert!(!analysed_modules.modules[1].smells.is_empty());
}

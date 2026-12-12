//! `BufferAnalyser`, run from the project directory, whose `.reek.yml`
//! excludes `test/samples/reek/excluded.rb`.

mod analysers_common;

use analysers_common::{configuration, lock_process_state, project_path, WorkingDirectory};
use rubycritic_core::analysers::complexity::Complexity;
use rubycritic_core::analysers::flog_smells::FlogSmells;
use rubycritic_core::analysers::reek_smells::ReekSmells;
use rubycritic_core::buffer_analysis::BufferAnalyser;
use rubycritic_core::core::{
    AnalysedModule, AnalysedModulesCollection, Analyser, Location, Smell, SmellStatus,
};
use rubycritic_core::ruby_json::Json;
use rubycritic_core::workspace_flay::FlayResult;

/// `analyse(path, source, flay_result)` from the project directory.
fn analyse(path: &str, source: &[u8], flay_result: FlayResult) -> Option<AnalysedModule> {
    let _lock = lock_process_state();
    let _working_directory = WorkingDirectory::change_to(&project_path());
    BufferAnalyser::new(&configuration())
        .unwrap()
        .analyse(path, source, flay_result)
        .unwrap()
}

/// The file run through `FlogSmells`, `ReekSmells` and `Complexity` in the
/// order `analysers::run` runs them.
fn analyse_with_the_analysers(path: &str) -> AnalysedModule {
    let _lock = lock_process_state();
    let _working_directory = WorkingDirectory::change_to(&project_path());
    let configuration = configuration();
    let mut analysed_modules = AnalysedModulesCollection {
        modules: vec![AnalysedModule::new(path)],
    };
    FlogSmells::new(&configuration)
        .unwrap()
        .run(&mut analysed_modules)
        .unwrap();
    ReekSmells::new(&analysed_modules, &configuration)
        .unwrap()
        .run(&mut analysed_modules)
        .unwrap();
    Complexity::new(&configuration)
        .unwrap()
        .run(&mut analysed_modules)
        .unwrap();
    analysed_modules.modules.remove(0)
}

fn read(path: &str) -> Vec<u8> {
    std::fs::read(project_path().join(path)).unwrap()
}

fn smells_json(analysed_module: &AnalysedModule) -> Vec<Json> {
    analysed_module.smells.iter().map(Smell::to_json).collect()
}

fn duplicate_code_smell(path: &str) -> Smell {
    Smell {
        context: "Similar code".to_string(),
        cost: 2,
        locations: vec![Location::new(path, 1), Location::new("lib/other.rb", 3)],
        message: "found in 2 nodes".to_string(),
        score: Some(50),
        status: SmellStatus::New,
        smell_type: "DuplicateCode".to_string(),
        analyser: Analyser::Flay,
    }
}

#[test]
fn matches_the_analysers_for_the_saved_file() {
    for path in [
        "test/samples/flog/smelly.rb",
        "test/samples/flog/complex.rb",
        "test/samples/reek/smelly.rb",
    ] {
        let expected = analyse_with_the_analysers(path);
        let analysed_module = analyse(path, &read(path), FlayResult::default()).unwrap();

        assert_eq!(
            smells_json(&analysed_module),
            smells_json(&expected),
            "{path}"
        );
        assert_eq!(analysed_module.complexity, expected.complexity, "{path}");
        assert_eq!(analysed_module.cost(), expected.cost(), "{path}");
        assert_eq!(analysed_module.rating(), expected.rating(), "{path}");
    }
}

#[test]
fn analyses_the_source_given_rather_than_the_file() {
    let path = "test/samples/reek/not_smelly.rb";
    let analysed_module = analyse(
        path,
        &read("test/samples/flog/complex.rb"),
        FlayResult::default(),
    )
    .unwrap();

    assert_eq!(analysed_module.complexity, 27.24);
    let flog_smell = analysed_module
        .smells
        .iter()
        .find(|smell| smell.analyser == Analyser::Flog)
        .unwrap();
    assert_eq!(flog_smell.locations, [Location::new(path, 2)]);
}

#[test]
fn source_that_does_not_parse_gives_no_module() {
    assert!(analyse(
        "test/samples/flog/smelly.rb",
        b"def a(\n",
        FlayResult::default()
    )
    .is_none());
}

#[test]
fn the_flay_result_given_gives_the_first_smells_the_duplication_and_part_of_the_cost() {
    let path = "test/samples/flog/complex.rb";
    let flay_result = FlayResult {
        smells: vec![duplicate_code_smell(path)],
        duplication: 50,
    };
    let analysed_module = analyse(path, &read(path), flay_result).unwrap();

    assert_eq!(analysed_module.smells[0].smell_type, "DuplicateCode");
    assert_eq!(analysed_module.duplication, 50);
    assert_eq!(analysed_module.cost(), 2.0 + 27.24 / 25.0);
}

#[test]
fn a_path_reek_excludes_has_no_reek_smells() {
    let path = "test/samples/reek/excluded.rb";
    let analysed_module = analyse(
        path,
        &read("test/samples/reek/smelly.rb"),
        FlayResult::default(),
    )
    .unwrap();

    assert!(!analysed_module
        .smells
        .iter()
        .any(|smell| smell.analyser == Analyser::Reek));
}

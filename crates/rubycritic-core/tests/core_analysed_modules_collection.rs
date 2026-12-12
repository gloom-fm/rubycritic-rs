//! Port of `test/lib/rubycritic/core/analysed_modules_collection_test.rb`.
//! The paths are relative to the `rubycritic-rs` directory, as in Ruby.

mod core_support;

use core_support::{project_path, ChangedDirectory};
use rubycritic_core::core::{AnalysedModule, AnalysedModulesCollection};
use rubycritic_core::ruby_file::glob;
use rubycritic_core::source_locator::{SourceLocator, SourceLocatorOptions};

/// `SourceLocator.new(paths)` with `Config.ruby_extensions` stubbed to
/// `.rb`.
fn source_locator(paths: &[&str]) -> SourceLocator {
    let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
    let options = SourceLocatorOptions {
        ruby_extensions: vec![".rb".to_string()],
        deduplicate_symlinks: false,
    };
    SourceLocator::new(&paths, &options).expect("paths are readable")
}

fn collection(paths: &[&str]) -> AnalysedModulesCollection {
    AnalysedModulesCollection::new(&source_locator(paths))
}

#[test]
fn an_empty_path_gives_an_empty_collection() {
    let _directory = ChangedDirectory::to(project_path());
    assert_eq!(collection(&[""]).iter().count(), 0);
}

#[test]
fn a_list_of_files_registers_one_module_per_existent_file() {
    let _directory = ChangedDirectory::to(project_path());
    let paths = [
        "test/samples/doesnt_exist.rb",
        "test/samples/no_methods.rb",
        "test/samples/empty.rb",
    ];
    assert_eq!(collection(&paths).iter().count(), 2);
}

#[test]
fn a_directory_registers_all_files_recursively() {
    let _directory = ChangedDirectory::to(project_path());
    assert_eq!(
        collection(&["test/samples/"]).iter().count(),
        glob("test/samples/**/*.rb").len()
    );
}

#[test]
fn redundant_paths_give_a_redundant_collection() {
    let _directory = ChangedDirectory::to(project_path());
    assert_eq!(
        collection(&["test/samples/flog", "test/samples/flog/complex.rb"])
            .iter()
            .count(),
        3
    );
}

#[test]
fn pre_existing_modules_keep_their_values() {
    let _directory = ChangedDirectory::to(project_path());
    let analysed_modules = [AnalysedModule {
        name: "Name".to_string(),
        churn: 2,
        committed_at: Some("2024-01-01 00:00:00 +0000".to_string()),
        complexity: 2.0,
        duplication: 0,
        methods_count: 2,
        ..AnalysedModule::new("test/samples/empty.rb")
    }];
    let collection = AnalysedModulesCollection::from_modules(
        &source_locator(&["test/samples/empty.rb"]),
        &analysed_modules,
    );

    assert_eq!(collection.iter().count(), 1);
    let analysed_module = collection.iter().next().unwrap();
    assert_eq!(analysed_module.name, "Name");
    assert_eq!(analysed_module.churn, 2);
    assert_eq!(analysed_module.complexity, 2.0);
    assert_eq!(analysed_module.duplication, 0);
    assert_eq!(analysed_module.methods_count, 2);
}

#[test]
fn where_finds_the_modules_with_the_paths_given() {
    let _directory = ChangedDirectory::to(project_path());
    let analysed_modules = [
        AnalysedModule {
            name: "Empty".to_string(),
            ..AnalysedModule::new("test/samples/empty.rb")
        },
        AnalysedModule {
            name: "Unparsable".to_string(),
            ..AnalysedModule::new("test/samples/no_methods.rb")
        },
    ];
    let paths = ["test/samples/empty.rb", "test/samples/no_methods.rb"];
    let collection =
        AnalysedModulesCollection::from_modules(&source_locator(&paths), &analysed_modules);

    assert_eq!(collection.iter().count(), 2);
    assert_eq!(
        collection
            .where_paths(&["test/samples/empty.rb".to_string()])
            .len(),
        1
    );
    assert_eq!(
        collection
            .where_paths(&["test/samples/no_methods.rb".to_string()])
            .len(),
        1
    );
}

#[test]
fn score_without_modules_is_zero() {
    let _directory = ChangedDirectory::to(project_path());
    assert_eq!(collection(&[""]).score(), 0.0);
}

#[test]
fn score_of_modules_not_analysed_is_zero() {
    let _directory = ChangedDirectory::to(project_path());
    assert_eq!(collection(&["test/samples/flog"]).score(), 0.0);
}

/// The modules of `test/samples/flog` and `test/samples/flay`, each with a
/// complexity that makes its cost the one given (Ruby stubs `cost`).
fn score_with_costs(costs: [f64; 4]) -> f64 {
    let _directory = ChangedDirectory::to(project_path());
    let mut collection = collection(&["test/samples/flog", "test/samples/flay"]);
    assert_eq!(collection.iter().count(), costs.len());
    for (analysed_module, cost) in collection.iter_mut().zip(costs) {
        analysed_module.complexity = cost * rubycritic_core::core::COMPLEXITY_FACTOR;
        assert_eq!(analysed_module.cost(), cost);
    }
    collection.score()
}

#[test]
fn score_of_perfect_modules_is_the_maximum() {
    assert_eq!(score_with_costs([0.0, 0.0, 0.0, 0.0]), 100.0);
}

#[test]
fn score_of_very_bad_modules_is_zero() {
    assert_eq!(score_with_costs([16.0, 16.0, 16.0, 16.0]), 0.0);
}

#[test]
fn score_of_horrible_modules_is_zero() {
    assert_eq!(score_with_costs([32.0, 32.0, 32.0, 32.0]), 0.0);
}

#[test]
fn score_of_mixed_modules() {
    assert_eq!(score_with_costs([32.0, 2.0, 0.0, 2.0]), 43.75);
}

#[test]
fn score_limits_the_impact_of_a_module_above_the_cost_limit() {
    assert_eq!(score_with_costs([220.0, 2.0, 0.0, 2.0]), 43.75);
}

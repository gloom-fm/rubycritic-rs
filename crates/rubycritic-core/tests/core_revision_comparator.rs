//! Port of `test/lib/rubycritic/revision_comparator_test.rb`. Ruby stubs
//! the source control system, `File.file?` and `Serializer`; here a
//! temporary git repository and a snapshot written with `serializer::dump`
//! stand in for them.

mod core_support;

use std::path::Path;

use core_support::{default_options, git, git_repository, ChangedDirectory, TempDir};
use rubycritic_core::configuration::Configuration;
use rubycritic_core::core::{
    AnalysedModule, AnalysedModulesCollection, Analyser, Smell, SmellStatus,
};
use rubycritic_core::revision_comparator::{self, SNAPSHOTS_DIR_NAME};
use rubycritic_core::serializer;
use rubycritic_core::source_control_systems::{Git, SourceControlSystem};

fn smell(context: &str, status: SmellStatus) -> Smell {
    Smell {
        context: context.to_string(),
        cost: 0,
        locations: Vec::new(),
        message: "has a flog score of 30".to_string(),
        score: Some(30),
        status,
        smell_type: "HighComplexity".to_string(),
        analyser: Analyser::Flog,
    }
}

/// One module whose smells are both `old`, so a smell the status setter
/// does not reach keeps `old`.
fn analysed_modules() -> AnalysedModulesCollection {
    let smells = vec![
        smell("A#before", SmellStatus::Old),
        smell("A#now", SmellStatus::Old),
    ];
    AnalysedModulesCollection {
        modules: vec![AnalysedModule {
            smells,
            ..AnalysedModule::new("a.rb")
        }],
    }
}

fn statuses(analysed_modules: &AnalysedModulesCollection) -> Vec<SmellStatus> {
    analysed_modules
        .iter()
        .flat_map(|analysed_module| &analysed_module.smells)
        .map(|smell| smell.status)
        .collect()
}

/// `Config.set` with its root under `directory`.
fn configuration(directory: &Path, source_control_system: SourceControlSystem) -> Configuration {
    let mut configuration =
        Configuration::set(&default_options(), directory).expect("configuration is set");
    configuration.set_root(&directory.join("tmp/rubycritic").to_string_lossy());
    configuration.source_control_system = Some(source_control_system);
    configuration
}

/// `revision_file`: `root/snapshots/VERSION/<digest of the paths>/<HEAD>`,
/// where the binary's digest is the CRC-32 of the paths joined by NUL.
fn revision_file(configuration: &Configuration, paths: &[String], head_reference: &str) -> String {
    let paths_digest = format!("{:08x}", crc32fast::hash(paths.join("\0").as_bytes()));
    format!(
        "{}/{SNAPSHOTS_DIR_NAME}/{}/{paths_digest}/{head_reference}",
        configuration.root,
        rubycritic_core::VERSION
    )
}

#[test]
fn does_not_compare_with_previous_results_without_a_revision() {
    let directory = TempDir::new();
    let mut configuration = configuration(directory.path(), SourceControlSystem::Double);
    let mut analysed_modules = analysed_modules();
    revision_comparator::set_statuses(
        &[".".to_string()],
        &mut analysed_modules,
        &mut configuration,
    )
    .unwrap();
    assert_eq!(
        statuses(&analysed_modules),
        [SmellStatus::Old, SmellStatus::Old]
    );
}

#[test]
fn does_not_set_statuses_without_previously_cached_results() {
    let repository = git_repository("main", &[("a.rb", "class A\nend\n")]);
    let _directory = ChangedDirectory::to(repository.path());
    let paths = vec![".".to_string()];
    let mut configuration = configuration(
        repository.path(),
        SourceControlSystem::Git(Git::new(&paths, None)),
    );
    let mut analysed_modules = analysed_modules();
    revision_comparator::set_statuses(&paths, &mut analysed_modules, &mut configuration).unwrap();
    assert_eq!(
        statuses(&analysed_modules),
        [SmellStatus::Old, SmellStatus::Old]
    );
}

#[test]
fn loads_previously_cached_results_and_sets_the_statuses() {
    let repository = git_repository("main", &[("a.rb", "class A\nend\n")]);
    let _directory = ChangedDirectory::to(repository.path());
    let paths = vec![".".to_string()];
    let mut configuration = configuration(
        repository.path(),
        SourceControlSystem::Git(Git::new(&paths, None)),
    );
    let head_reference = git(repository.path(), &["rev-parse", "--verify", "HEAD"])
        .trim_end()
        .to_string();
    let snapshot = revision_file(&configuration, &paths, &head_reference);
    serializer::dump(
        Path::new(&snapshot),
        &[&smell("A#before", SmellStatus::New)],
    )
    .unwrap();

    let mut analysed_modules = analysed_modules();
    revision_comparator::set_statuses(&paths, &mut analysed_modules, &mut configuration).unwrap();
    assert_eq!(
        statuses(&analysed_modules),
        [SmellStatus::Old, SmellStatus::New]
    );
}

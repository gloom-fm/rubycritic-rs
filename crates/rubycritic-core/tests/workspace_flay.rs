//! `WorkspaceFlay`, run in a temporary directory holding copies of
//! `test/samples/flay`, with the default paths (`.`).

mod analysers_common;

use std::path::Path;

use analysers_common::{
    configuration, lock_process_state, project_path, TempDir, WorkingDirectory,
};
use rubycritic_core::analysers::flay_smells::FlaySmells;
use rubycritic_core::analysers::{source_locator, source_locator_options};
use rubycritic_core::core::{AnalysedModulesCollection, Smell};
use rubycritic_core::ruby_json::Json;
use rubycritic_core::workspace_flay::{FlayResult, WorkspaceFlay};

const SMELLY: &str = "test/samples/flay/smelly.rb";
const SMELLY2: &str = "test/samples/flay/smelly2.rb";

/// A temporary directory with the samples (and `.flayignore` when
/// `flayignore` is true), made the working directory.
struct Workspace {
    _working_directory: WorkingDirectory,
    directory: TempDir,
}

impl Workspace {
    fn new(name: &str, flayignore: bool) -> Self {
        let directory = TempDir::new(name);
        std::fs::create_dir_all(directory.path.join("test/samples/flay")).unwrap();
        for sample in [SMELLY, SMELLY2] {
            std::fs::copy(project_path().join(sample), directory.path.join(sample)).unwrap();
        }
        if flayignore {
            std::fs::copy(
                project_path().join("test/samples/flay/.flayignore"),
                directory.path.join(".flayignore"),
            )
            .unwrap();
        }
        Workspace {
            _working_directory: WorkingDirectory::change_to(&directory.path),
            directory,
        }
    }

    fn write(&self, path: &str, source: &str) {
        let path = self.directory.path.join(path);
        std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).unwrap();
        std::fs::write(path, source).unwrap();
    }
}

/// `FlaySmells.new(analysed_modules).run` over the modules
/// `analysers::run` would make for the default paths.
fn flay_smells_run() -> AnalysedModulesCollection {
    let configuration = configuration();
    let source_locator = source_locator(
        &configuration.paths,
        &source_locator_options(&configuration),
    )
    .unwrap();
    let mut analysed_modules = AnalysedModulesCollection::new(&source_locator);
    FlaySmells::new(&analysed_modules, &configuration)
        .unwrap()
        .run(&mut analysed_modules);
    analysed_modules
}

fn smells_json(smells: &[Smell]) -> Vec<Json> {
    smells.iter().map(Smell::to_json).collect()
}

fn assert_matches_flay_smells(workspace_flay: &WorkspaceFlay) {
    let analysed_modules = flay_smells_run();
    assert!(!analysed_modules.modules.is_empty());
    for analysed_module in &analysed_modules.modules {
        let result = workspace_flay.result(analysed_module.path());
        assert_eq!(
            smells_json(&result.smells),
            smells_json(&analysed_module.smells),
            "{}",
            analysed_module.path()
        );
        assert_eq!(
            result.duplication,
            analysed_module.duplication,
            "{}",
            analysed_module.path()
        );
    }
}

fn sorted(mut paths: Vec<String>) -> Vec<String> {
    paths.sort();
    paths
}

#[test]
fn matches_flay_smells() {
    let _lock = lock_process_state();
    let _workspace = Workspace::new("workspace-flay", false);

    let workspace_flay = WorkspaceFlay::new(&configuration()).unwrap();

    assert_eq!(workspace_flay.result(SMELLY).duplication, 18);
    assert_matches_flay_smells(&workspace_flay);
}

#[test]
fn leaves_out_the_files_in_flayignore() {
    let _lock = lock_process_state();
    let _workspace = Workspace::new("workspace-flay-ignored", true);

    let workspace_flay = WorkspaceFlay::new(&configuration()).unwrap();

    assert!(workspace_flay.result(SMELLY).smells.is_empty());
    assert_matches_flay_smells(&workspace_flay);
}

#[test]
fn a_save_reads_the_saved_file_and_names_the_files_whose_result_changed() {
    let _lock = lock_process_state();
    let workspace = Workspace::new("workspace-flay-save", false);
    let mut workspace_flay = WorkspaceFlay::new(&configuration()).unwrap();
    assert!(!workspace_flay.result(SMELLY2).smells.is_empty());

    workspace.write(SMELLY2, "class Ramsay\nend\n");
    let changed = workspace_flay.save(SMELLY2).unwrap();

    assert_eq!(sorted(changed), [SMELLY, SMELLY2]);
    assert!(workspace_flay.result(SMELLY2).smells.is_empty());
    assert_matches_flay_smells(&workspace_flay);
}

#[test]
fn a_save_that_changes_no_result_names_no_file() {
    let _lock = lock_process_state();
    let workspace = Workspace::new("workspace-flay-unchanged", false);
    let mut workspace_flay = WorkspaceFlay::new(&configuration()).unwrap();

    workspace.write(
        SMELLY2,
        &format!("{}# a comment\n", std::fs::read_to_string(SMELLY2).unwrap()),
    );

    assert_eq!(workspace_flay.save(SMELLY2).unwrap(), Vec::<String>::new());
}

#[test]
fn a_save_adds_the_files_created_since_the_last_listing() {
    let _lock = lock_process_state();
    let workspace = Workspace::new("workspace-flay-new-file", false);
    let mut workspace_flay = WorkspaceFlay::new(&configuration()).unwrap();
    let new_file = "lib/gordon.rb";

    workspace.write(
        new_file,
        &std::fs::read_to_string(SMELLY2)
            .unwrap()
            .replace("Ramsay", "Gordon"),
    );
    let changed = workspace_flay.save(new_file).unwrap();

    assert!(changed.contains(&new_file.to_string()));
    assert_ne!(
        workspace_flay.result(new_file).duplication,
        FlayResult::default().duplication
    );
    assert_matches_flay_smells(&workspace_flay);
}

#[test]
fn a_file_that_does_not_parse_is_left_out() {
    let _lock = lock_process_state();
    let workspace = Workspace::new("workspace-flay-syntax-error", false);
    let mut workspace_flay = WorkspaceFlay::new(&configuration()).unwrap();

    workspace.write(SMELLY2, "class Ramsay\n  def flay(\nend\n");
    workspace_flay.save(SMELLY2).unwrap();

    assert!(workspace_flay.result(SMELLY2).smells.is_empty());
    assert_matches_flay_smells(&workspace_flay);
}

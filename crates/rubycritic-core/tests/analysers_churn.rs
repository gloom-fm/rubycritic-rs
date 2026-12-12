//! `test/lib/rubycritic/analysers/churn_test.rb`. Instead of a
//! `SourceControlSystem` double, the file is committed once to a temporary
//! git repository with a fixed date.

mod analysers_common;

use std::path::Path;
use std::process::Command;

use analysers_common::{configuration, lock_process_state, TempDir, WorkingDirectory};
use rubycritic_core::analysers::churn;
use rubycritic_core::core::{AnalysedModule, AnalysedModulesCollection};
use rubycritic_core::source_control_systems::{Git, SourceControlSystem};

const COMMIT_DATE: &str = "2013-10-09T12:52:49+0100";

fn git(directory: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(directory)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "Author")
        .env("GIT_AUTHOR_EMAIL", "author@example.com")
        .env("GIT_COMMITTER_NAME", "Author")
        .env("GIT_COMMITTER_EMAIL", "author@example.com")
        .env("GIT_AUTHOR_DATE", COMMIT_DATE)
        .env("GIT_COMMITTER_DATE", COMMIT_DATE)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} failed");
}

/// `Churn.new([analysed_module]).run` in a repository where
/// `path_to_some_file.rb` has one commit.
fn analyse_a_file_with_one_commit() -> AnalysedModule {
    let _lock = lock_process_state();
    let repository = TempDir::new("churn");
    git(&repository.path, &["init", "--quiet"]);
    std::fs::write(
        repository.path.join("path_to_some_file.rb"),
        "class Foo\nend\n",
    )
    .unwrap();
    git(&repository.path, &["add", "path_to_some_file.rb"]);
    git(
        &repository.path,
        &["commit", "--quiet", "--message", "Add a file"],
    );
    let _working_directory = WorkingDirectory::change_to(&repository.path);

    let mut configuration = configuration();
    configuration.source_control_system = Some(SourceControlSystem::Git(Git::new(
        &configuration.paths,
        None,
    )));
    let mut analysed_modules = AnalysedModulesCollection {
        modules: vec![AnalysedModule::new("path_to_some_file.rb")],
    };
    churn::run(&mut analysed_modules, &mut configuration).unwrap();
    analysed_modules.modules.remove(0)
}

#[test]
fn calculates_the_churn_of_a_file() {
    assert_eq!(analyse_a_file_with_one_commit().churn, 1);
}

#[test]
fn determines_the_date_of_the_last_commit_of_a_file() {
    assert_eq!(
        analyse_a_file_with_one_commit().committed_at.as_deref(),
        Some("2013-10-09 12:52:49 +0100")
    );
}

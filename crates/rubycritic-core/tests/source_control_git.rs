//! Ports `test/lib/rubycritic/source_control_systems/git_test.rb` against
//! temporary git repositories.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use rubycritic_core::source_control_systems::git::{self, Git};

/// The tests that change the current directory hold this.
static CURRENT_DIRECTORY: Mutex<()> = Mutex::new(());

/// Changes the current directory, and changes it back when dropped.
struct CurrentDirectory {
    previous: PathBuf,
}

impl CurrentDirectory {
    fn change_to(directory: &Path) -> Self {
        let previous = std::env::current_dir().unwrap();
        std::env::set_current_dir(directory).unwrap();
        CurrentDirectory { previous }
    }
}

impl Drop for CurrentDirectory {
    fn drop(&mut self) {
        std::env::set_current_dir(&self.previous).unwrap();
    }
}

/// An empty git repository in a new temporary directory.
fn repository(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!(
        "rubycritic-source-control-git-{name}-{}",
        std::process::id()
    ));
    if directory.exists() {
        std::fs::remove_dir_all(&directory).unwrap();
    }
    std::fs::create_dir_all(&directory).unwrap();
    let directory = std::fs::canonicalize(directory).unwrap();
    run_git(
        &directory,
        &["init", "--quiet", "--initial-branch=main"],
        "2014-01-01T00:00:00+0000",
    );
    directory
}

fn run_git(directory: &Path, args: &[&str], date: &str) {
    let status = Command::new("git")
        .args(args)
        .current_dir(directory)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .env("GIT_AUTHOR_DATE", date)
        .env("GIT_COMMITTER_DATE", date)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} failed");
}

/// Writes `path` and commits it on `date`.
fn commit(directory: &Path, path: &str, contents: &str, date: &str) {
    let file = directory.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, contents).unwrap();
    run_git(directory, &["add", path], date);
    run_git(directory, &["commit", "--quiet", "-m", path], date);
}

#[test]
fn switch_branch_checks_out_the_branch() {
    let _lock = CURRENT_DIRECTORY
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let directory = repository("switch-branch");
    commit(
        &directory,
        "lib/a.rb",
        "a = 1\n",
        "2014-01-01T00:00:00+0000",
    );
    run_git(
        &directory,
        &["branch", "_branch_"],
        "2014-01-01T00:00:00+0000",
    );
    let current_directory = CurrentDirectory::change_to(&directory);

    git::switch_branch("_branch_").unwrap();

    assert_eq!(git::current_branch().unwrap(), "_branch_");
    drop(current_directory);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn churn_reads_the_churn_after_and_paths_options() {
    // `Churn#stats` expands relative paths from the current directory.
    let _lock = CURRENT_DIRECTORY
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let directory = repository("churn");
    commit(
        &directory,
        "lib/a.rb",
        "a = 1\n",
        "2014-03-19T18:17:28+0000",
    );
    commit(
        &directory,
        "lib/a.rb",
        "a = 2\n",
        "2020-01-31T08:01:07+0000",
    );
    commit(
        &directory,
        "other/b.rb",
        "b = 1\n",
        "2020-02-01T08:01:07+0000",
    );
    let paths = [directory.join("lib").to_string_lossy().into_owned()];

    let mut without_churn_after = Git::new(&paths, None);
    assert_eq!(without_churn_after.revisions_count("lib/a.rb").unwrap(), 2);
    assert_eq!(
        without_churn_after.revisions_count("other/b.rb").unwrap(),
        0
    );

    let mut with_churn_after = Git::new(&paths, Some("2015-01-01"));
    assert_eq!(with_churn_after.revisions_count("lib/a.rb").unwrap(), 1);
    assert_eq!(
        with_churn_after
            .date_of_last_commit("lib/a.rb")
            .unwrap()
            .as_deref(),
        Some("2020-01-31 08:01:07 +0000")
    );

    std::fs::remove_dir_all(directory).unwrap();
}

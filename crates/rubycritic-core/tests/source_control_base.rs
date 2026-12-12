//! Ports `test/lib/rubycritic/source_control_systems/base_test.rb` and
//! `double_test.rb`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use rubycritic_core::source_control_systems::SourceControlSystem;

/// The tests that change the current directory or `P4CLIENT` hold this.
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

/// A new temporary directory, outside any git repository.
fn directory(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!(
        "rubycritic-source-control-base-{name}-{}",
        std::process::id()
    ));
    if directory.exists() {
        std::fs::remove_dir_all(&directory).unwrap();
    }
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::canonicalize(directory).unwrap()
}

#[test]
fn create_makes_the_supported_source_control_system() {
    let _lock = CURRENT_DIRECTORY
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let outside = directory("outside");
    let repository = directory("repository");
    let status = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&repository)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .status()
        .unwrap();
    assert!(status.success());
    let current_directory = CurrentDirectory::change_to(&outside);

    let system =
        SourceControlSystem::create(&[repository.to_string_lossy().into_owned()], None).unwrap();

    assert!(matches!(system, SourceControlSystem::Git(_)), "{system:?}");
    drop(current_directory);
    std::fs::remove_dir_all(outside).unwrap();
    std::fs::remove_dir_all(repository).unwrap();
}

#[test]
fn create_makes_a_double_without_a_source_control_system() {
    let _lock = CURRENT_DIRECTORY
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let outside = directory("double");
    std::env::remove_var("P4CLIENT");
    let current_directory = CurrentDirectory::change_to(&outside);

    let system = SourceControlSystem::create(&[".".to_string()], None).unwrap();

    assert!(matches!(system, SourceControlSystem::Double), "{system:?}");
    drop(current_directory);
    std::fs::remove_dir_all(outside).unwrap();
}

#[test]
fn a_double_has_no_revisions_commits_or_revision() {
    let mut system = SourceControlSystem::Double;

    assert_eq!(system.revisions_count("lib/a.rb").unwrap(), 0);
    assert_eq!(system.date_of_last_commit("lib/a.rb").unwrap(), None);
    assert!(!system.revision().unwrap());
}

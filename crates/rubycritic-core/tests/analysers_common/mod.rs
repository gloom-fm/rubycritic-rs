//! What the analysers' tests share: the project directory the Ruby tests
//! run from, a default `Configuration`, temporary directories, and a lock
//! for the tests that change the working directory or the environment.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use rubycritic_core::cli::options;
use rubycritic_core::configuration::Configuration;

/// Held by every test in a file that changes the working directory or an
/// environment variable, both of which the test threads share.
static PROCESS_STATE: Mutex<()> = Mutex::new(());

pub fn lock_process_state() -> MutexGuard<'static, ()> {
    PROCESS_STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// `PathHelper.project_path`: the RubyCritic checkout, where `test/samples`
/// and `.reek.yml` are.
pub fn project_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

/// `Config` with no options and no `.rubycritic.yml`.
pub fn configuration() -> Configuration {
    let options =
        options::parse(Vec::new(), false, Path::new("/nonexistent/.rubycritic.yml")).unwrap();
    Configuration::set(&options, &project_path()).unwrap()
}

/// Changes the working directory, and changes it back when dropped (also
/// when the test panics). Hold `lock_process_state` while it lives.
pub struct WorkingDirectory {
    previous: PathBuf,
}

impl WorkingDirectory {
    pub fn change_to(directory: &Path) -> Self {
        let previous = std::env::current_dir().unwrap();
        std::env::set_current_dir(directory).unwrap();
        WorkingDirectory { previous }
    }
}

impl Drop for WorkingDirectory {
    fn drop(&mut self) {
        std::env::set_current_dir(&self.previous).unwrap();
    }
}

/// A new empty directory under the system's temporary directory, removed
/// when dropped.
pub struct TempDir {
    pub path: PathBuf,
}

impl TempDir {
    pub fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("rubycritic-{name}-{}", std::process::id()));
        if path.exists() {
            std::fs::remove_dir_all(&path).unwrap();
        }
        std::fs::create_dir_all(&path).unwrap();
        TempDir {
            path: path.canonicalize().unwrap(),
        }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.path).ok();
    }
}

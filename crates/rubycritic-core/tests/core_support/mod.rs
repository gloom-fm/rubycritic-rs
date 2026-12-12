//! Helpers for the tests ported from `test/lib/rubycritic` (core model,
//! commands, configuration): temporary directories, temporary git
//! repositories and changing the working directory.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};

use rubycritic_core::cli::options::{self, Options};

/// The working directory is global to the process and cargo runs a test
/// file's tests in threads: every test that changes it holds this lock.
static CURRENT_DIRECTORY: Mutex<()> = Mutex::new(());

/// The `rubycritic-rs` directory, where the Ruby tests run.
pub fn project_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("rubycritic-rs exists")
}

/// `Dir.chdir(path)` for the life of the guard, which restores the previous
/// working directory when dropped, also on panic.
pub struct ChangedDirectory {
    previous: PathBuf,
    _lock: MutexGuard<'static, ()>,
}

impl ChangedDirectory {
    pub fn to(path: impl AsRef<Path>) -> Self {
        let lock = CURRENT_DIRECTORY
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let previous = std::env::current_dir().expect("current directory");
        std::env::set_current_dir(path.as_ref()).expect("changed directory");
        ChangedDirectory {
            previous,
            _lock: lock,
        }
    }
}

impl Drop for ChangedDirectory {
    fn drop(&mut self) {
        std::env::set_current_dir(&self.previous).expect("restored directory");
    }
}

/// `Dir.mktmpdir`: removed when dropped.
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn new() -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "rubycritic-test-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&path).expect("created temporary directory");
        TempDir {
            path: path.canonicalize().expect("temporary directory exists"),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn mkdir_p(&self, relative: &str) {
        std::fs::create_dir_all(self.path.join(relative)).expect("created directory");
    }

    pub fn write(&self, relative: &str, contents: &str) {
        std::fs::write(self.path.join(relative), contents).expect("wrote file");
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// Runs `git args` in `directory`, without the user's configuration and
/// with fixed dates, and returns its standard output.
pub fn git(directory: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(directory)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "RubyCritic")
        .env("GIT_AUTHOR_EMAIL", "rubycritic@example.com")
        .env("GIT_COMMITTER_NAME", "RubyCritic")
        .env("GIT_COMMITTER_EMAIL", "rubycritic@example.com")
        .env("GIT_AUTHOR_DATE", "2024-01-01T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2024-01-01T00:00:00Z")
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("git prints UTF-8")
}

/// A temporary git repository on `branch`, with `files` committed.
pub fn git_repository(branch: &str, files: &[(&str, &str)]) -> TempDir {
    let directory = TempDir::new();
    git(
        directory.path(),
        &["init", "--quiet", "--initial-branch", branch],
    );
    commit(&directory, files, "Initial commit");
    directory
}

/// Writes `files` and commits them.
pub fn commit(directory: &TempDir, files: &[(&str, &str)], message: &str) {
    for (name, contents) in files {
        directory.write(name, contents);
    }
    git(directory.path(), &["add", "--all"]);
    git(
        directory.path(),
        &["commit", "--quiet", "--message", message],
    );
}

/// `Cli::Options.new(argv).parse.to_h` in the current directory.
pub fn parse_options(argv: &[&str]) -> Options {
    let argv = argv.iter().map(|word| word.to_string()).collect();
    options::parse(argv, false, Path::new(rubycritic_core::cli::file::FILENAME))
        .expect("options parse")
}

/// `Cli::Options.new([]).parse.to_h` without reading `.rubycritic.yml`.
pub fn default_options() -> Options {
    options::parse(Vec::new(), false, Path::new("/nonexistent/.rubycritic.yml"))
        .expect("options parse")
}

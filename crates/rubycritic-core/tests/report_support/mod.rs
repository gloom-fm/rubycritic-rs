//! What the report tests share: a copy of `test/samples` to analyse and
//! write reports into (the Ruby tests use FakeFS), and a `Configuration`.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rubycritic_core::cli::options;
use rubycritic_core::configuration::Configuration;
use rubycritic_core::core::AnalysedModulesCollection;
use rubycritic_core::source_control_systems::SourceControlSystem;

/// The tests that change the current directory or environment variables
/// hold this.
pub static ENVIRONMENT: Mutex<()> = Mutex::new(());

/// Changes the current directory, and changes it back when dropped.
pub struct CurrentDirectory {
    previous: PathBuf,
}

impl CurrentDirectory {
    pub fn change_to(directory: &Path) -> Self {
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

/// The RubyCritic project directory, where `test/samples` and `.reek.yml`
/// (which excludes `test/samples/reek/excluded.rb`) are.
fn project_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The reports the tests write to `test/samples`.
const REPORTS: [&str; 8] = [
    "assets",
    "code_index.html",
    "lint.txt",
    "overview.html",
    "report.json",
    "simple_cov_index.html",
    "smells_index.html",
    "test",
];

/// A new temporary directory with copies of the project's `test/samples`,
/// without reports, and `.reek.yml`.
pub fn project_copy(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("rubycritic-{name}-{}", std::process::id()));
    if directory.exists() {
        std::fs::remove_dir_all(&directory).unwrap();
    }
    std::fs::create_dir_all(directory.join("test")).unwrap();
    let directory = std::fs::canonicalize(directory).unwrap();
    copy_directory(
        &project_directory().join("test/samples"),
        &directory.join("test/samples"),
    );
    for report in REPORTS {
        let path = directory.join("test/samples").join(report);
        if path.is_dir() {
            std::fs::remove_dir_all(path).unwrap();
        } else if path.exists() {
            std::fs::remove_file(path).unwrap();
        }
    }
    std::fs::copy(
        project_directory().join(".reek.yml"),
        directory.join(".reek.yml"),
    )
    .unwrap();
    directory
}

/// Copies `from` into `to`, symbolic links as links.
fn copy_directory(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        let file_type = entry.file_type().unwrap();
        if file_type.is_symlink() {
            std::os::unix::fs::symlink(std::fs::read_link(entry.path()).unwrap(), target).unwrap();
        } else if file_type.is_dir() {
            copy_directory(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// `Config.set` from a command line, without `.rubycritic.yml`, and
/// without version control.
pub fn configuration(argv: &[&str]) -> Configuration {
    let argv = argv.iter().map(|word| word.to_string()).collect();
    let options = options::parse(argv, false, Path::new("no-rubycritic.yml")).unwrap();
    let mut configuration =
        Configuration::set(&options, &std::env::current_dir().unwrap()).unwrap();
    configuration.source_control_system = Some(SourceControlSystem::Double);
    configuration
}

/// `AnalysersRunner.new(path).run`.
pub fn analyse(path: &str, configuration: &mut Configuration) -> AnalysedModulesCollection {
    rubycritic_core::analysers::run(&[path.to_string()], configuration).unwrap()
}

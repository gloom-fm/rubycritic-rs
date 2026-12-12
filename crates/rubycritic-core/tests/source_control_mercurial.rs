//! Ports `test/lib/rubycritic/source_control_systems/mercurial_test.rb`
//! (`BasicInterface`) with a fake `hg` in `PATH`.

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Mutex;

use rubycritic_core::source_control_systems::SourceControlSystem;

/// The tests that change `PATH` hold this.
static ENVIRONMENT: Mutex<()> = Mutex::new(());

/// Sets an environment variable, and restores it when dropped.
struct Variable {
    name: &'static str,
    previous: Option<std::ffi::OsString>,
}

impl Variable {
    fn set(name: &'static str, value: impl AsRef<std::ffi::OsStr>) -> Self {
        let previous = std::env::var_os(name);
        std::env::set_var(name, value);
        Variable { name, previous }
    }
}

impl Drop for Variable {
    fn drop(&mut self) {
        match &self.previous {
            Some(value) => std::env::set_var(self.name, value),
            None => std::env::remove_var(self.name),
        }
    }
}

/// A directory with an `hg` that records its arguments in `hg.log` and
/// prints what `hg log` prints for a file with three changesets.
fn fake_hg() -> PathBuf {
    let directory = std::env::temp_dir().join(format!(
        "rubycritic-source-control-mercurial-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let hg = directory.join("hg");
    std::fs::write(
        &hg,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> {}/hg.log\ncase \"$*\" in\n  *isodate*) printf '2016-09-05 11:39 +0000\\n' ;;\n  *) printf '111' ;;\nesac\n",
            directory.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&hg, std::fs::Permissions::from_mode(0o755)).unwrap();
    directory
}

#[test]
fn implements_the_basic_interface() {
    let _lock = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let directory = fake_hg();
    let original_path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths = vec![directory.clone()];
    paths.extend(std::env::split_paths(&original_path));
    let path = Variable::set("PATH", std::env::join_paths(paths).unwrap());
    let mut system = SourceControlSystem::Mercurial;

    assert_eq!(system.revisions_count("lib/my file.rb").unwrap(), 3);
    assert_eq!(
        system
            .date_of_last_commit("lib/my file.rb")
            .unwrap()
            .as_deref(),
        Some("2016-09-05 11:39 +0000")
    );
    assert!(!system.revision().unwrap());
    assert_eq!(
        std::fs::read_to_string(directory.join("hg.log")).unwrap(),
        "log lib/my file.rb --template 1\nlog lib/my file.rb --template {date|isodate} --limit 1\n"
    );
    drop(path);
    std::fs::remove_dir_all(directory).unwrap();
}

//! Ports `test/lib/rubycritic/source_control_systems/perforce_test.rb` with
//! a fake `p4` in `PATH`.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rubycritic_core::source_control_systems::{perforce, Perforce};

/// The tests that change the current directory or environment variables
/// hold this.
static ENVIRONMENT: Mutex<()> = Mutex::new(());

/// Sets (or with `None` removes) an environment variable, and restores it
/// when dropped.
struct Variable {
    name: &'static str,
    previous: Option<std::ffi::OsString>,
}

impl Variable {
    fn set(name: &'static str, value: Option<&std::ffi::OsStr>) -> Self {
        let previous = std::env::var_os(name);
        match value {
            Some(value) => std::env::set_var(name, value),
            None => std::env::remove_var(name),
        }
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

/// A new temporary directory.
fn directory(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!(
        "rubycritic-source-control-perforce-{name}-{}",
        std::process::id()
    ));
    if directory.exists() {
        std::fs::remove_dir_all(&directory).unwrap();
    }
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::canonicalize(directory).unwrap()
}

/// Writes an executable `p4` into `directory` that appends its arguments
/// to `p4.log` and prints `info` for `p4 info` and `fstat` for `p4 fstat`.
fn write_p4(directory: &Path, info: &str, fstat: &str) {
    std::fs::write(directory.join("info.txt"), info).unwrap();
    std::fs::write(directory.join("fstat.txt"), fstat).unwrap();
    let p4 = directory.join("p4");
    let directory = directory.display();
    std::fs::write(
        &p4,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> {directory}/p4.log\ncase \"$1\" in\n  info) cat {directory}/info.txt ;;\n  fstat) cat {directory}/fstat.txt ;;\nesac\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&p4, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// `/some/path:<directory with p4>:/other/useless_path`, followed by the
/// original `PATH` for `sh` and `cat`.
fn path_with(p4_directory: &Path) -> std::ffi::OsString {
    let original_path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths = vec![
        PathBuf::from("/some/path"),
        p4_directory.to_path_buf(),
        PathBuf::from("/other/useless_path"),
    ];
    paths.extend(std::env::split_paths(&original_path));
    std::env::join_paths(paths).unwrap()
}

fn p4_info(current_directory: &str) -> String {
    format!(
        "User name: unit_test_user\n\
         Client name: UNIT_TEST_CLIENT\n\
         Client host: MACHINE_NAME\n\
         Client root: /path/to/client/root\n\
         Current directory: {current_directory}\n\
         Peer address: 127.0.0.1::3000\n\
         Client address: 127.0.0.1\n\
         Server address: the.server.address.com\n"
    )
}

const IN_CLIENT_DIRECTORY: &str = "/path/to/client/root/ruby_project/unit_test";
const OUTSIDE_CLIENT_DIRECTORY: &str = "/somewhere/else/ruby_project/unit_test";

#[test]
fn supported_when_p4_is_installed_p4client_is_set_and_the_directory_is_under_the_client() {
    let _lock = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let bin = directory("supported");
    write_p4(&bin, &p4_info(IN_CLIENT_DIRECTORY), "");
    let _path = Variable::set("PATH", Some(&path_with(&bin)));
    let _p4_client = Variable::set("P4CLIENT", Some("UNIT_TEST_CLIENT".as_ref()));

    assert!(perforce::supported().unwrap());
    std::fs::remove_dir_all(bin).unwrap();
}

#[test]
fn not_supported_when_no_p4_executable_is_found() {
    let _lock = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let bin = directory("no-p4");
    let _path = Variable::set("PATH", Some(&path_with(&bin)));
    let _p4_client = Variable::set("P4CLIENT", None);

    assert!(!perforce::supported().unwrap());
    std::fs::remove_dir_all(bin).unwrap();
}

#[test]
fn not_supported_when_p4client_is_not_set() {
    let _lock = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let bin = directory("no-client");
    write_p4(&bin, &p4_info(IN_CLIENT_DIRECTORY), "");
    let _path = Variable::set("PATH", Some(&path_with(&bin)));
    let _p4_client = Variable::set("P4CLIENT", None);

    assert!(!perforce::supported().unwrap());
    std::fs::remove_dir_all(bin).unwrap();
}

#[test]
fn not_supported_when_the_current_directory_is_not_under_the_client() {
    let _lock = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let bin = directory("outside-client");
    write_p4(&bin, &p4_info(OUTSIDE_CLIENT_DIRECTORY), "");
    let _path = Variable::set("PATH", Some(&path_with(&bin)));
    let _p4_client = Variable::set("P4CLIENT", Some("UNIT_TEST_CLIENT".as_ref()));

    assert!(!perforce::supported().unwrap());
    std::fs::remove_dir_all(bin).unwrap();
}

/// The `p4 fstat` output of perforce_test.rb, for files in `client`.
fn p4_stats(client: &Path) -> String {
    let client = client.display();
    format!(
        "... clientFile {client}/a_ruby_file.rb\n\
         ... headTime 1473075551\n\
         ... headRev 16\n\
         ... headChange 2103503\n\
         \n\
         ... clientFile {client}/second_ruby_file.rb\n\
         ... headTime 1464601668\n\
         ... action opened\n\
         ... headRev 12\n\
         ... headChange 2103504\n"
    )
}

/// Runs `test` in a client directory, with a `p4` whose `fstat` prints
/// [`p4_stats`], then checks that `p4` ran once.
fn with_client(name: &str, test: impl FnOnce(&mut Perforce)) {
    let _lock = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let client = directory(name);
    write_p4(&client, "", &p4_stats(&client));
    let _path = Variable::set("PATH", Some(&path_with(&client)));
    let current_directory = CurrentDirectory::change_to(&client);
    let mut system = Perforce::default();

    test(&mut system);

    let log = std::fs::read_to_string(client.join("p4.log")).unwrap();
    assert_eq!(
        log,
        format!(
            "fstat -F clientFile=*.rb -T clientFile,headRev,headTime,headChange,action {}...\n",
            client.display()
        )
    );
    drop(current_directory);
    std::fs::remove_dir_all(client).unwrap();
}

#[test]
fn retrieves_the_number_of_revisions_of_the_ruby_files() {
    with_client("revisions", |system| {
        assert_eq!(system.revisions_count("a_ruby_file.rb").unwrap(), 16);
        assert_eq!(system.revisions_count("second_ruby_file.rb").unwrap(), 12);
    });
}

#[test]
fn retrieves_the_date_of_the_last_commit_of_the_ruby_files() {
    // `local_time` is only called by this test, so the C library reads `TZ`
    // after it is set.
    with_client("dates", |system| {
        let _tz = Variable::set("TZ", Some("utc".as_ref()));
        assert_eq!(
            system.date_of_last_commit("a_ruby_file.rb").unwrap(),
            "2016-09-05 11:39:11 +0000"
        );
        assert_eq!(
            system.date_of_last_commit("second_ruby_file.rb").unwrap(),
            "2016-05-30 09:47:48 +0000"
        );
    });
}

#[test]
fn retrieves_whether_a_ruby_file_is_opened() {
    with_client("opened", |system| {
        assert!(system.revision().unwrap());
    });
}

#[test]
fn retrieves_the_head_reference_of_the_repository() {
    with_client("head", |system| {
        assert_eq!(system.head_reference().unwrap().as_deref(), Some("2103504"));
    });
}

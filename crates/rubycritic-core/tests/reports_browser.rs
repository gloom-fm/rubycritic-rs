//! Ports `test/lib/rubycritic/browser_test.rb`. Ruby opens the report with
//! Launchy; the binary runs the command in `BROWSER`.

use std::os::unix::fs::PermissionsExt;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use rubycritic_core::browser;

/// The tests that change `BROWSER` hold this.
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

#[test]
fn opens_the_report_with_the_browser() {
    let _lock = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let directory = std::env::temp_dir().join(format!("rubycritic-browser-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let opened = directory.join("opened");
    let script = directory.join("browser");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\nprintf '%s' \"$1\" > {}.tmp\nmv {0}.tmp {0}\n",
            opened.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let _browser = Variable::set("BROWSER", &script);

    browser::open("tmp/rubycritic/overview.html");

    let start = Instant::now();
    while !opened.exists() && start.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(
        std::fs::read_to_string(&opened).unwrap(),
        "tmp/rubycritic/overview.html"
    );
    std::fs::remove_dir_all(directory).unwrap();
}

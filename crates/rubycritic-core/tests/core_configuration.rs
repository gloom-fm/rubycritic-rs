//! Port of `test/lib/rubycritic/configuration_test.rb`.
//! `setup_paths_for_targets` (`find_directories`) is reached through
//! `Configuration::set`, as `Config.set` calls it.

mod core_support;

use core_support::{default_options, ChangedDirectory, TempDir};
use rubycritic_core::configuration::{Configuration, Format};
use rubycritic_core::reek_core::yaml::Value;
use rubycritic_core::ruby_file::expand_path;

/// `Config.set(options)` in the current directory.
fn configuration_with(options: &rubycritic_core::cli::options::Options) -> Configuration {
    Configuration::set(options, &std::env::current_dir().unwrap()).expect("configuration is set")
}

/// `Config.set(paths: paths)`, in `directory`, giving `Config.paths`.
fn paths_in(directory: &TempDir, paths: &[&str]) -> Vec<String> {
    let _directory = ChangedDirectory::to(directory.path());
    let mut options = default_options();
    options.paths = Value::Array(
        paths
            .iter()
            .map(|path| Value::Str(path.to_string()))
            .collect(),
    );
    configuration_with(&options).paths
}

#[test]
fn root_has_a_default() {
    let directory = TempDir::new();
    let _directory = ChangedDirectory::to(directory.path());
    let configuration = configuration_with(&default_options());
    assert_eq!(
        configuration.root,
        format!("{}/tmp/rubycritic", directory.path().display())
    );
}

#[test]
fn root_can_be_set_to_a_relative_path() {
    let directory = TempDir::new();
    let _directory = ChangedDirectory::to(directory.path());
    let mut configuration = configuration_with(&default_options());
    configuration.set_root("foo");
    assert_eq!(configuration.root, expand_path("foo"));
    assert_eq!(
        configuration.root,
        format!("{}/foo", directory.path().display())
    );
}

#[test]
fn root_can_be_set_to_an_absolute_path() {
    let directory = TempDir::new();
    let _directory = ChangedDirectory::to(directory.path());
    let mut configuration = configuration_with(&default_options());
    configuration.set_root("/foo");
    assert_eq!(configuration.root, "/foo");
}

#[test]
fn formats_are_html_by_default() {
    let directory = TempDir::new();
    let _directory = ChangedDirectory::to(directory.path());
    let options = rubycritic_core::cli::options::Options {
        formats: Vec::new(),
        ..default_options()
    };
    assert_eq!(configuration_with(&options).formats, [Some(Format::Html)]);
}

#[test]
fn paths_without_wildcards_are_kept() {
    let directory = TempDir::new();
    assert_eq!(
        paths_in(&directory, &["lib", "app/models"]),
        ["lib", "app/models"]
    );
}

#[test]
fn wildcard_patterns_expand_to_matching_directories() {
    let directory = TempDir::new();
    for path in [
        "src/controllers",
        "src/admin/app",
        "src/admin/lib",
        "src/customer/app",
        "src/models",
        "src/views",
        "lib/tasks",
    ] {
        directory.mkdir_p(path);
    }
    let mut paths = paths_in(&directory, &["src/**/app"]);
    paths.sort();
    assert_eq!(paths, ["src/admin/app", "src/customer/app"]);
}

#[test]
fn wildcard_expansion_excludes_tmp_directories() {
    let directory = TempDir::new();
    for path in ["src/models", "app/models", "tmp/cache", "tmp/logs"] {
        directory.mkdir_p(path);
    }
    let paths = paths_in(&directory, &["**"]);
    for excluded in ["tmp/cache", "tmp/logs", "tmp"] {
        assert!(
            !paths.iter().any(|path| path == excluded),
            "{paths:?} includes {excluded}"
        );
    }
    for included in ["src", "app"] {
        assert!(
            paths.iter().any(|path| path == included),
            "{paths:?} lacks {included}"
        );
    }
}

#[test]
fn mixed_wildcard_and_plain_paths_are_both_kept() {
    let directory = TempDir::new();
    for path in ["app/models", "app/controllers", "lib/tasks", "spec/support"] {
        directory.mkdir_p(path);
    }
    let paths = paths_in(&directory, &["app/**", "lib", "spec/support"]);
    for included in ["app/models", "app/controllers", "lib", "spec/support"] {
        assert!(
            paths.iter().any(|path| path == included),
            "{paths:?} lacks {included}"
        );
    }
}

#[test]
fn a_wildcard_matching_nothing_gives_no_paths() {
    let directory = TempDir::new();
    assert!(paths_in(&directory, &["nonexistent/**"]).is_empty());
}

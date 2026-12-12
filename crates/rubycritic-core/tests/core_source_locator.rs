//! Port of `test/lib/rubycritic/source_locator_test.rb`, run in
//! `test/samples/location` as in Ruby.

mod core_support;

use core_support::{project_path, ChangedDirectory};
use rubycritic_core::source_locator::{SourceLocator, SourceLocatorOptions};

/// `Config.ruby_extensions` stubbed to `.rb`.
fn options() -> SourceLocatorOptions {
    SourceLocatorOptions {
        ruby_extensions: vec![".rb".to_string()],
        deduplicate_symlinks: false,
    }
}

/// `SourceLocator.new(paths).paths`, in `test/samples/location`.
fn paths_with(paths: &[&str], options: &SourceLocatorOptions) -> Vec<String> {
    let _directory = ChangedDirectory::to(project_path().join("test/samples/location"));
    let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
    SourceLocator::new(&paths, options)
        .expect("paths are readable")
        .pathnames()
        .to_vec()
}

fn paths(paths: &[&str]) -> Vec<String> {
    paths_with(paths, &options())
}

fn sorted(mut paths: Vec<String>) -> Vec<String> {
    paths.sort();
    paths
}

#[test]
fn finds_a_single_file() {
    assert_eq!(paths(&["file0.rb"]), ["file0.rb"]);
}

#[test]
fn finds_all_the_files_inside_a_given_directory() {
    assert_eq!(paths(&["dir1"]), ["dir1/file1.rb"]);
}

#[test]
fn finds_files_through_multiple_paths() {
    assert_eq!(
        sorted(paths(&["dir1/file1.rb", "file0.rb"])),
        ["dir1/file1.rb", "file0.rb"]
    );
}

#[test]
fn finds_all_the_files() {
    assert_eq!(
        sorted(paths(&["."])),
        ["dir1/file1.rb", "file0.rb", "file0_symlink.rb"]
    );
}

#[test]
fn finds_files_with_extensions_it_is_configured_to_find() {
    let options = SourceLocatorOptions {
        ruby_extensions: vec![".rb".to_string(), ".foo".to_string()],
        ..options()
    };
    assert_eq!(
        paths_with(&["file0.rb", "ruby_file_different_extension.foo"], &options),
        ["file0.rb", "ruby_file_different_extension.foo"]
    );
}

#[test]
fn finds_files_which_have_a_ruby_shebang() {
    assert_eq!(
        paths(&["file_with_ruby_shebang"]),
        ["file_with_ruby_shebang"]
    );
}

#[test]
fn favors_a_file_over_a_symlink_to_it_when_deduplicating_symlinks() {
    let options = SourceLocatorOptions {
        deduplicate_symlinks: true,
        ..options()
    };
    assert_eq!(
        paths_with(&["file0.rb", "file0_symlink.rb"], &options),
        ["file0.rb"]
    );
    assert_eq!(
        paths_with(&["file0_symlink.rb", "file0.rb"], &options),
        ["file0.rb"]
    );
}

#[test]
fn cleans_paths_of_consecutive_slashes_and_useless_dots() {
    assert_eq!(paths(&[".//file0.rb"]), ["file0.rb"]);
}

#[test]
fn ignores_paths_to_non_existent_files() {
    assert!(paths(&[
        "non_existent_dir1/non_existent_file1.rb",
        "non_existent_file0.rb"
    ])
    .is_empty());
}

#[test]
fn ignores_paths_to_files_that_do_not_match_the_ruby_extension() {
    assert!(paths(&["file_with_no_extension", "file_with_different_extension.py"]).is_empty());
}

#[test]
fn can_deal_with_no_paths() {
    assert!(paths(&[]).is_empty());
}

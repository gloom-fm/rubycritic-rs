//! `test/lib/rubycritic/analysers/helpers/methods_counter_test.rb` and
//! `modules_locator_test.rb`.

mod analysers_common;

use analysers_common::project_path;
use rubycritic_core::analysers::helpers::{methods_counter, modules_locator};

/// The Ruby versions that pick the parser gem (3.3.0) and Prism's
/// translation (the others).
const RUBY_VERSIONS: [&str; 3] = ["3.3.0", "3.4.1", "latest"];

fn count_methods(sample: &str, ruby_version: &str) -> i64 {
    methods_counter::count(project_path().join(sample).to_str().unwrap(), ruby_version).unwrap()
}

#[test]
fn counts_the_methods_of_a_file_with_ruby_code() {
    for ruby_version in RUBY_VERSIONS {
        assert_eq!(
            count_methods("test/samples/methods_count.rb", ruby_version),
            2,
            "Ruby {ruby_version}"
        );
    }
}

#[test]
fn counts_no_methods_in_an_empty_file() {
    for ruby_version in RUBY_VERSIONS {
        assert_eq!(
            count_methods("test/samples/empty.rb", ruby_version),
            0,
            "Ruby {ruby_version}"
        );
    }
}

#[test]
fn counts_no_methods_in_a_file_without_methods() {
    for ruby_version in RUBY_VERSIONS {
        assert_eq!(
            count_methods("test/samples/no_methods.rb", ruby_version),
            0,
            "Ruby {ruby_version}"
        );
    }
}

#[test]
fn names_an_empty_file_after_the_file_titleized() {
    assert_eq!(
        modules_locator::first_name("test/samples/empty.rb"),
        "Empty"
    );
}

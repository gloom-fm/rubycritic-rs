//! Port of `test/lib/rubycritic/version_test.rb`.

#[test]
fn version_is_defined() {
    assert!(!rubycritic_core::VERSION.is_empty());
}

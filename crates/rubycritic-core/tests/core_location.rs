//! Port of `test/lib/rubycritic/core/location_test.rb`.

use rubycritic_core::core::Location;

#[test]
fn has_a_pathname() {
    let location = Location::with_line_text("./foo.rb", "42");
    assert_eq!(location.pathname, "./foo.rb");
}

#[test]
fn has_a_line_number() {
    let location = Location::with_line_text("./foo.rb", "42");
    assert_eq!(location.line, 42);
}

#[test]
fn has_a_file_name() {
    let location = Location::with_line_text("./foo.rb", "42");
    assert_eq!(location.file_name(), "foo");
}

#[test]
fn is_comparable() {
    assert_eq!(Location::new("./foo", 42), Location::new("./foo", 42));
}

#[test]
fn is_sortable() {
    let location1 = Location::new("./foo", 42);
    let location2 = Location::new("./bar", 23);
    let location3 = Location::new("./bar", 16);
    let mut locations = vec![location1.clone(), location2.clone(), location3.clone()];
    locations.sort();
    assert_eq!(locations, [location3, location2, location1]);
}

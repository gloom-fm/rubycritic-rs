//! Port of `test/lib/rubycritic/core/smell_test.rb`.

use rubycritic_core::core::{Analyser, Location, Smell, SmellStatus};

/// `Smell.new(attributes)`: the Rust `Smell` has no defaults, so the
/// attributes a test does not give are empty.
fn smell(smell_type: &str, analyser: Analyser) -> Smell {
    Smell {
        context: String::new(),
        cost: 0,
        locations: Vec::new(),
        message: String::new(),
        score: None,
        status: SmellStatus::New,
        smell_type: smell_type.to_string(),
        analyser,
    }
}

#[test]
fn has_attribute_readers() {
    let locations = vec![Location::with_line_text("./foo", "42")];
    let smell = Smell {
        locations: locations.clone(),
        context: "#bar".to_string(),
        message: "This smells".to_string(),
        score: Some(0),
        ..smell("complexity", Analyser::Flog)
    };
    assert_eq!(smell.context, "#bar");
    assert_eq!(smell.locations, locations);
    assert_eq!(smell.message, "This smells");
    assert_eq!(smell.score, Some(0));
    assert_eq!(smell.smell_type, "complexity");
}

#[test]
fn is_at_a_location_it_has() {
    let location = Location::with_line_text("./foo", "42");
    let smell = Smell {
        locations: vec![location.clone()],
        ..smell("", Analyser::Reek)
    };
    assert!(smell.at_location(&location));
}

#[test]
fn has_multiple_locations_when_it_has_more_than_one() {
    let smell = Smell {
        locations: vec![
            Location::with_line_text("./foo", "42"),
            Location::with_line_text("./foo", "23"),
        ],
        ..smell("", Analyser::Reek)
    };
    assert!(smell.multiple_locations());
}

#[test]
fn smells_with_the_same_base_attributes_are_equal() {
    let attributes = Smell {
        context: "#bar".to_string(),
        message: "This smells".to_string(),
        score: Some(0),
        ..smell("complexity", Analyser::Flog)
    };
    let smell1 = attributes.clone();
    let smell2 = Smell {
        cost: 5,
        locations: vec![Location::new("./foo", 1)],
        status: SmellStatus::Old,
        ..attributes
    };
    assert_eq!(smell1, smell2);
}

#[test]
fn doc_url_handles_one_word_type_names_for_reek_smells() {
    assert_eq!(
        smell("Complexity", Analyser::Reek).doc_url(),
        "https://github.com/troessner/reek/blob/master/docs/Complexity.md"
    );
}

#[test]
fn doc_url_handles_multiple_word_type_names_for_reek_smells() {
    assert_eq!(
        smell("TooManyStatements", Analyser::Reek).doc_url(),
        "https://github.com/troessner/reek/blob/master/docs/Too-Many-Statements.md"
    );
}

#[test]
fn doc_url_handles_flay_smells() {
    assert_eq!(
        smell("DuplicateCode", Analyser::Flay).doc_url(),
        "http://docs.seattlerb.org/flay/"
    );
}

#[test]
fn doc_url_handles_flog_smells() {
    assert_eq!(
        smell("VeryHighComplexity", Analyser::Flog).doc_url(),
        "http://docs.seattlerb.org/flog/"
    );
}

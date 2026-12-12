//! Port of `test/lib/rubycritic/smells_status_setter_test.rb`.

use rubycritic_core::core::{Analyser, Smell, SmellStatus};
use rubycritic_core::smells_status_setter;

/// `Smell.new(context: '#bar')`, whose status defaults to `:new`.
fn smell() -> Smell {
    Smell {
        context: "#bar".to_string(),
        cost: 0,
        locations: Vec::new(),
        message: String::new(),
        score: None,
        status: SmellStatus::New,
        smell_type: String::new(),
        analyser: Analyser::Reek,
    }
}

#[test]
fn marks_old_smells() {
    let smells_before = vec![smell()];
    let mut smell = smell();
    smells_status_setter::set(&smells_before, &mut [&mut smell]);
    assert_eq!(smell.status, SmellStatus::Old);
}

#[test]
fn marks_new_smells() {
    let mut smell = Smell {
        status: SmellStatus::Old,
        ..smell()
    };
    smells_status_setter::set(&[], &mut [&mut smell]);
    assert_eq!(smell.status, SmellStatus::New);
}

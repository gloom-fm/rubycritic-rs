//! Port of `test/lib/rubycritic/core/smells_array_test.rb`.

use std::collections::HashSet;

use rubycritic_core::core::{Analyser, Smell, SmellStatus};

fn smell(context: &str) -> Smell {
    Smell {
        context: context.to_string(),
        cost: 0,
        locations: Vec::new(),
        message: String::new(),
        score: None,
        status: SmellStatus::New,
        smell_type: String::new(),
        analyser: Analyser::Reek,
    }
}

/// `Array#&`: the elements of `a` that are in `b`, without duplicates,
/// compared by `hash` and `eql?`.
fn intersection(a: &[Smell], b: &[Smell]) -> Vec<Smell> {
    let b: HashSet<&Smell> = b.iter().collect();
    let mut seen = HashSet::new();
    a.iter()
        .filter(|smell| b.contains(smell) && seen.insert(*smell))
        .cloned()
        .collect()
}

/// `Array#|`: the elements of `a` then `b`, without duplicates, compared
/// by `hash` and `eql?`.
fn union(a: &[Smell], b: &[Smell]) -> Vec<Smell> {
    let mut seen = HashSet::new();
    a.iter()
        .chain(b)
        .filter(|smell| seen.insert(*smell))
        .cloned()
        .collect()
}

#[test]
fn implements_set_intersection() {
    let (smell1, smell2, smell3) = (smell("#bar"), smell("#bar"), smell("#foo"));
    assert_eq!(intersection(&[smell1.clone(), smell3], &[smell2]), [smell1]);
}

#[test]
fn implements_set_union() {
    let (smell1, smell2, smell3) = (smell("#bar"), smell("#bar"), smell("#foo"));
    assert_eq!(
        union(&[smell1.clone(), smell3.clone()], &[smell2]),
        [smell1, smell3]
    );
}

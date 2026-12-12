//! `SmellsStatusSetter`: marks the smells that were in the previous run.

use std::collections::HashSet;

use crate::core::{Smell, SmellStatus};

/// `SmellsStatusSetter.set(smells_before, smells_now)`. As with Ruby's
/// `smells_now & smells_before`, only the first of several equal smells in
/// `smells_now` becomes `old`; the smells not in `smells_before` become
/// `new`.
pub fn set(smells_before: &[Smell], smells_now: &mut [&mut Smell]) {
    let before: HashSet<&Smell> = smells_before.iter().collect();
    let mut marked_old: HashSet<Smell> = HashSet::new();
    for smell in smells_now.iter_mut() {
        if before.contains(&**smell) {
            if marked_old.insert((**smell).clone()) {
                smell.status = SmellStatus::Old;
            }
        } else {
            smell.status = SmellStatus::New;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::Analyser;

    fn smell(context: &str, status: SmellStatus) -> Smell {
        Smell {
            context: context.to_string(),
            cost: 0,
            locations: Vec::new(),
            message: "has a flog score of 30".to_string(),
            score: Some(30),
            status,
            smell_type: "HighComplexity".to_string(),
            analyser: Analyser::Flog,
        }
    }

    #[test]
    fn only_the_first_equal_smell_becomes_old() {
        let before = vec![smell("A#a", SmellStatus::New)];
        let (mut first, mut second, mut other) = (
            smell("A#a", SmellStatus::New),
            smell("A#a", SmellStatus::New),
            smell("B#b", SmellStatus::Old),
        );
        set(&before, &mut [&mut first, &mut second, &mut other]);
        assert_eq!(first.status, SmellStatus::Old);
        assert_eq!(second.status, SmellStatus::New);
        assert_eq!(other.status, SmellStatus::New);
    }
}

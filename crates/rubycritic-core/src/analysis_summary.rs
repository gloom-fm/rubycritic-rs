//! `AnalysisSummary`: files, churn and smells for each rating.

use crate::core::{AnalysedModulesCollection, Rating};

/// One rating's totals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RatingSummary {
    pub files: usize,
    pub churns: i64,
    pub smells: usize,
}

/// `AnalysisSummary.generate(analysed_modules)`: each rating from A to F
/// with its totals.
pub fn generate(analysed_modules: &AnalysedModulesCollection) -> Vec<(Rating, RatingSummary)> {
    Rating::ALL
        .iter()
        .map(|&rating| {
            let modules = analysed_modules.for_rating(rating);
            let summary = RatingSummary {
                files: modules.len(),
                churns: modules.iter().map(|module| module.churn).sum(),
                smells: modules.iter().map(|module| module.smells.len()).sum(),
            };
            (rating, summary)
        })
        .collect()
}

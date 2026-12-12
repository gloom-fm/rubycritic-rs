//! Port of `test/lib/rubycritic/analysis_summary_test.rb`.

use rubycritic_core::analysis_summary::{self, RatingSummary};
use rubycritic_core::core::{
    AnalysedModule, AnalysedModulesCollection, Analyser, Rating, Smell, SmellStatus,
};

/// A module with the rating and churn given, and as many smells as
/// `smells_count`. Ruby stubs `rating`; here the complexity gives a cost
/// in the rating's range and the smells cost nothing.
fn analysed_module(rating: Rating, churn: i64, smells_count: usize) -> AnalysedModule {
    let cost = match rating {
        Rating::A => 1.0,
        Rating::B => 3.0,
        _ => unreachable!("the test uses A and B"),
    };
    let smell = Smell {
        context: String::new(),
        cost: 0,
        locations: Vec::new(),
        message: String::new(),
        score: None,
        status: SmellStatus::New,
        smell_type: String::new(),
        analyser: Analyser::Reek,
    };
    let analysed_module = AnalysedModule {
        churn,
        smells: vec![smell; smells_count],
        complexity: cost * rubycritic_core::core::COMPLEXITY_FACTOR,
        ..AnalysedModule::new("foo.rb")
    };
    assert_eq!(analysed_module.rating(), rating);
    analysed_module
}

#[test]
fn computes_the_summary_for_each_rating() {
    let analysed_modules = AnalysedModulesCollection {
        modules: vec![
            analysed_module(Rating::A, 2, 3),
            analysed_module(Rating::A, 3, 1),
            analysed_module(Rating::A, 4, 2),
            analysed_module(Rating::B, 5, 2),
        ],
    };
    let none = RatingSummary {
        files: 0,
        churns: 0,
        smells: 0,
    };
    assert_eq!(
        analysis_summary::generate(&analysed_modules),
        [
            (
                Rating::A,
                RatingSummary {
                    files: 3,
                    churns: 9,
                    smells: 6
                }
            ),
            (
                Rating::B,
                RatingSummary {
                    files: 1,
                    churns: 5,
                    smells: 2
                }
            ),
            (Rating::C, none),
            (Rating::D, none),
            (Rating::F, none),
        ]
    );
}

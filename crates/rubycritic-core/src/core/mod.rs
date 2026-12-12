//! `lib/rubycritic/core`: the analysed modules, their smells and ratings.

mod analysed_module;
mod analysed_modules_collection;
mod location;
mod rating;
mod smell;

pub use analysed_module::{AnalysedModule, ComplexityPerMethod, COMPLEXITY_FACTOR};
pub use analysed_modules_collection::{
    AnalysedModulesCollection, COST_LIMIT, MAX_SCORE, ZERO_SCORE_COST,
};
pub use location::{pathname_cmp, Location};
pub use rating::Rating;
pub use smell::{Analyser, Smell, SmellStatus, FLAY_DOCS_URL, FLOG_DOCS_URL};

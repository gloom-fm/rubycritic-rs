use super::{AnalysedModule, Rating};
use crate::ruby_float;
use crate::ruby_json::Json;
use crate::source_locator::SourceLocator;

/// `COST_LIMIT`: no module adds more than this to the average cost, so a
/// few very bad modules do not decide the score.
pub const COST_LIMIT: f64 = 32.0;
/// `MAX_SCORE`: the score of a project without cost.
pub const MAX_SCORE: f64 = 100.0;
/// `ZERO_SCORE_COST`: the average cost from which the score is 0, where
/// the worst rating (F) starts.
pub const ZERO_SCORE_COST: f64 = 16.0;
/// `COST_MULTIPLIER`.
const COST_MULTIPLIER: f64 = MAX_SCORE / ZERO_SCORE_COST;

/// `AnalysedModulesCollection`: the modules of the files `SourceLocator`
/// finds, in its order.
#[derive(Clone, Debug, Default)]
pub struct AnalysedModulesCollection {
    pub modules: Vec<AnalysedModule>,
}

impl AnalysedModulesCollection {
    /// `AnalysedModulesCollection.new(paths)`: a new module for each file.
    pub fn new(source_locator: &SourceLocator) -> Self {
        AnalysedModulesCollection {
            modules: source_locator
                .pathnames()
                .iter()
                .map(AnalysedModule::new)
                .collect(),
        }
    }

    /// `AnalysedModulesCollection.new(paths, modules)`: for each file, a
    /// copy of the module in `modules` with the same pathname, without its
    /// coverage. Panics when a file has no module, where Ruby raises
    /// `NoMethodError` on nil.
    pub fn from_modules(source_locator: &SourceLocator, modules: &[AnalysedModule]) -> Self {
        let modules = source_locator
            .pathnames()
            .iter()
            .map(|pathname| {
                let module = modules
                    .iter()
                    .find(|module| &module.pathname == pathname)
                    .unwrap_or_else(|| panic!("no analysed module for {pathname}"));
                AnalysedModule {
                    coverage: 0.0,
                    ..module.clone()
                }
            })
            .collect();
        AnalysedModulesCollection { modules }
    }

    pub fn iter(&self) -> std::slice::Iter<'_, AnalysedModule> {
        self.modules.iter()
    }

    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, AnalysedModule> {
        self.modules.iter_mut()
    }

    /// `where(module_paths)`: the modules whose path is in `module_paths`.
    pub fn where_paths(&self, module_paths: &[String]) -> Vec<&AnalysedModule> {
        self.modules
            .iter()
            .filter(|module| module_paths.iter().any(|path| path == module.path()))
            .collect()
    }

    /// `find(module_path)`.
    pub fn find(&self, module_path: &str) -> Option<&AnalysedModule> {
        self.modules
            .iter()
            .find(|module| module.pathname == module_path)
    }

    /// `to_json`.
    pub fn to_json(&self) -> Json {
        Json::Array(self.modules.iter().map(AnalysedModule::to_json).collect())
    }

    /// `score`: from 0 (worst) to 100, from the average cost of the
    /// modules, each limited to [`COST_LIMIT`].
    pub fn score(&self) -> f64 {
        if self.modules.is_empty() {
            return 0.0;
        }
        ruby_float::round(MAX_SCORE - self.average_limited_cost() * COST_MULTIPLIER, 2)
    }

    /// `for_rating(rating)`.
    pub fn for_rating(&self, rating: Rating) -> Vec<&AnalysedModule> {
        self.modules
            .iter()
            .filter(|module| module.rating() == rating)
            .collect()
    }

    fn average_limited_cost(&self) -> f64 {
        self.average_cost().min(ZERO_SCORE_COST)
    }

    fn average_cost(&self) -> f64 {
        let total = ruby_float::sum(
            self.modules
                .iter()
                .map(|module| module.cost().min(COST_LIMIT)),
        );
        total / self.modules.len() as f64
    }
}

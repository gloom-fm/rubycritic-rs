use std::cmp::Ordering;
use std::io;

use super::{Location, Rating, Smell};
use crate::ruby_file::{basename, dirname};
use crate::ruby_float;
use crate::ruby_json::Json;

/// `AnalysedModule::COMPLEXITY_FACTOR`: complexity is divided by this when
/// it is added to the cost.
pub const COMPLEXITY_FACTOR: f64 = 25.0;

/// `AnalysedModule`: one analysed file and what the analysers found.
#[derive(Clone, Debug)]
pub struct AnalysedModule {
    /// `pathname`: the file's path, cleaned (see `SourceLocator`).
    pub pathname: String,
    /// The module name `Analyser::Attributes` sets.
    pub name: String,
    pub smells: Vec<Smell>,
    /// Number of commits that changed the file.
    pub churn: i64,
    /// Date of the last commit, as the version control system prints it.
    pub committed_at: Option<String>,
    pub complexity: f64,
    /// Total mass of the file's duplicated code.
    pub duplication: i64,
    pub methods_count: i64,
    /// Percentage of lines covered by the test suite.
    pub coverage: f64,
}

/// `complexity_per_method`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ComplexityPerMethod {
    /// `'N/A'`: the file has no methods.
    NotApplicable,
    Value(f64),
}

impl ComplexityPerMethod {
    /// `to_s`.
    pub fn to_s(self) -> String {
        match self {
            ComplexityPerMethod::NotApplicable => "N/A".to_string(),
            ComplexityPerMethod::Value(value) => ruby_float::float_to_s(value),
        }
    }
}

impl AnalysedModule {
    /// `AnalysedModule.new(pathname: pathname)`, with Virtus's defaults.
    pub fn new(pathname: impl Into<String>) -> Self {
        AnalysedModule {
            pathname: pathname.into(),
            name: String::new(),
            smells: Vec::new(),
            churn: 0,
            committed_at: None,
            complexity: f64::INFINITY,
            duplication: 0,
            methods_count: 0,
            coverage: 0.0,
        }
    }

    /// `path`.
    pub fn path(&self) -> &str {
        &self.pathname
    }

    /// `file_location`: the directory, as `Pathname#dirname` gives it.
    pub fn file_location(&self) -> String {
        dirname(&self.pathname)
    }

    /// `file_name`: the basename.
    pub fn file_name(&self) -> &str {
        basename(&self.pathname)
    }

    /// `line_count`: the lines `File.read(path).each_line` yields.
    pub fn line_count(&self) -> io::Result<usize> {
        let text = std::fs::read(&self.pathname)?;
        let newlines = text.iter().filter(|byte| **byte == b'\n').count();
        Ok(newlines + usize::from(text.last().is_some_and(|byte| *byte != b'\n')))
    }

    /// `cost`: the smells' costs plus the complexity divided by
    /// [`COMPLEXITY_FACTOR`].
    pub fn cost(&self) -> f64 {
        ruby_float::sum(self.smells.iter().map(|smell| smell.cost as f64))
            + self.complexity / COMPLEXITY_FACTOR
    }

    /// `coverage_rating`.
    pub fn coverage_rating(&self) -> Rating {
        Rating::from_cost(100.0 - self.coverage)
    }

    /// `rating`.
    pub fn rating(&self) -> Rating {
        Rating::from_cost(self.cost())
    }

    /// `complexity_per_method`.
    pub fn complexity_per_method(&self) -> ComplexityPerMethod {
        if self.methods_count == 0 {
            ComplexityPerMethod::NotApplicable
        } else {
            ComplexityPerMethod::Value(ruby_float::round(
                self.complexity / self.methods_count as f64,
                1,
            ))
        }
    }

    /// `smells_count`.
    pub fn smells_count(&self) -> usize {
        self.smells.len()
    }

    /// `smells_at_location(location)`.
    pub fn smells_at_location(&self, location: &Location) -> Vec<&Smell> {
        self.smells
            .iter()
            .filter(|smell| smell.at_location(location))
            .collect()
    }

    /// `<=>`: by rating letter, then name.
    pub fn cmp_by_rating(&self, other: &Self) -> Ordering {
        self.rating()
            .cmp(&other.rating())
            .then_with(|| self.name.cmp(&other.name))
    }

    /// `to_h`, as JSON.
    pub fn to_json(&self) -> Json {
        Json::Object(vec![
            ("name".to_string(), Json::from(self.name.as_str())),
            ("path".to_string(), Json::from(self.path())),
            (
                "smells".to_string(),
                Json::Array(self.smells.iter().map(Smell::to_json).collect()),
            ),
            ("churn".to_string(), Json::Integer(self.churn)),
            (
                "committed_at".to_string(),
                Json::from(self.committed_at.clone()),
            ),
            ("complexity".to_string(), Json::Float(self.complexity)),
            ("duplication".to_string(), Json::Integer(self.duplication)),
            (
                "methods_count".to_string(),
                Json::Integer(self.methods_count),
            ),
            ("cost".to_string(), Json::Float(self.cost())),
            ("rating".to_string(), Json::from(self.rating().letter())),
        ])
    }
}

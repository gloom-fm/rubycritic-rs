//! `Analyser::FlogSmells`: methods with a high Flog score.

use super::helpers::flog::Flog;
use super::{end_progress, print_progress};
use crate::configuration::Configuration;
use crate::core::{
    AnalysedModule, AnalysedModulesCollection, Analyser, Location, Smell, SmellStatus,
};
use crate::error::{Error, Result};
use crate::ruby_float::round_to_integer;

pub struct FlogSmells {
    flog: Flog,
}

impl FlogSmells {
    pub fn new(configuration: &Configuration) -> Result<Self> {
        Ok(FlogSmells {
            flog: Flog::new(configuration)?,
        })
    }

    pub fn run(&mut self, analysed_modules: &mut AnalysedModulesCollection) -> Result<()> {
        for analysed_module in analysed_modules.iter_mut() {
            self.add_smells_to(analysed_module)?;
            print_progress();
        }
        end_progress();
        Ok(())
    }

    fn add_smells_to(&mut self, analysed_module: &mut AnalysedModule) -> Result<()> {
        self.flog.reset();
        self.flog.flog(analysed_module.path())?;
        analysed_module.smells.extend(smells(&self.flog)?);
        Ok(())
    }
}

/// A smell for each method whose rounded score reaches the high threshold,
/// from the files `flog` has scored.
pub(crate) fn smells(flog: &Flog) -> Result<Vec<Smell>> {
    let mut smells = Vec::new();
    for (class_method, original_score) in flog.each_by_score() {
        let score = round_to_integer(original_score);
        if score >= flog.high_score() {
            smells.push(create_smell(flog, class_method, score)?);
        }
    }
    Ok(smells)
}

fn create_smell(flog: &Flog, context: &str, score: i64) -> Result<Smell> {
    Ok(Smell {
        context: context.to_string(),
        cost: 0,
        locations: smell_locations(flog, context)?,
        message: format!("has a flog score of {score}"),
        score: Some(score),
        status: SmellStatus::New,
        smell_type: smell_type(score, flog.very_high_score()).to_string(),
        analyser: Analyser::Flog,
    })
}

/// The method's location, `"file:line"`, split on `:`.
fn smell_locations(flog: &Flog, context: &str) -> Result<Vec<Location>> {
    let Some(line) = flog.method_locations().get(context) else {
        return Err(Error::exception(
            "NoMethodError",
            "undefined method 'split' for nil",
        ));
    };
    let mut fields: Vec<&str> = line.split(':').collect();
    while fields.last() == Some(&"") {
        fields.pop();
    }
    let file_path = fields.first().copied().unwrap_or_default();
    let file_line = fields.get(1).copied().unwrap_or_default();
    Ok(vec![Location::with_line_text(file_path, file_line)])
}

/// `type(score)`.
fn smell_type(score: i64, very_high: i64) -> &'static str {
    if score >= very_high {
        "VeryHighComplexity"
    } else {
        "HighComplexity"
    }
}

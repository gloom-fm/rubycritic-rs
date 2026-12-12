//! `Analyser::Complexity`: each file's total Flog score.

use super::helpers::flog::Flog;
use super::{end_progress, print_progress};
use crate::configuration::Configuration;
use crate::core::AnalysedModulesCollection;
use crate::error::Result;
use crate::ruby_float::round;

pub struct Complexity {
    flog: Flog,
}

impl Complexity {
    pub fn new(configuration: &Configuration) -> Result<Self> {
        Ok(Complexity {
            flog: Flog::new(configuration)?,
        })
    }

    pub fn run(&mut self, analysed_modules: &mut AnalysedModulesCollection) -> Result<()> {
        for analysed_module in analysed_modules.iter_mut() {
            self.flog.reset();
            self.flog.flog(analysed_module.path())?;
            analysed_module.complexity = round(self.flog.total_score(), 2);
            print_progress();
        }
        end_progress();
        Ok(())
    }
}

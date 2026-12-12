//! One file analysed from source in memory, such as an editor's unsaved
//! buffer: the Flog and Reek smells and the complexity come from the
//! source, and the Flay smells and duplication are given (Flay compares
//! files with each other, so they come from a run across files, see
//! `workspace_flay`). The result is an `AnalysedModule` with `smells`,
//! `complexity` and `duplication` set, so `cost` and
//! `rating` are those `analysers::run` would give for the same source.
//!
//! Nothing here prints: no progress dots, no `running <name>`, no Flog
//! warnings.

use crate::analysers::helpers::flog::Flog;
use crate::analysers::helpers::reek::ReekConfiguration;
use crate::analysers::{flog_smells, reek_smells};
use crate::configuration::Configuration;
use crate::core::{AnalysedModule, Smell};
use crate::disabled_smells::{drop_disabled_smells, file_excluded};
use crate::error::Result;
use crate::ruby_float::round;
use crate::smell_settings::SmellSettings;
use crate::workspace_flay::FlayResult;

/// Flog and `Reek.configuration`, loaded once (with their engines
/// checked) for every source analysed after, and the smells
/// `.rubycritic.yml` turns off.
pub struct BufferAnalyser {
    flog: Flog,
    reek_configuration: ReekConfiguration,
    smell_settings: SmellSettings,
}

impl BufferAnalyser {
    /// Loads `.reek.yml` and `.rubycritic.yml`'s Reek options, as
    /// `ReekConfiguration::load` does.
    pub fn new(configuration: &Configuration) -> Result<Self> {
        Ok(BufferAnalyser {
            flog: Flog::new(configuration)?,
            reek_configuration: ReekConfiguration::load(&configuration.smell_settings)?,
            smell_settings: configuration.smell_settings.clone(),
        })
    }

    /// The module at `path` with `source` as its text. `path` is the path
    /// `SourceLocator` gives the file, so the smells' locations match the
    /// CLI's. The smells are in the order `analysers::run` adds them: Flay,
    /// Flog, then Reek (none when Reek's configuration excludes `path`),
    /// without the smells `.rubycritic.yml` or the `# rubycritic:disable`
    /// comments in `source` turn off.
    ///
    /// Returns `None` when Prism reports a parse error, or when
    /// `AllSmells: Exclude` lists `path`, as `analysers::run` gives such a
    /// file no module.
    pub fn analyse(
        &mut self,
        path: &str,
        source: &[u8],
        flay_result: FlayResult,
    ) -> Result<Option<AnalysedModule>> {
        if file_excluded(&self.smell_settings, path) {
            return Ok(None);
        }
        self.flog.reset();
        if !self.flog.flog_source(path, source)? {
            return Ok(None);
        }
        let Some(reek_smells) = self.reek_smells(path, source)? else {
            return Ok(None);
        };

        let mut analysed_module = AnalysedModule::new(path);
        analysed_module.smells = flay_result.smells;
        analysed_module
            .smells
            .extend(flog_smells::smells(&self.flog)?);
        analysed_module.smells.extend(reek_smells);
        drop_disabled_smells(&mut analysed_module, source, &self.smell_settings)?;
        analysed_module.complexity = round(self.flog.total_score(), 2);
        analysed_module.duplication = flay_result.duplication;
        Ok(Some(analysed_module))
    }

    /// Reek's smells, or `None` when the source does not parse.
    fn reek_smells(&self, path: &str, source: &[u8]) -> Result<Option<Vec<Smell>>> {
        if self.reek_configuration.path_excluded(path) {
            return Ok(Some(Vec::new()));
        }
        let smells = self.reek_configuration.smells_in_source(path, source)?;
        Ok(smells.map(|smells| smells.iter().map(reek_smells::create_smell).collect()))
    }
}

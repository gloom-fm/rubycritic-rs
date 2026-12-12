//! `Analyser`: what each analyser adds to the analysed modules, and
//! `AnalysersRunner`.

pub mod attributes;
pub mod churn;
pub mod complexity;
pub mod coverage;
pub mod flay_smells;
pub mod flog_smells;
pub mod helpers;
pub mod reek_smells;
pub mod simple_cov;

use std::io::Write;

use crate::colorize::green;
use crate::configuration::Configuration;
use crate::core::AnalysedModulesCollection;
use crate::disabled_smells::{drop_disabled_smells_in_file, file_excluded};
use crate::error::{Error, Result};
use crate::smell_settings::SmellSettings;
use crate::source_locator::{SourceLocator, SourceLocatorOptions};

/// `AnalysersRunner.new(paths).run`: each analyser is created (some do
/// their work then), announced with `running <name>`, then run. The files
/// `AllSmells: Exclude` lists get no module, and the smells
/// `.rubycritic.yml` or the files' `# rubycritic:disable` comments turn off
/// are dropped after the Reek smells are added.
pub fn run(
    paths: &[String],
    configuration: &mut Configuration,
) -> Result<AnalysedModulesCollection> {
    let source_locator = source_locator_without_excluded_files(
        paths,
        &source_locator_options(configuration),
        &configuration.smell_settings,
    )?;
    let mut analysed_modules = AnalysedModulesCollection::new(&source_locator);

    let flay_smells = flay_smells::FlaySmells::new(&analysed_modules, configuration)?;
    announce("flay smells");
    flay_smells.run(&mut analysed_modules);

    let mut flog_smells = flog_smells::FlogSmells::new(configuration)?;
    announce("flog smells");
    flog_smells.run(&mut analysed_modules)?;

    let reek_smells = reek_smells::ReekSmells::new(&analysed_modules, configuration)?;
    announce("reek smells");
    reek_smells.run(&mut analysed_modules)?;

    for analysed_module in analysed_modules.iter_mut() {
        drop_disabled_smells_in_file(analysed_module, &configuration.smell_settings)?;
    }

    let mut complexity = complexity::Complexity::new(configuration)?;
    announce("complexity");
    complexity.run(&mut analysed_modules)?;

    announce("attributes");
    attributes::run(&mut analysed_modules, &configuration.ruby_version)?;

    announce("churn");
    churn::run(&mut analysed_modules, configuration)?;

    let coverage = coverage::Coverage::new(configuration)?;
    announce("simple_cov");
    coverage.run(&mut analysed_modules)?;

    Ok(analysed_modules)
}

/// The settings `SourceLocator` reads from `Config`.
pub fn source_locator_options(configuration: &Configuration) -> SourceLocatorOptions {
    SourceLocatorOptions {
        ruby_extensions: configuration.ruby_extensions.clone(),
        deduplicate_symlinks: configuration.deduplicate_symlinks,
    }
}

/// `SourceLocator.new(paths)`.
pub fn source_locator(paths: &[String], options: &SourceLocatorOptions) -> Result<SourceLocator> {
    SourceLocator::new(paths, options)
        .map_err(|error| Error::io(&error, "rb_sysopen", &paths.join(", ")))
}

/// `SourceLocator.new(paths)`, without the files `AllSmells: Exclude` in
/// `.rubycritic.yml` takes out of the analysis.
pub fn source_locator_without_excluded_files(
    paths: &[String],
    options: &SourceLocatorOptions,
    smell_settings: &SmellSettings,
) -> Result<SourceLocator> {
    let mut source_locator = source_locator(paths, options)?;
    source_locator.retain(|path| !file_excluded(smell_settings, path));
    Ok(source_locator)
}

/// `puts "running #{analyser}"`.
fn announce(name: &str) {
    println!("running {name}");
}

/// `print green '.'`, after each module (or each Flay hash).
pub(crate) fn print_progress() {
    print!("{}", green("."));
}

/// `puts ''`, after the last module.
pub(crate) fn end_progress() {
    println!();
    std::io::stdout().flush().ok();
}

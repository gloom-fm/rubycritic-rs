//! The engine settings in `.rubycritic.yml` changing what the analysers
//! find: `Flay: Mass`, `Flog: Score` and the `Reek/<Detector>` options
//! (`docs/engine-settings.md`). The Flay and Flog tests run from the
//! project directory on its samples; the Reek ones from a temporary
//! directory, so no `.reek.yml` is loaded and the settings are the only
//! ones the detector sees.

mod analysers_common;

use analysers_common::{lock_process_state, project_path, TempDir, WorkingDirectory};
use rubycritic_core::analysers::flay_smells::FlaySmells;
use rubycritic_core::analysers::flog_smells::FlogSmells;
use rubycritic_core::analysers::reek_smells::ReekSmells;
use rubycritic_core::cli::options;
use rubycritic_core::configuration::Configuration;
use rubycritic_core::core::{AnalysedModule, AnalysedModulesCollection, Analyser, Smell};
use rubycritic_core::disabled_smells;

/// The settings as the text of a `.rubycritic.yml` in a temporary file.
fn configuration_from(smell_keys: &str) -> Result<Configuration, rubycritic_core::error::Error> {
    let directory = TempDir::new("engine-settings");
    let filename = directory.path.join(".rubycritic.yml");
    // An empty file would be `false`, which has no `dig`.
    std::fs::write(
        &filename,
        if smell_keys.is_empty() {
            "no_browser: true\n".to_string()
        } else {
            smell_keys.to_string()
        },
    )
    .unwrap();
    let parsed = options::parse(Vec::new(), false, &filename)?;
    Configuration::set(&parsed, &project_path())
}

fn configuration_with(smell_keys: &str) -> Configuration {
    configuration_from(smell_keys).unwrap()
}

/// `FlogSmells.new([smelly]).run` with the settings.
fn flog_smells(smell_keys: &str) -> Vec<Smell> {
    let _lock = lock_process_state();
    let _working_directory = WorkingDirectory::change_to(&project_path());
    let configuration = configuration_with(smell_keys);
    let mut analysed_modules = AnalysedModulesCollection {
        modules: vec![AnalysedModule::new("test/samples/flog/smelly.rb")],
    };
    FlogSmells::new(&configuration)
        .unwrap()
        .run(&mut analysed_modules)
        .unwrap();
    analysed_modules.modules.remove(0).smells
}

/// `FlaySmells.new([smelly, smelly2]).run` with the settings.
fn flay_smells(smell_keys: &str) -> Vec<Smell> {
    let _lock = lock_process_state();
    let _working_directory = WorkingDirectory::change_to(&project_path());
    let configuration = configuration_with(smell_keys);
    let mut analysed_modules = AnalysedModulesCollection {
        modules: vec![
            AnalysedModule::new("test/samples/flay/smelly.rb"),
            AnalysedModule::new("test/samples/flay/smelly2.rb"),
        ],
    };
    FlaySmells::new(&analysed_modules, &configuration)
        .unwrap()
        .run(&mut analysed_modules);
    analysed_modules
        .modules
        .into_iter()
        .flat_map(|analysed_module| analysed_module.smells)
        .collect()
}

/// `ReekSmells.new([long]).run` with the settings, from a directory with
/// the file and no `.reek.yml`.
fn reek_smells(smell_keys: &str) -> Result<Vec<Smell>, rubycritic_core::error::Error> {
    let _lock = lock_process_state();
    let directory = TempDir::new("engine-settings-reek");
    let lib = directory.path.join("lib");
    std::fs::create_dir_all(&lib).unwrap();
    std::fs::write(
        lib.join("long.rb"),
        "class Long\n  def long\n    a = 1\n    b = 2\n    c = 3\n    d = 4\n    e = 5\n    f = 6\n    e + f\n  end\nend\n",
    )
    .unwrap();
    let _working_directory = WorkingDirectory::change_to(&directory.path);
    let configuration = configuration_from(smell_keys)?;
    let mut analysed_modules = AnalysedModulesCollection {
        modules: vec![AnalysedModule::new("lib/long.rb")],
    };
    ReekSmells::new(&analysed_modules, &configuration)?.run(&mut analysed_modules)?;
    // `analysers::run` drops the smells `.rubycritic.yml` turns off after
    // the analysers, which the analyser under test does not do.
    for analysed_module in analysed_modules.iter_mut() {
        disabled_smells::drop_disabled_smells_in_file(
            analysed_module,
            &configuration.smell_settings,
        )?;
    }
    Ok(analysed_modules.modules.remove(0).smells)
}

fn smells_of_type<'a>(smells: &'a [Smell], smell_type: &str) -> Vec<&'a Smell> {
    smells
        .iter()
        .filter(|smell| smell.smell_type == smell_type)
        .collect()
}

#[test]
fn a_higher_flog_score_stops_the_smell() {
    assert_eq!(smells_of_type(&flog_smells(""), "HighComplexity").len(), 1);
    assert!(smells_of_type(
        &flog_smells("Flog/HighComplexity:\n  Score: 30\n"),
        "HighComplexity"
    )
    .is_empty());
}

#[test]
fn a_flog_score_reclassifies_high_as_very_high() {
    let smells = flog_smells("Flog/VeryHighComplexity:\n  Score: 26\n");
    let very_high = smells_of_type(&smells, "VeryHighComplexity");
    assert_eq!(very_high.len(), 1);
    assert_eq!(very_high[0].message, "has a flog score of 27");
}

#[test]
fn a_flog_mass_leaves_nothing_behind() {
    assert!(
        !flay_smells("").is_empty(),
        "the sample files duplicate below mass 16"
    );
    assert!(flay_smells("Flay:\n  Mass: 1000\n").is_empty());
}

#[test]
fn a_flay_mass_at_the_duplication_keeps_it() {
    assert_eq!(
        flay_smells("Flay:\n  Mass: 16\n").len(),
        flay_smells("").len()
    );
}

#[test]
fn a_reek_max_statements_moves_the_smell() {
    let low = reek_smells("Reek/TooManyStatements:\n  MaxStatements: 3\n").unwrap();
    assert_eq!(smells_of_type(&low, "TooManyStatements").len(), 1);

    let high = reek_smells("Reek/TooManyStatements:\n  MaxStatements: 20\n").unwrap();
    assert!(smells_of_type(&high, "TooManyStatements").is_empty());
}

#[test]
fn the_default_reek_max_statements_fires() {
    let smells = reek_smells("").unwrap();
    assert_eq!(smells_of_type(&smells, "TooManyStatements").len(), 1);
}

#[test]
fn a_reek_setting_of_the_wrong_type_stops_the_run() {
    let error = reek_smells("Reek/TooManyStatements:\n  MaxStatements: 'high'\n").unwrap_err();
    assert!(
        matches!(error, rubycritic_core::error::Error::Exception { ref class, .. } if class == "ArgumentError")
    );
    assert!(format!("{error:?}").contains("must be a whole number"));
}

#[test]
fn an_excluded_file_stays_excluded_with_settings() {
    let smells =
        reek_smells("Reek:\n  Enabled: false\nReek/TooManyStatements:\n  MaxStatements: 3\n")
            .unwrap();
    assert!(
        smells.iter().all(|smell| smell.analyser != Analyser::Reek),
        "all Reek smells are off: {smells:?}"
    );
}

#[test]
fn an_ignored_reek_setting_is_rejected() {
    let error = reek_smells("Reek/TooManyStatements:\n  maxStatements: 3\n").unwrap_err();
    assert!(
        matches!(error, rubycritic_core::error::Error::Exception { ref class, .. } if class == "ArgumentError")
    );
}

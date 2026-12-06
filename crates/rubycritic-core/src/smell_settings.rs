//! The smells `.rubycritic.yml` turns off, as RuboCop turns cops off:
//!
//! ```yaml
//! AllSmells:
//!   Exclude:
//!     - "db/schema.rb"
//!
//! Flog/HighComplexity:
//!   Enabled: false
//!
//! Reek/FeatureEnvy:
//!   Exclude:
//!     - "app/serializers/**/*.rb"
//!
//! Flay:
//!   Exclude:
//!     - "spec/**/*"
//! ```
//!
//! A smell's name is `<Analyser>/<smell_type>`; the analyser's name alone
//! covers all of its smells. The Ruby RubyCritic has none of these keys.

use indexmap::IndexMap;
use reek_core::detectors::DETECTORS;
use reek_core::yaml::Value;

use crate::cli::did_you_mean;
use crate::core::Analyser;
use crate::error::{Error, Result};
use crate::ruby_file::fnmatch;

/// The key whose `Exclude` takes files out of the analysis.
pub const ALL_SMELLS: &str = "AllSmells";
/// The keys under a smell's or an analyser's name.
const ENABLED: &str = "Enabled";
const EXCLUDE: &str = "Exclude";

/// The names of [`Analyser`]s.
const ANALYSER_NAMES: [&str; 3] = ["Flay", "Flog", "Reek"];
/// The smells Flay and Flog find. Reek's are its detectors' names.
const FLAY_AND_FLOG_SMELL_NAMES: [&str; 3] = ["Flay/DuplicateCode", "Flog/HighComplexity", "Flog/VeryHighComplexity"];

/// The settings of `AllSmells` and of each smell's or analyser's name in
/// `.rubycritic.yml`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SmellSettings {
    /// `AllSmells: Exclude`.
    all_smells_exclude: Vec<String>,
    /// The settings under each smell's or analyser's name, by that name.
    smells: IndexMap<String, SmellSetting>,
}

/// The settings under one smell's or analyser's name.
#[derive(Clone, Debug, Default, PartialEq)]
struct SmellSetting {
    /// `Enabled`; `None` when the key is absent.
    enabled: Option<bool>,
    /// `Exclude`.
    exclude: Vec<String>,
}

impl SmellSettings {
    /// The settings from the keys of `.rubycritic.yml` that [`is_smell_key`]
    /// accepts; the other keys are left to `Cli::Options::File`. Raises for
    /// an unknown smell name, an unknown key under a name, or a value of the
    /// wrong type.
    pub fn parse(options: &IndexMap<String, Value>, filename: &str) -> Result<Self> {
        let mut settings = SmellSettings::default();
        for (key, value) in options.iter().filter(|(key, _)| is_smell_key(key)) {
            let section = section_hash(key, value, filename)?;
            if key == ALL_SMELLS {
                settings.all_smells_exclude = parse_all_smells(section, filename)?;
            } else {
                check_smell_name(key, filename)?;
                settings.smells.insert(key.clone(), parse_smell_setting(key, section, filename)?);
            }
        }
        Ok(settings)
    }

    /// Whether `AllSmells: Exclude` takes the file at `path`, relative to
    /// the root, out of the analysis.
    pub fn file_excluded(&self, path: &str) -> bool {
        matches_any(&self.all_smells_exclude, path)
    }

    /// Whether the settings turn off the smell `analyser` found with
    /// `smell_type` in the file at `path`, relative to the root.
    pub fn smell_disabled(&self, analyser: Analyser, smell_type: &str, path: &str) -> bool {
        let smell_name = format!("{}/{smell_type}", analyser.name());
        !self.smell_enabled(analyser.name(), &smell_name) || self.smell_excluded(analyser.name(), &smell_name, path)
    }

    /// The smell's `Enabled`, or else its analyser's, or else `true`.
    fn smell_enabled(&self, analyser_name: &str, smell_name: &str) -> bool {
        self.enabled(smell_name).or_else(|| self.enabled(analyser_name)).unwrap_or(true)
    }

    fn enabled(&self, name: &str) -> Option<bool> {
        self.smells.get(name).and_then(|setting| setting.enabled)
    }

    /// Whether the smell's `Exclude` or its analyser's matches `path`.
    fn smell_excluded(&self, analyser_name: &str, smell_name: &str, path: &str) -> bool {
        [analyser_name, smell_name]
            .into_iter()
            .filter_map(|name| self.smells.get(name))
            .any(|setting| matches_any(&setting.exclude, path))
    }
}

/// Whether `key` holds smell settings: `AllSmells`, an analyser's name, or
/// a name with a `/`.
pub fn is_smell_key(key: &str) -> bool {
    key == ALL_SMELLS || ANALYSER_NAMES.contains(&key) || key.contains('/')
}

fn section_hash<'a>(key: &str, value: &'a Value, filename: &str) -> Result<&'a IndexMap<String, Value>> {
    match value {
        Value::Hash(section) => Ok(section),
        other => Err(argument_error(format!("{key} in {filename} must be a Hash, not {}", other.inspect()))),
    }
}

/// `AllSmells` takes only `Exclude`.
fn parse_all_smells(section: &IndexMap<String, Value>, filename: &str) -> Result<Vec<String>> {
    let mut exclude = Vec::new();
    for (key, value) in section {
        match key.as_str() {
            EXCLUDE => exclude = parse_exclude(ALL_SMELLS, value, filename)?,
            other => return Err(unknown_key_error(ALL_SMELLS, other, &[EXCLUDE], filename)),
        }
    }
    Ok(exclude)
}

/// Raises unless `name` is an analyser's name or the name of a smell one
/// of them finds.
pub fn check_smell_name(name: &str, filename: &str) -> Result<()> {
    let names = smell_names();
    if names.iter().any(|known| known == name) {
        return Ok(());
    }
    let dictionary: Vec<&str> = names.iter().map(String::as_str).collect();
    let corrections = did_you_mean::correct(&dictionary, name);
    Err(argument_error(format!(
        "Unknown smell {} in {filename}{}",
        Value::Str(name.to_string()).inspect(),
        did_you_mean::message_for(&corrections)
    )))
}

/// The analysers' names, then the names of the smells they find.
fn smell_names() -> Vec<String> {
    let reek_smell_names = DETECTORS.iter().map(|detector| format!("Reek/{}", detector.smell_type));
    ANALYSER_NAMES
        .iter()
        .chain(FLAY_AND_FLOG_SMELL_NAMES.iter())
        .map(|name| name.to_string())
        .chain(reek_smell_names)
        .collect()
}

fn parse_smell_setting(name: &str, section: &IndexMap<String, Value>, filename: &str) -> Result<SmellSetting> {
    let mut setting = SmellSetting::default();
    for (key, value) in section {
        match key.as_str() {
            ENABLED => setting.enabled = Some(parse_enabled(name, value, filename)?),
            EXCLUDE => setting.exclude = parse_exclude(name, value, filename)?,
            other => return Err(unknown_key_error(name, other, &[ENABLED, EXCLUDE], filename)),
        }
    }
    Ok(setting)
}

fn parse_enabled(name: &str, value: &Value, filename: &str) -> Result<bool> {
    match value {
        Value::Bool(enabled) => Ok(*enabled),
        other => Err(argument_error(format!(
            "{name}: {ENABLED} in {filename} must be true or false, not {}",
            other.inspect()
        ))),
    }
}

/// An Array of glob Strings.
fn parse_exclude(name: &str, value: &Value, filename: &str) -> Result<Vec<String>> {
    let not_strings = || {
        argument_error(format!("{name}: {EXCLUDE} in {filename} must be an Array of Strings, not {}", value.inspect()))
    };
    let Value::Array(items) = value else {
        return Err(not_strings());
    };
    items
        .iter()
        .map(|item| match item {
            Value::Str(pattern) => Ok(pattern.clone()),
            _ => Err(not_strings()),
        })
        .collect()
}

fn unknown_key_error(name: &str, key: &str, known_keys: &[&str], filename: &str) -> Error {
    argument_error(format!(
        "Unknown key {} under {name} in {filename}; expected {}",
        Value::Str(key.to_string()).inspect(),
        known_keys.join(" or ")
    ))
}

pub(crate) fn argument_error(message: String) -> Error {
    Error::exception("ArgumentError", message)
}

/// `File.fnmatch?(pattern, path, File::FNM_PATHNAME | File::FNM_EXTGLOB)`
/// for any of `patterns`, as RuboCop matches `Exclude`.
fn matches_any(patterns: &[String], path: &str) -> bool {
    patterns.iter().any(|pattern| fnmatch(pattern, path, true, true))
}

#[cfg(test)]
mod tests {
    use reek_core::yaml;

    use super::*;

    const FILENAME: &str = "./.rubycritic.yml";

    fn parse(text: &str) -> Result<SmellSettings> {
        let Some(Value::Hash(options)) = yaml::load_with_key_text(text, false).unwrap() else {
            panic!("not a mapping: {text:?}");
        };
        SmellSettings::parse(&options, FILENAME)
    }

    fn message(result: Result<SmellSettings>) -> String {
        match result {
            Err(Error::Exception { class, message }) if class == "ArgumentError" => message,
            other => panic!("expected an ArgumentError, got {other:?}"),
        }
    }

    #[test]
    fn enabled_false_disables_the_smell_everywhere() {
        let settings = parse("Flog/HighComplexity:\n  Enabled: false\n").unwrap();
        assert!(settings.smell_disabled(Analyser::Flog, "HighComplexity", "lib/a.rb"));
        assert!(!settings.smell_disabled(Analyser::Flog, "VeryHighComplexity", "lib/a.rb"));
        assert!(!settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "lib/a.rb"));
    }

    #[test]
    fn exclude_disables_the_smell_in_matching_files() {
        let settings = parse("Reek/FeatureEnvy:\n  Exclude:\n    - \"app/{serializers,presenters}/**/*.rb\"\n").unwrap();
        assert!(settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "app/serializers/a.rb"));
        assert!(settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "app/presenters/b/c.rb"));
        assert!(!settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "app/models/a.rb"));
        assert!(!settings.smell_disabled(Analyser::Reek, "UtilityFunction", "app/serializers/a.rb"));
    }

    #[test]
    fn all_smells_exclude_excludes_files() {
        let settings = parse("AllSmells:\n  Exclude:\n    - \"db/schema.rb\"\n    - \"vendor/**/*\"\n").unwrap();
        assert!(settings.file_excluded("db/schema.rb"));
        assert!(settings.file_excluded("vendor/gems/a/lib/a.rb"));
        assert!(!settings.file_excluded("db/seeds.rb"));
        assert!(!settings.smell_disabled(Analyser::Flay, "DuplicateCode", "db/schema.rb"));
    }

    #[test]
    fn an_analyser_name_covers_its_smells() {
        let settings = parse("Flog:\n  Enabled: false\nFlay:\n  Exclude:\n    - \"spec/**/*\"\n").unwrap();
        assert!(settings.smell_disabled(Analyser::Flog, "HighComplexity", "lib/a.rb"));
        assert!(settings.smell_disabled(Analyser::Flog, "VeryHighComplexity", "lib/a.rb"));
        assert!(settings.smell_disabled(Analyser::Flay, "DuplicateCode", "spec/a_spec.rb"));
        assert!(!settings.smell_disabled(Analyser::Flay, "DuplicateCode", "lib/a.rb"));
        assert!(!settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "lib/a.rb"));
    }

    #[test]
    fn the_smell_names_enabled_wins_over_its_analysers() {
        let settings = parse("Flog:\n  Enabled: false\nFlog/VeryHighComplexity:\n  Enabled: true\n").unwrap();
        assert!(settings.smell_disabled(Analyser::Flog, "HighComplexity", "lib/a.rb"));
        assert!(!settings.smell_disabled(Analyser::Flog, "VeryHighComplexity", "lib/a.rb"));

        let settings = parse("Reek/FeatureEnvy:\n  Enabled: false\nReek:\n  Enabled: true\n").unwrap();
        assert!(settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "lib/a.rb"));
    }

    #[test]
    fn the_smells_and_its_analysers_exclude_both_apply() {
        let settings =
            parse("Reek:\n  Exclude: [\"spec/**/*\"]\nReek/FeatureEnvy:\n  Exclude: [\"app/**/*\"]\n").unwrap();
        assert!(settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "spec/a_spec.rb"));
        assert!(settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "app/a.rb"));
        assert!(!settings.smell_disabled(Analyser::Reek, "UtilityFunction", "app/a.rb"));
    }

    #[test]
    fn other_keys_are_left_alone() {
        assert_eq!(parse("paths: [lib]\nformats: [json]\nFlgo: 1\n").unwrap(), SmellSettings::default());
    }

    #[test]
    fn every_reek_detector_is_a_smell_name() {
        assert!(check_smell_name("Reek/UnusedPrivateMethod", FILENAME).is_ok());
        assert!(check_smell_name("Reek/TooManyStatements", FILENAME).is_ok());
        assert!(check_smell_name("Flay/DuplicateCode", FILENAME).is_ok());
        assert!(check_smell_name("Reek", FILENAME).is_ok());
    }

    #[test]
    fn an_unknown_smell_name_raises() {
        assert_eq!(
            message(parse("Flog/HighComplexit:\n  Enabled: false\n")),
            "Unknown smell \"Flog/HighComplexit\" in ./.rubycritic.yml\nDid you mean?  Flog/HighComplexity\n               Flog/VeryHighComplexity"
        );
        assert_eq!(
            message(parse("Flay/HighComplexity:\n  Enabled: false\n")),
            "Unknown smell \"Flay/HighComplexity\" in ./.rubycritic.yml\nDid you mean?  Flog/HighComplexity"
        );
        assert!(message(parse("Reek/BaseDetector:\n  Enabled: false\n")).starts_with("Unknown smell \"Reek/BaseDetector\""));
    }

    #[test]
    fn an_unknown_key_raises() {
        assert_eq!(
            message(parse("Flog:\n  Enable: false\n")),
            "Unknown key \"Enable\" under Flog in ./.rubycritic.yml; expected Enabled or Exclude"
        );
        assert_eq!(
            message(parse("AllSmells:\n  Enabled: false\n")),
            "Unknown key \"Enabled\" under AllSmells in ./.rubycritic.yml; expected Exclude"
        );
    }

    #[test]
    fn a_value_of_the_wrong_type_raises() {
        assert_eq!(message(parse("Flog:\n")), "Flog in ./.rubycritic.yml must be a Hash, not nil");
        assert_eq!(message(parse("AllSmells: [a]\n")), "AllSmells in ./.rubycritic.yml must be a Hash, not [\"a\"]");
        assert_eq!(
            message(parse("Flog:\n  Enabled: 'no'\n")),
            "Flog: Enabled in ./.rubycritic.yml must be true or false, not \"no\""
        );
        assert_eq!(
            message(parse("Flay:\n  Exclude: spec/**/*\n")),
            "Flay: Exclude in ./.rubycritic.yml must be an Array of Strings, not \"spec/**/*\""
        );
        assert_eq!(
            message(parse("AllSmells:\n  Exclude: [1]\n")),
            "AllSmells: Exclude in ./.rubycritic.yml must be an Array of Strings, not [1]"
        );
    }
}

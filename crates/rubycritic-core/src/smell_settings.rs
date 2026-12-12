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
//!
//! A name also takes the engine settings of the smells it covers, such as
//! `Reek/TooManyStatements: MaxStatements` (`docs/engine-settings.md`).

use indexmap::IndexMap;
use reek_core::detectors::DETECTORS;
use reek_core::examiner::Directive;
use reek_core::ruby_regexp::RubyRegexp;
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
const FLAY_AND_FLOG_SMELL_NAMES: [&str; 3] = [
    "Flay/DuplicateCode",
    "Flog/HighComplexity",
    "Flog/VeryHighComplexity",
];

/// The `HIGH_COMPLEXITY_SCORE_THRESHOLD` of a run with no `Score` set.
pub const DEFAULT_HIGH_COMPLEXITY_SCORE: i64 = 25;
/// The `VERY_HIGH_COMPLEXITY_SCORE_THRESHOLD` of a run with no `Score` set.
pub const DEFAULT_VERY_HIGH_COMPLEXITY_SCORE: i64 = 60;

/// The settings of `AllSmells` and of each smell's or analyser's name in
/// `.rubycritic.yml`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SmellSettings {
    /// `AllSmells: Exclude`.
    all_smells_exclude: Vec<String>,
    /// The settings under each smell's or analyser's name, by that name.
    smells: IndexMap<String, SmellSetting>,
    engines: EngineSettings,
}

/// What `.rubycritic.yml` changes in the engines, in each engine's own
/// names.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EngineSettings {
    flay: FlaySettings,
    flog: FlogSettings,
    /// Reek's own key names, merged over what `.reek.yml` gives each file.
    reek: Directive,
}

/// Flay's duplication threshold and fuzziness.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlaySettings {
    /// `Flay: Mass`, which is Flay's `mass_threshold`.
    pub mass: Option<u64>,
    pub fuzzy: Option<i64>,
}

/// The Flog scores a method's rounded score is compared against.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlogSettings {
    /// `Flog/HighComplexity: Score`.
    pub high_score: Option<i64>,
    /// `Flog/VeryHighComplexity: Score`.
    pub very_high_score: Option<i64>,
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
                let setting = parse_smell_setting(key, section, &mut settings.engines, filename)?;
                settings.smells.insert(key.clone(), setting);
            }
        }
        settings.engines.check_flog_scores(filename)?;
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
        !self.smell_enabled(analyser.name(), &smell_name)
            || self.smell_excluded(analyser.name(), &smell_name, path)
    }

    /// The smell's `Enabled`, or else its analyser's, or else `true`.
    fn smell_enabled(&self, analyser_name: &str, smell_name: &str) -> bool {
        self.enabled(smell_name)
            .or_else(|| self.enabled(analyser_name))
            .unwrap_or(true)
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

    /// What the names set in the engines.
    pub fn engines(&self) -> &EngineSettings {
        &self.engines
    }
}

impl EngineSettings {
    pub fn flay(&self) -> FlaySettings {
        self.flay
    }

    /// The Flog scores, high and very high, a method's rounded score is
    /// compared against.
    pub fn flog(&self) -> (i64, i64) {
        (
            self.flog
                .high_score
                .unwrap_or(DEFAULT_HIGH_COMPLEXITY_SCORE),
            self.flog
                .very_high_score
                .unwrap_or(DEFAULT_VERY_HIGH_COMPLEXITY_SCORE),
        )
    }

    /// Reek's detector options from `.rubycritic.yml`, in Reek's own key
    /// names, empty when the file sets none.
    pub fn reek_overlay(&self) -> &Directive {
        &self.reek
    }

    /// The very high threshold may not be below the high one, which would
    /// turn every high smell into a very high one.
    fn check_flog_scores(&self, filename: &str) -> Result<()> {
        let (high, very_high) = self.flog();
        if very_high < high {
            return Err(argument_error(format!(
                "Flog/VeryHighComplexity: Score in {filename} must not be below Flog/HighComplexity: Score ({very_high} < {high})"
            )));
        }
        Ok(())
    }
}

/// Whether `key` holds smell settings: `AllSmells`, an analyser's name, or
/// a name with a `/`.
pub fn is_smell_key(key: &str) -> bool {
    key == ALL_SMELLS || ANALYSER_NAMES.contains(&key) || key.contains('/')
}

fn section_hash<'a>(
    key: &str,
    value: &'a Value,
    filename: &str,
) -> Result<&'a IndexMap<String, Value>> {
    match value {
        Value::Hash(section) => Ok(section),
        other => Err(argument_error(format!(
            "{key} in {filename} must be a Hash, not {}",
            other.inspect()
        ))),
    }
}

/// `AllSmells` takes only `Exclude`.
fn parse_all_smells(section: &IndexMap<String, Value>, filename: &str) -> Result<Vec<String>> {
    let mut exclude = Vec::new();
    for (key, value) in section {
        match key.as_str() {
            EXCLUDE => exclude = parse_exclude(ALL_SMELLS, value, filename)?,
            other => {
                return Err(unknown_key_error(
                    ALL_SMELLS,
                    other,
                    &[EXCLUDE.to_string()],
                    filename,
                ))
            }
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
    let reek_smell_names = DETECTORS
        .iter()
        .map(|detector| format!("Reek/{}", detector.smell_type));
    ANALYSER_NAMES
        .iter()
        .chain(FLAY_AND_FLOG_SMELL_NAMES.iter())
        .map(|name| name.to_string())
        .chain(reek_smell_names)
        .collect()
}

fn parse_smell_setting(
    name: &str,
    section: &IndexMap<String, Value>,
    engines: &mut EngineSettings,
    filename: &str,
) -> Result<SmellSetting> {
    let mut setting = SmellSetting::default();
    for (key, value) in section {
        match key.as_str() {
            ENABLED => setting.enabled = Some(parse_enabled(name, value, filename)?),
            EXCLUDE => setting.exclude = parse_exclude(name, value, filename)?,
            other => {
                if !parse_engine_option(name, other, value, engines, filename)? {
                    return Err(unknown_key_error(
                        name,
                        other,
                        &known_keys_of(name),
                        filename,
                    ));
                }
            }
        }
    }
    Ok(setting)
}

fn known_keys_of(name: &str) -> Vec<String> {
    let mut known = vec![ENABLED.to_string(), EXCLUDE.to_string()];
    known.extend(engine_options(name).into_iter().map(|(pascal, _)| pascal));
    known
}

/// The engine settings `name`'s section takes, as (the key
/// `.rubycritic.yml` capitalizes, the name the engine uses). Empty for a
/// name that takes none.
fn engine_options(name: &str) -> Vec<(String, String)> {
    match name {
        "Flay" => vec![
            ("Mass".to_string(), "mass".to_string()),
            ("Fuzzy".to_string(), "fuzzy".to_string()),
        ],
        "Flog/HighComplexity" | "Flog/VeryHighComplexity" => {
            vec![("Score".to_string(), "score".to_string())]
        }
        other => {
            let Some(smell_type) = other.strip_prefix("Reek/") else {
                return Vec::new();
            };
            let Some(detector) = DETECTORS
                .iter()
                .find(|detector| detector.smell_type == smell_type)
            else {
                return Vec::new();
            };
            detector
                .configuration_keys()
                .into_iter()
                .filter(|key| !matches!(key.as_str(), "enabled" | "exclude" | "overrides"))
                .map(|key| (pascal_case(&key), key))
                .collect()
        }
    }
}

/// The engine setting `key` under `name`, when the name takes one: its
/// value is stored in the engines' own names, and `Ok(false)` when it is
/// not an engine setting of that name.
fn parse_engine_option(
    name: &str,
    key: &str,
    value: &Value,
    engines: &mut EngineSettings,
    filename: &str,
) -> Result<bool> {
    let Some((_, engine_key)) = engine_options(name)
        .into_iter()
        .find(|(file_key, _)| file_key == key)
    else {
        return Ok(false);
    };
    match name {
        "Flay" => {
            let number = whole(name, key, value, filename)?;
            if number < 0 {
                return Err(not_a_whole_number(name, key, value, filename));
            }
            match engine_key.as_str() {
                "mass" => engines.flay.mass = Some(number as u64),
                _ => engines.flay.fuzzy = Some(number),
            }
        }
        "Flog/HighComplexity" | "Flog/VeryHighComplexity" => {
            let score = whole(name, key, value, filename)?;
            if name == "Flog/HighComplexity" {
                engines.flog.high_score = Some(score);
            } else {
                engines.flog.very_high_score = Some(score);
            }
        }
        _ => {
            let smell_type = name
                .strip_prefix("Reek/")
                .expect("the only names with options left");
            let value = reek_option_value(name, key, &engine_key, value, filename)?;
            engines
                .reek
                .entry(smell_type.to_string())
                .or_default()
                .insert(engine_key, value);
        }
    }
    Ok(true)
}

/// A whole engine setting: a `Value::Int`, or a `Value::Float` with no
/// fraction, as a `16.0` in the file is. A float only names an exact
/// integer up to 2^53, so a larger one stays a float and is refused.
fn whole(name: &str, key: &str, value: &Value, filename: &str) -> Result<i64> {
    /// The largest integer an f64 represents exactly.
    const F64_EXACT_INTEGER: f64 = 9.007199254740992e15; // 2^53
    let number = match value {
        Value::Int(number) => Some(*number),
        Value::Float(number)
            if number.is_finite() && number.fract() == 0.0 && number.abs() <= F64_EXACT_INTEGER =>
        {
            Some(*number as i64)
        }
        _ => None,
    };
    number.ok_or_else(|| not_a_whole_number(name, key, value, filename))
}

/// A `Reek/<Detector>` option's value. The type each option must hold
/// comes from Reek's own default for it, so the two stay in step: a whole
/// number where the default is an Integer, `true` or `false` where it is a
/// Bool, Strings where it is an Array.
fn reek_option_value(
    name: &str,
    file_key: &str,
    key: &str,
    value: &Value,
    filename: &str,
) -> Result<Value> {
    let smell_type = name.strip_prefix("Reek/").expect("a Reek detector's name");
    let Some(default) =
        reek_core::detectors::find(smell_type).map(|detector| detector.default_config())
    else {
        return Ok(value.clone());
    };
    match default.get(key) {
        Some(Value::Int(_)) => Ok(Value::Int(whole(name, file_key, value, filename)?)),
        Some(Value::Bool(_)) => match value {
            Value::Bool(flag) => Ok(Value::Bool(*flag)),
            other => Err(argument_error(format!(
                "{name}: {file_key} in {filename} must be true or false, not {}",
                other.inspect()
            ))),
        },
        Some(Value::Array(_)) => {
            let items = array_of_strings(name, file_key, value, filename)?;
            // Only these two options hold patterns. Reek's own `exclude`
            // names contexts, not files, and stays in `.reek.yml`: the
            // `Exclude` here is the smell setting's list of file globs.
            let as_patterns = matches!(key, "accept" | "reject");
            let converted = items
                .iter()
                .map(|text| {
                    if as_patterns {
                        pattern(text, filename)
                    } else {
                        Ok(Value::Str(text.clone()))
                    }
                })
                .collect::<Result<Vec<_>>>()?;
            Ok(Value::Array(converted))
        }
        _ => Ok(value.clone()),
    }
}

fn array_of_strings(name: &str, key: &str, value: &Value, filename: &str) -> Result<Vec<String>> {
    let wrong_type = || {
        argument_error(format!(
            "{name}: {key} in {filename} must be an Array of Strings, not {}",
            value.inspect()
        ))
    };
    let Value::Array(items) = value else {
        return Err(wrong_type());
    };
    items
        .iter()
        .map(|item| match item {
            Value::Str(text) => Ok(text.clone()),
            _ => Err(wrong_type()),
        })
        .collect()
}

/// `ConfigurationConverter#convert_detector`: a string between slashes
/// becomes a pattern, and one that does not compile raises Reek's
/// `RegexpError`.
fn pattern(text: &str, filename: &str) -> Result<Value> {
    if !(text.len() >= 2 && text.starts_with('/') && text.ends_with('/')) {
        return Ok(Value::Str(text.to_string()));
    }
    let source = &text[1..text.len() - 1];
    match RubyRegexp::new(source, "") {
        Ok(regexp) => Ok(Value::Regexp(regexp)),
        Err(message) => Err(Error::exception(
            "RegexpError",
            format!("{message}: /{source}/ (in {filename})"),
        )),
    }
}

fn not_a_whole_number(name: &str, key: &str, value: &Value, filename: &str) -> Error {
    argument_error(format!(
        "{name}: {key} in {filename} must be a whole number, not {}",
        value.inspect()
    ))
}

/// `max_statements` as `.rubycritic.yml` capitalizes an engine key:
/// `MaxStatements`, each part's first letter upcased.
fn pascal_case(key: &str) -> String {
    key.split('_')
        .map(|part| {
            let mut characters = part.chars();
            match characters.next() {
                Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
                None => String::new(),
            }
        })
        .collect()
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
        argument_error(format!(
            "{name}: {EXCLUDE} in {filename} must be an Array of Strings, not {}",
            value.inspect()
        ))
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

fn unknown_key_error(name: &str, key: &str, known_keys: &[String], filename: &str) -> Error {
    argument_error(format!(
        "Unknown key {} under {name} in {filename}; expected {}",
        Value::Str(key.to_string()).inspect(),
        join_or(known_keys)
    ))
}

/// The keys listed as [`unknown_key_error`] words its "expected": `a or b`,
/// and `a, b, or c` for three and more.
fn join_or(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [first, second] => format!("{first} or {second}"),
        [first] => first.clone(),
        _ => format!(
            "{}, or {}",
            items[..items.len() - 1].join(", "),
            items[items.len() - 1]
        ),
    }
}

pub(crate) fn argument_error(message: String) -> Error {
    Error::exception("ArgumentError", message)
}

/// `File.fnmatch?(pattern, path, File::FNM_PATHNAME | File::FNM_EXTGLOB)`
/// for any of `patterns`, as RuboCop matches `Exclude`.
fn matches_any(patterns: &[String], path: &str) -> bool {
    patterns
        .iter()
        .any(|pattern| fnmatch(pattern, path, true, true))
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
        let settings = parse(
            "Reek/FeatureEnvy:\n  Exclude:\n    - \"app/{serializers,presenters}/**/*.rb\"\n",
        )
        .unwrap();
        assert!(settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "app/serializers/a.rb"));
        assert!(settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "app/presenters/b/c.rb"));
        assert!(!settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "app/models/a.rb"));
        assert!(!settings.smell_disabled(
            Analyser::Reek,
            "UtilityFunction",
            "app/serializers/a.rb"
        ));
    }

    #[test]
    fn all_smells_exclude_excludes_files() {
        let settings =
            parse("AllSmells:\n  Exclude:\n    - \"db/schema.rb\"\n    - \"vendor/**/*\"\n")
                .unwrap();
        assert!(settings.file_excluded("db/schema.rb"));
        assert!(settings.file_excluded("vendor/gems/a/lib/a.rb"));
        assert!(!settings.file_excluded("db/seeds.rb"));
        assert!(!settings.smell_disabled(Analyser::Flay, "DuplicateCode", "db/schema.rb"));
    }

    #[test]
    fn an_analyser_name_covers_its_smells() {
        let settings =
            parse("Flog:\n  Enabled: false\nFlay:\n  Exclude:\n    - \"spec/**/*\"\n").unwrap();
        assert!(settings.smell_disabled(Analyser::Flog, "HighComplexity", "lib/a.rb"));
        assert!(settings.smell_disabled(Analyser::Flog, "VeryHighComplexity", "lib/a.rb"));
        assert!(settings.smell_disabled(Analyser::Flay, "DuplicateCode", "spec/a_spec.rb"));
        assert!(!settings.smell_disabled(Analyser::Flay, "DuplicateCode", "lib/a.rb"));
        assert!(!settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "lib/a.rb"));
    }

    #[test]
    fn the_smell_names_enabled_wins_over_its_analysers() {
        let settings =
            parse("Flog:\n  Enabled: false\nFlog/VeryHighComplexity:\n  Enabled: true\n").unwrap();
        assert!(settings.smell_disabled(Analyser::Flog, "HighComplexity", "lib/a.rb"));
        assert!(!settings.smell_disabled(Analyser::Flog, "VeryHighComplexity", "lib/a.rb"));

        let settings =
            parse("Reek/FeatureEnvy:\n  Enabled: false\nReek:\n  Enabled: true\n").unwrap();
        assert!(settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "lib/a.rb"));
    }

    #[test]
    fn the_smells_and_its_analysers_exclude_both_apply() {
        let settings = parse(
            "Reek:\n  Exclude: [\"spec/**/*\"]\nReek/FeatureEnvy:\n  Exclude: [\"app/**/*\"]\n",
        )
        .unwrap();
        assert!(settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "spec/a_spec.rb"));
        assert!(settings.smell_disabled(Analyser::Reek, "FeatureEnvy", "app/a.rb"));
        assert!(!settings.smell_disabled(Analyser::Reek, "UtilityFunction", "app/a.rb"));
    }

    #[test]
    fn other_keys_are_left_alone() {
        assert_eq!(
            parse("paths: [lib]\nformats: [json]\nFlgo: 1\n").unwrap(),
            SmellSettings::default()
        );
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
        assert!(message(parse("Reek/BaseDetector:\n  Enabled: false\n"))
            .starts_with("Unknown smell \"Reek/BaseDetector\""));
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
        assert_eq!(
            message(parse("Flog:\n")),
            "Flog in ./.rubycritic.yml must be a Hash, not nil"
        );
        assert_eq!(
            message(parse("AllSmells: [a]\n")),
            "AllSmells in ./.rubycritic.yml must be a Hash, not [\"a\"]"
        );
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

    #[test]
    fn engine_settings_are_kept() {
        let settings = parse(
            "Flay:\n  Mass: 20\n  Fuzzy: 2\nFlog/HighComplexity:\n  Score: 30\nFlog/VeryHighComplexity:\n  Score: 70\n",
        )
        .unwrap();
        assert_eq!(
            settings.engines().flay(),
            FlaySettings {
                mass: Some(20),
                fuzzy: Some(2)
            }
        );
        assert_eq!(settings.engines().flog(), (30, 70));
    }

    #[test]
    fn a_whole_float_mass_is_an_integer() {
        let settings = parse("Flay:\n  Mass: 16.0\n").unwrap();
        assert_eq!(settings.engines().flay().mass, Some(16));
    }

    #[test]
    fn reek_detector_settings_keep_reeks_key_names() {
        let settings = parse(
            "Reek/NestedIterators:\n  MaxAllowedNesting: 2\n  IgnoreIterators: [each_with_object]\n",
        )
        .unwrap();
        let options = settings
            .engines()
            .reek_overlay()
            .get("NestedIterators")
            .expect("holds the detector");
        assert_eq!(options.get("max_allowed_nesting"), Some(&Value::Int(2)));
        assert_eq!(
            options.get("ignore_iterators"),
            Some(&Value::Array(vec![Value::Str(
                "each_with_object".to_string()
            )]))
        );
    }

    #[test]
    fn a_reek_limit_of_the_wrong_type_raises() {
        assert_eq!(
            message(parse("Reek/TooManyStatements:\n  MaxStatements: 'high'\n")),
            "Reek/TooManyStatements: MaxStatements in ./.rubycritic.yml must be a whole number, not \"high\""
        );
        assert_eq!(
            message(parse("Reek/UtilityFunction:\n  PublicMethodsOnly: 'yes'\n")),
            "Reek/UtilityFunction: PublicMethodsOnly in ./.rubycritic.yml must be true or false, not \"yes\""
        );
        assert_eq!(
            message(parse("Reek/DuplicateMethodCall:\n  AllowCalls: current_user\n")),
            "Reek/DuplicateMethodCall: AllowCalls in ./.rubycritic.yml must be an Array of Strings, not \"current_user\""
        );
    }

    #[test]
    fn a_whole_float_reek_limit_is_an_integer() {
        let settings = parse("Reek/TooManyStatements:\n  MaxStatements: 5.0\n").unwrap();
        let options = settings
            .engines()
            .reek_overlay()
            .get("TooManyStatements")
            .unwrap();
        assert_eq!(options.get("max_statements"), Some(&Value::Int(5)));
    }

    #[test]
    fn an_accept_reject_list_between_slashes_is_a_pattern() {
        let settings =
            parse("Reek/UncommunicativeVariableName:\n  Accept: [\"^_$\", \"/^x$/\"]\n").unwrap();
        let options = settings
            .engines()
            .reek_overlay()
            .get("UncommunicativeVariableName")
            .unwrap();
        let Value::Array(items) = options.get("accept").expect("accept is set") else {
            panic!("not an Array")
        };
        assert_eq!(items[0], Value::Str("^_$".to_string()));
        assert!(matches!(&items[1], Value::Regexp(_)));
    }

    #[test]
    fn an_invalid_pattern_raises() {
        let error =
            parse("Reek/UncommunicativeVariableName:\n  Accept: [\"/^[a-$/\"]\n").unwrap_err();
        assert!(
            matches!(error, Error::Exception { ref class, .. } if class == "RegexpError"),
            "{error:?}"
        );
    }

    #[test]
    fn every_detector_option_key_is_the_detector_names_pascal_cased() {
        for detector in DETECTORS.iter() {
            let names: Vec<String> = detector
                .configuration_keys()
                .into_iter()
                .filter(|key| !matches!(key.as_str(), "enabled" | "exclude" | "overrides"))
                .map(|key| pascal_case(&key))
                .collect();
            assert_eq!(
                engine_option_names_inner(&format!("Reek/{}", detector.smell_type)),
                names
            );
        }
    }

    fn engine_option_names_inner(name: &str) -> Vec<String> {
        engine_options(name)
            .into_iter()
            .map(|(pascal, _)| pascal)
            .collect()
    }

    #[test]
    fn an_unknown_engine_key_raises() {
        assert_eq!(
            message(parse("Reek/TooManyStatements:\n  MaxStatementss: 10\n")),
            "Unknown key \"MaxStatementss\" under Reek/TooManyStatements in ./.rubycritic.yml; expected Enabled, Exclude, or MaxStatements"
        );
        assert_eq!(
            message(parse("Reek/TooManyStatements:\n  max_statements: 10\n")),
            "Unknown key \"max_statements\" under Reek/TooManyStatements in ./.rubycritic.yml; expected Enabled, Exclude, or MaxStatements"
        );
    }

    #[test]
    fn a_detector_without_options_takes_no_engine_keys() {
        assert_eq!(
            message(parse("Reek/FeatureEnvy:\n  Envy: 1\n")),
            "Unknown key \"Envy\" under Reek/FeatureEnvy in ./.rubycritic.yml; expected Enabled or Exclude"
        );
        assert_eq!(
            message(parse("Flog:\n  Score: 30\n")),
            "Unknown key \"Score\" under Flog in ./.rubycritic.yml; expected Enabled or Exclude"
        );
    }

    #[test]
    fn an_engine_setting_of_the_wrong_type_raises() {
        assert_eq!(
            message(parse("Flay:\n  Mass: abc\n")),
            "Flay: Mass in ./.rubycritic.yml must be a whole number, not \"abc\""
        );
        assert_eq!(
            message(parse("Flay:\n  Mass: -1\n")),
            "Flay: Mass in ./.rubycritic.yml must be a whole number, not -1"
        );
        assert_eq!(
            message(parse("Flay:\n  Fuzzy: 1.5\n")),
            "Flay: Fuzzy in ./.rubycritic.yml must be a whole number, not 1.5"
        );
        assert_eq!(
            message(parse("Flog/HighComplexity:\n  Score: 'high'\n")),
            "Flog/HighComplexity: Score in ./.rubycritic.yml must be a whole number, not \"high\""
        );
    }

    #[test]
    fn the_very_high_score_may_not_be_below_the_high_one() {
        assert_eq!(
            message(parse("Flog/VeryHighComplexity:\n  Score: 10\n")),
            "Flog/VeryHighComplexity: Score in ./.rubycritic.yml must not be below Flog/HighComplexity: Score (10 < 25)"
        );
        assert!(parse(
            "Flog/HighComplexity:\n  Score: 70\nFlog/VeryHighComplexity:\n  Score: 70\n"
        )
        .is_ok());
    }
}

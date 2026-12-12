//! `Cli::Options::File`: the options in `./.rubycritic.yml`.

use std::path::Path;

use indexmap::IndexMap;
use reek_core::yaml::{self, Value};

use crate::configuration::{Format, Mode};
use crate::error::{Error, Result};
use crate::smell_settings::SmellSettings;
use crate::source_control_systems::git;

pub const FILENAME: &str = "./.rubycritic.yml";

/// `File#to_h`. The values RubyCritic reads without converting are kept as
/// YAML loaded them.
#[derive(Clone, Debug, PartialEq)]
pub struct FileOptions {
    pub mode: Option<Mode>,
    pub root: Value,
    pub coverage_path: Value,
    pub formats: Vec<Format>,
    pub deduplicate_symlinks: Option<bool>,
    pub paths: Value,
    pub suppress_ratings: Option<bool>,
    pub minimum_score: Value,
    pub no_browser: Option<bool>,
    pub base_branch: Value,
    pub feature_branch: Option<String>,
    pub threshold_score: Value,
    /// `AllSmells` and the keys naming a smell or an analyser.
    pub smell_settings: SmellSettings,
}

/// `File.new.parse` then `to_h`: an absent file gives no options.
pub fn parse(filename: &Path) -> Result<FileOptions> {
    let options = if filename.is_file() {
        load_file(filename)?
    } else {
        Value::Hash(IndexMap::new())
    };
    to_h(&options)
}

/// `YAML.load_file(filename)`. An empty file loads as `false`.
fn load_file(filename: &Path) -> Result<Value> {
    let display = filename.to_string_lossy();
    let bytes =
        std::fs::read(filename).map_err(|error| Error::io(&error, "rb_sysopen", &display))?;
    let text =
        String::from_utf8_lossy(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes)).into_owned();
    match yaml::load_with_key_text(&text, false) {
        Ok(Some(value)) => Ok(value),
        Ok(None) => Ok(Value::Bool(false)),
        Err(yaml::YamlError::Syntax(message)) => {
            Err(Error::exception("Psych::SyntaxError", format!("({display}): {message}")))
        }
        Err(yaml::YamlError::AliasesNotEnabled) => Err(Error::exception("Psych::AliasesNotEnabled", "Alias parsing was not enabled. To enable it, pass `aliases: true` to `Psych::load` or `Psych::safe_load`.")),
        Err(error) => Err(Error::exception("Psych::DisallowedClass", error.to_string())),
    }
}

fn to_h(options: &Value) -> Result<FileOptions> {
    let options = top_level_hash(options)?;
    let ci_enabled = dig(options, "mode_ci", "enabled")?.to_s() == "true";
    let base_branch = if ci_enabled {
        match dig(options, "mode_ci", "branch")? {
            value if value.is_truthy() => value,
            _ => Value::Str("main".to_string()),
        }
    } else {
        fetch(options, "branch")
    };
    let mode = if ci_enabled {
        Some(Mode::Ci)
    } else if base_branch.is_truthy() {
        Some(Mode::CompareBranches)
    } else {
        None
    };
    let feature_branch = if base_branch.is_truthy() {
        Some(git::current_branch()?)
    } else {
        None
    };
    Ok(FileOptions {
        mode,
        root: fetch(options, "path"),
        coverage_path: fetch(options, "coverage_path"),
        formats: formats(&fetch(options, "formats")),
        deduplicate_symlinks: value_for(&fetch(options, "deduplicate_symlinks")),
        paths: fetch(options, "paths"),
        suppress_ratings: value_for(&fetch(options, "suppress_ratings")),
        minimum_score: fetch(options, "minimum_score"),
        no_browser: value_for(&fetch(options, "no_browser")),
        base_branch,
        feature_branch,
        threshold_score: fetch(options, "threshold_score"),
        smell_settings: SmellSettings::parse(options, FILENAME)?,
    })
}

/// `options.dig(...)` raises unless the file holds a mapping.
fn top_level_hash(options: &Value) -> Result<&IndexMap<String, Value>> {
    match options {
        Value::Hash(hash) => Ok(hash),
        Value::Array(_) => Err(Error::exception(
            "TypeError",
            "no implicit conversion of String into Integer",
        )),
        other => Err(Error::exception(
            "NoMethodError",
            format!("undefined method 'dig' for {}", ruby_receiver(other)),
        )),
    }
}

fn ruby_receiver(value: &Value) -> String {
    match value {
        Value::Nil => "nil".to_string(),
        Value::Bool(value) => value.to_string(),
        other => format!("an instance of {}", other.class_name()),
    }
}

fn fetch(options: &IndexMap<String, Value>, key: &str) -> Value {
    options.get(key).cloned().unwrap_or(Value::Nil)
}

/// `options.dig(outer, inner)`.
fn dig(options: &IndexMap<String, Value>, outer: &str, inner: &str) -> Result<Value> {
    match options.get(outer) {
        None | Some(Value::Nil) => Ok(Value::Nil),
        Some(Value::Hash(hash)) => Ok(hash.get(inner).cloned().unwrap_or(Value::Nil)),
        Some(Value::Array(_)) => Err(Error::exception(
            "TypeError",
            "no implicit conversion of String into Integer",
        )),
        Some(other) => Err(Error::exception(
            "TypeError",
            format!("{} does not have #dig method", other.class_name()),
        )),
    }
}

/// `Array(options['formats'])`, keeping the four known format names.
fn formats(value: &Value) -> Vec<Format> {
    let names: Vec<&Value> = match value {
        Value::Nil => Vec::new(),
        Value::Array(items) => items.iter().collect(),
        // `Array(hash)` gives `[key, value]` pairs, which are never names.
        Value::Hash(_) => Vec::new(),
        other => vec![other],
    };
    names
        .into_iter()
        .filter_map(|name| match name {
            Value::Str(name)
                if super::super::configuration::FORMAT_NAMES.contains(&name.as_str()) =>
            {
                Some(Format::from_name(name))
            }
            _ => None,
        })
        .collect()
}

/// `value_for?`: `nil` when the value's text is empty, otherwise whether
/// it is `true`.
fn value_for(value: &Value) -> Option<bool> {
    let text = value.to_s();
    if text.is_empty() {
        None
    } else {
        Some(text == "true")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_h_of(text: &str) -> Result<FileOptions> {
        to_h(
            &yaml::load_with_key_text(text, false)
                .unwrap()
                .unwrap_or(Value::Bool(false)),
        )
    }

    #[test]
    fn reads_values_and_filters_formats() {
        let options = to_h_of("path: out\nformats: [json, xml, lint]\nno_browser: 'true'\nsuppress_ratings: false\nminimum_score: 80\n").unwrap();
        assert_eq!(options.root, Value::Str("out".to_string()));
        assert_eq!(options.formats, [Format::Json, Format::Lint]);
        assert_eq!(options.no_browser, Some(true));
        assert_eq!(options.suppress_ratings, Some(false));
        assert_eq!(options.deduplicate_symlinks, None);
        assert_eq!(options.minimum_score, Value::Int(80));
        assert_eq!(options.mode, None);
    }

    #[test]
    fn reads_smell_settings_beside_the_other_options() {
        let options = to_h_of("paths: [lib]\nFlog:\n  Enabled: false\n").unwrap();
        assert_eq!(
            options.paths,
            Value::Array(vec![Value::Str("lib".to_string())])
        );
        assert!(options.smell_settings.smell_disabled(
            crate::core::Analyser::Flog,
            "HighComplexity",
            "lib/a.rb"
        ));
        assert!(
            matches!(to_h_of("Flog/Nope:\n  Enabled: false\n"), Err(Error::Exception { class, .. }) if class == "ArgumentError")
        );
    }

    #[test]
    fn an_empty_file_raises() {
        assert!(
            matches!(to_h_of(""), Err(Error::Exception { class, .. }) if class == "NoMethodError")
        );
    }
}

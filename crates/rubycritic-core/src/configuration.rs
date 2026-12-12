//! `Configuration` (`Config`): the settings of one run.

use std::path::Path;

use reek_core::yaml::Value;

use crate::cli::options::Options;
use crate::core::AnalysedModulesCollection;
use crate::error::{Error, Result};
use crate::ruby_file::{expand_path, glob};
use crate::ruby_version;
use crate::smell_settings::SmellSettings;
use crate::source_control_systems::SourceControlSystem;

/// The values `-f` accepts and `.rubycritic.yml`'s `formats` keeps.
pub const FORMAT_NAMES: &[&str] = &["html", "json", "console", "lint"];

/// `Config.mode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Default,
    CompareBranches,
    Ci,
    Version,
    Help,
}

/// A report format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Format {
    Html,
    Json,
    Console,
    Lint,
}

impl Format {
    /// The format for one of [`FORMAT_NAMES`].
    pub fn from_name(name: &str) -> Self {
        match name {
            "html" => Format::Html,
            "json" => Format::Json,
            "console" => Format::Console,
            "lint" => Format::Lint,
            other => panic!("unknown format {other}"),
        }
    }
}

/// `Configuration`, set from the options by `Config.set`, and the state
/// the commands keep in it.
#[derive(Debug)]
pub struct Configuration {
    pub mode: Mode,
    /// Expanded (`root=` calls `File.expand_path`).
    pub root: String,
    pub deduplicate_symlinks: bool,
    pub suppress_ratings: bool,
    pub no_browser: bool,
    pub coverage_path: Value,
    pub threshold_score: i64,
    /// The smells `.rubycritic.yml` turns off.
    pub smell_settings: SmellSettings,
    pub paths: Vec<String>,
    pub ruby_extensions: Vec<String>,
    pub base_branch: Option<String>,
    pub feature_branch: Option<String>,
    pub churn_after: Option<String>,
    /// `None` for a `-f` without a format, which reports as HTML.
    pub formats: Vec<Option<Format>>,
    pub formatters: Vec<Option<String>>,
    /// Set by `Command::Default`.
    pub source_control_system: Option<SourceControlSystem>,
    pub base_root_directory: Option<String>,
    pub feature_root_directory: Option<String>,
    pub compare_root_directory: Option<String>,
    pub base_branch_score: Option<f64>,
    pub feature_branch_score: Option<f64>,
    pub base_branch_collection: Option<AnalysedModulesCollection>,
    pub feature_branch_collection: Option<AnalysedModulesCollection>,
    /// The Ruby syntax the engines parse, from `.ruby-version`.
    pub ruby_version: String,
}

impl Configuration {
    /// `Config.set(options)`.
    pub fn set(options: &Options, current_directory: &Path) -> Result<Self> {
        let paths = match &options.paths {
            value if !value.is_truthy() => vec![".".to_string()],
            value => find_directories(value)?,
        };
        let formats = if options.formats.is_empty() {
            vec![Some(Format::Html)]
        } else {
            options.formats.clone()
        };
        let ruby_version = ruby_version::ruby_version(current_directory)
            .map_err(|error| Error::Abort(format!("rubycritic: {error}")))?;
        Ok(Configuration {
            mode: options.mode.unwrap_or(Mode::Default),
            root: root(&options.root)?,
            deduplicate_symlinks: options.deduplicate_symlinks == Some(true),
            suppress_ratings: options.suppress_ratings == Some(true),
            no_browser: options.no_browser == Some(true),
            coverage_path: options.coverage_path.clone(),
            threshold_score: to_i(&options.threshold_score)?,
            smell_settings: options.smell_settings.clone(),
            paths,
            ruby_extensions: [".rb", ".rake", ".thor"].map(str::to_string).to_vec(),
            base_branch: branch_name(&options.base_branch),
            feature_branch: options.feature_branch.clone(),
            churn_after: options.churn_after.clone(),
            formats,
            formatters: options.formatters.clone(),
            source_control_system: None,
            base_root_directory: None,
            feature_root_directory: None,
            compare_root_directory: None,
            base_branch_score: None,
            feature_branch_score: None,
            base_branch_collection: None,
            feature_branch_collection: None,
            ruby_version,
        })
    }

    /// `root=`.
    pub fn set_root(&mut self, path: &str) {
        self.root = expand_path(path);
    }

    /// `source_control_present?`: a version control system other than
    /// `SourceControlSystem::Double`.
    pub fn source_control_present(&self) -> bool {
        matches!(&self.source_control_system, Some(system) if !matches!(system, SourceControlSystem::Double))
    }

    /// `Config.compare_branches_mode?`.
    pub fn compare_branches_mode(&self) -> bool {
        matches!(self.mode, Mode::CompareBranches | Mode::Ci)
    }

    /// `Config.build_mode?`: comparing branches while opening a browser.
    pub fn build_mode(&self) -> bool {
        !self.no_browser && self.compare_branches_mode()
    }

    pub fn source_control_system(&self) -> &SourceControlSystem {
        self.source_control_system
            .as_ref()
            .expect("Command::Default sets the source control system")
    }
}

/// `File.expand_path(options[:root] || 'tmp/rubycritic')`.
fn root(value: &Value) -> Result<String> {
    match value {
        Value::Str(path) => Ok(expand_path(path)),
        value if !value.is_truthy() => Ok(expand_path("tmp/rubycritic")),
        other => Err(no_implicit_conversion(other, "String")),
    }
}

fn no_implicit_conversion(value: &Value, to: &str) -> Error {
    Error::exception(
        "TypeError",
        format!("no implicit conversion of {} into {to}", value.class_name()),
    )
}

/// `options[:threshold_score].to_i`.
fn to_i(value: &Value) -> Result<i64> {
    match value {
        Value::Nil => Ok(0),
        Value::Int(value) => Ok(*value),
        Value::Float(value) if value.is_finite() => Ok(value.trunc() as i64),
        Value::Float(value) => Err(Error::exception(
            "FloatDomainError",
            crate::ruby_float::float_to_s(*value),
        )),
        Value::Str(text) => Ok(crate::ruby_string::to_i(text)),
        other => Err(undefined_method("to_i", other)),
    }
}

pub(crate) fn undefined_method(method: &str, value: &Value) -> Error {
    let receiver = match value {
        Value::Nil => "nil".to_string(),
        Value::Bool(value) => value.to_string(),
        other => format!("an instance of {}", other.class_name()),
    };
    Error::exception(
        "NoMethodError",
        format!("undefined method '{method}' for {receiver}"),
    )
}

/// A branch name from `.rubycritic.yml` or the command line, interpolated
/// into `git` commands and messages.
fn branch_name(value: &Value) -> Option<String> {
    value.is_truthy().then(|| value.to_s())
}

/// `find_directories(paths)`: a path with `**` becomes the directories it
/// globs to, except those starting with `tmp`.
fn find_directories(paths: &Value) -> Result<Vec<String>> {
    let Value::Array(paths) = paths else {
        return Err(undefined_method("flat_map", paths));
    };
    let mut expanded = Vec::new();
    for path in paths {
        let Value::Str(path) = path else {
            return Err(undefined_method("include?", path));
        };
        if path.contains("**") {
            expanded.extend(
                glob(path)
                    .into_iter()
                    .filter(|found| Path::new(found).is_dir() && !found.starts_with("tmp")),
            );
        } else {
            expanded.push(path.clone());
        }
    }
    Ok(expanded)
}

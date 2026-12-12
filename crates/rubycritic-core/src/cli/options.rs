//! `Cli::Options`: the command-line options over `.rubycritic.yml`.

use std::path::Path;

use reek_core::yaml::Value;

use super::argv::{self, ArgvOptions, HELP_TEXT};
use super::file::{self, FileOptions};
use crate::configuration::{Format, Mode};
use crate::error::Result;
use crate::smell_settings::SmellSettings;

/// `Options#to_h`: the file options merged with the command-line options,
/// where a command-line option that is `nil` or an empty Array leaves the
/// file's value.
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub mode: Option<Mode>,
    pub root: Value,
    pub coverage_path: Value,
    pub formats: Vec<Option<Format>>,
    pub formatters: Vec<Option<String>>,
    pub deduplicate_symlinks: Option<bool>,
    pub paths: Value,
    pub suppress_ratings: Option<bool>,
    pub help_text: &'static str,
    pub minimum_score: Value,
    pub churn_after: Option<String>,
    pub no_browser: Option<bool>,
    pub base_branch: Value,
    pub feature_branch: Option<String>,
    pub threshold_score: Value,
    /// Only from `.rubycritic.yml`.
    pub smell_settings: SmellSettings,
}

/// `Options.new(argv).parse.to_h`: the command line is parsed first.
pub fn parse(argv: Vec<String>, posixly_correct: bool, filename: &Path) -> Result<Options> {
    let argv_options = argv::parse(argv, posixly_correct)?;
    let file_options = file::parse(filename)?;
    Ok(merge(file_options, argv_options))
}

fn merge(file: FileOptions, argv: ArgvOptions) -> Options {
    let formats = if argv.formats.is_empty() {
        file.formats.into_iter().map(Some).collect()
    } else {
        argv.formats
    };
    Options {
        mode: argv.mode.or(file.mode),
        root: string_or(argv.root, file.root),
        coverage_path: file.coverage_path,
        formats,
        formatters: argv.formatters,
        deduplicate_symlinks: true_or(argv.deduplicate_symlinks, file.deduplicate_symlinks),
        paths: match argv.paths {
            Some(paths) => Value::Array(paths.into_iter().map(Value::Str).collect()),
            None => file.paths,
        },
        suppress_ratings: true_or(argv.suppress_ratings, file.suppress_ratings),
        help_text: HELP_TEXT,
        minimum_score: argv.minimum_score.map_or(file.minimum_score, Value::Float),
        churn_after: argv.churn_after,
        no_browser: true_or(argv.no_browser, file.no_browser),
        base_branch: string_or(argv.base_branch, file.base_branch),
        feature_branch: argv.feature_branch.or(file.feature_branch),
        threshold_score: argv
            .threshold_score
            .map_or(file.threshold_score, Value::Int),
        smell_settings: file.smell_settings,
    }
}

fn string_or(argv: Option<String>, file: Value) -> Value {
    argv.map_or(file, Value::Str)
}

/// The command line sets these switches to `true` or leaves them `nil`.
fn true_or(argv: bool, file: Option<bool>) -> Option<bool> {
    if argv {
        Some(true)
    } else {
        file
    }
}

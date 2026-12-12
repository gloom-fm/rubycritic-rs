//! `Cli::Options::Argv`: the command-line options.

use super::option_parser::{
    ArgumentPattern, ArgumentStyle, List, Mode as ParseMode, OptionParser, Switch,
};
use crate::configuration::{Format, Mode};
use crate::error::{Error, Result};
use crate::ruby_string::{float_strict, integer_strict, string_inspect};
use crate::source_control_systems::git;

/// `parser.help`, as OptionParser prints the switches below.
pub const HELP_TEXT: &str = include_str!("help.txt");

const FORMATS: &[&str] = &["html", "json", "console", "lint"];

/// The switches, by long name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Path,
    Branch,
    MaximumDecrease,
    Format,
    CustomFormat,
    MinimumScore,
    ChurnAfter,
    ModeCi,
    DeduplicateSymlinks,
    SuppressRatings,
    NoBrowser,
    CoveragePath,
    Version,
    Help,
    /// OptionParser's `--*-completion-bash`.
    CompletionBash,
    /// OptionParser's `--*-completion-zsh`.
    CompletionZsh,
}

/// `Argv#to_h`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArgvOptions {
    pub mode: Option<Mode>,
    pub root: Option<String>,
    /// `None` for a `-f` whose argument was missing or not a format.
    pub formats: Vec<Option<Format>>,
    pub formatters: Vec<Option<String>>,
    pub deduplicate_symlinks: bool,
    pub paths: Option<Vec<String>>,
    pub suppress_ratings: bool,
    pub minimum_score: Option<f64>,
    pub churn_after: Option<String>,
    pub no_browser: bool,
    pub base_branch: Option<String>,
    pub feature_branch: Option<String>,
    pub threshold_score: Option<i64>,
}

/// `Argv.new(argv).parse` then `to_h`. `posixly_correct` is whether the
/// `POSIXLY_CORRECT` environment variable is set.
pub fn parse(argv: Vec<String>, posixly_correct: bool) -> Result<ArgvOptions> {
    let mut options = ArgvOptions::default();
    let parse_mode = if posixly_correct {
        ParseMode::Order
    } else {
        ParseMode::Permute
    };
    let rest = option_parser().parse(argv, parse_mode, |action, value| {
        apply(&mut options, action, value)
    })?;
    if !rest.is_empty() {
        options.paths = Some(rest);
    }
    Ok(options)
}

/// The parser's stack: the list `parser.new` pushes (the switches defined
/// with `on`), then the base list with OptionParser's officious switches,
/// where `on_tail` puts `-v`/`--version` and `-h`/`--help` in place of
/// OptionParser's own `version` and `help`.
fn option_parser() -> OptionParser<Action> {
    use ArgumentPattern::{Any, Completing};
    use ArgumentStyle::{NoArgument, PlacedArgument, RequiredArgument};

    let switch = |action, style, pattern| Switch {
        action,
        style,
        pattern,
    };
    let mut options = List::default();
    options.append(
        Some("p"),
        Some("path"),
        switch(Action::Path, PlacedArgument, Any),
    );
    options.append(
        Some("b"),
        Some("branch"),
        switch(Action::Branch, RequiredArgument, Any),
    );
    options.append(
        Some("t"),
        Some("maximum-decrease"),
        switch(Action::MaximumDecrease, PlacedArgument, Any),
    );
    options.append(
        Some("f"),
        Some("format"),
        switch(Action::Format, PlacedArgument, Completing(FORMATS)),
    );
    options.append(
        None,
        Some("custom-format"),
        switch(Action::CustomFormat, PlacedArgument, Any),
    );
    options.append(
        Some("s"),
        Some("minimum-score"),
        switch(Action::MinimumScore, PlacedArgument, Any),
    );
    options.append(
        None,
        Some("churn-after"),
        switch(Action::ChurnAfter, PlacedArgument, Any),
    );
    options.append(
        Some("m"),
        Some("mode-ci"),
        switch(Action::ModeCi, PlacedArgument, Any),
    );
    options.append(
        None,
        Some("deduplicate-symlinks"),
        switch(Action::DeduplicateSymlinks, NoArgument, Any),
    );
    options.append(
        None,
        Some("suppress-ratings"),
        switch(Action::SuppressRatings, NoArgument, Any),
    );
    options.append(
        None,
        Some("no-browser"),
        switch(Action::NoBrowser, NoArgument, Any),
    );
    options.append(
        None,
        Some("coverage-path"),
        switch(Action::CoveragePath, PlacedArgument, Any),
    );

    let mut base = List::default();
    base.append(None, Some("help"), switch(Action::Help, NoArgument, Any));
    base.append(
        None,
        Some("*-completion-bash"),
        switch(Action::CompletionBash, RequiredArgument, Any),
    );
    // OptionalArgument in OptionParser; the binary reports it before
    // reading an argument.
    base.append(
        None,
        Some("*-completion-zsh"),
        switch(Action::CompletionZsh, NoArgument, Any),
    );
    base.append(
        None,
        Some("version"),
        switch(Action::Version, NoArgument, Any),
    );
    base.append(
        Some("v"),
        Some("version"),
        switch(Action::Version, NoArgument, Any),
    );
    base.append(
        Some("h"),
        Some("help"),
        switch(Action::Help, NoArgument, Any),
    );

    // `OptionParser.new` starts with an empty top list under the one
    // `parser.new` pushes; it never matches anything.
    OptionParser::new(vec![options, List::default(), base])
}

/// The block given to `opts.on` for each switch.
fn apply(options: &mut ArgvOptions, action: Action, value: Option<String>) -> Result<()> {
    match action {
        Action::Path => options.root = value,
        Action::Branch => {
            options.base_branch = value;
            options.feature_branch = Some(git::current_branch()?);
            options.mode = Some(Mode::CompareBranches);
        }
        Action::MaximumDecrease => options.threshold_score = Some(ruby_integer(value.as_deref())?),
        Action::Format => options
            .formats
            .push(value.as_deref().map(Format::from_name)),
        Action::CustomFormat => options.formatters.push(value),
        Action::MinimumScore => options.minimum_score = Some(ruby_float(value.as_deref())?),
        Action::ChurnAfter => options.churn_after = value,
        Action::ModeCi => {
            options.base_branch = Some(value.unwrap_or_else(|| "main".to_string()));
            options.feature_branch = Some(git::current_branch()?);
            options.mode = Some(Mode::Ci);
        }
        Action::DeduplicateSymlinks => options.deduplicate_symlinks = true,
        Action::SuppressRatings => options.suppress_ratings = true,
        Action::NoBrowser => options.no_browser = true,
        // `Argv#to_h` leaves out `coverage_path`.
        Action::CoveragePath => {}
        Action::Version => options.mode = Some(Mode::Version),
        Action::Help => options.mode = Some(Mode::Help),
        Action::CompletionBash => return Err(unsupported("--*-completion-bash")),
        Action::CompletionZsh => return Err(unsupported("--*-completion-zsh")),
    }
    Ok(())
}

fn unsupported(option: &str) -> Error {
    Error::exception(
        "NotImplementedError",
        format!("{option} is not supported by the rubycritic binary"),
    )
}

/// `Integer(value)`.
fn ruby_integer(value: Option<&str>) -> Result<i64> {
    let text =
        value.ok_or_else(|| Error::exception("TypeError", "can't convert nil into Integer"))?;
    integer_strict(text).ok_or_else(|| {
        Error::exception(
            "ArgumentError",
            format!("invalid value for Integer(): {}", string_inspect(text)),
        )
    })
}

/// `Float(value)`.
fn ruby_float(value: Option<&str>) -> Result<f64> {
    let text =
        value.ok_or_else(|| Error::exception("TypeError", "can't convert nil into Float"))?;
    float_strict(text).ok_or_else(|| {
        Error::exception(
            "ArgumentError",
            format!("invalid value for Float(): {}", string_inspect(text)),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_words(words: &[&str]) -> Result<ArgvOptions> {
        parse(words.iter().map(|word| word.to_string()).collect(), false)
    }

    #[test]
    fn formats_complete_and_a_missing_format_is_nil() {
        let options =
            parse_words(&["-f", "js", "--format=console", "-f", "xml", "-flint", "-fx"]).unwrap();
        assert_eq!(
            options.formats,
            [
                Some(Format::Json),
                Some(Format::Console),
                None,
                Some(Format::Lint),
                None
            ]
        );
        assert_eq!(options.paths, Some(vec!["xml".to_string()]));
    }

    #[test]
    fn long_format_with_an_invalid_value_is_uncaught() {
        let error = parse_words(&["--format", "xml"]).unwrap_err();
        assert_eq!(
            error,
            Error::exception(
                "OptionParser::InvalidArgument",
                "invalid argument: --format xml"
            )
        );
    }

    #[test]
    fn unknown_options_suggest_long_names() {
        assert_eq!(
            parse_words(&["--formt"]).unwrap_err(),
            Error::InvalidOption("invalid option: --formt\nDid you mean?  format".to_string())
        );
        assert_eq!(
            parse_words(&["-x"]).unwrap_err(),
            Error::InvalidOption("invalid option: -x".to_string())
        );
    }

    #[test]
    fn short_options_complete_long_names_and_cluster() {
        let options = parse_words(&["-dn", "--supp", "-hv", "a", "--", "-p"]).unwrap();
        assert!(options.deduplicate_symlinks && options.no_browser && options.suppress_ratings);
        assert_eq!(options.mode, Some(Mode::Version));
        assert_eq!(options.paths, Some(vec!["a".to_string(), "-p".to_string()]));
        assert!(
            matches!(parse_words(&["-c"]).unwrap_err(), Error::Exception { class, .. } if class == "OptionParser::AmbiguousOption")
        );
    }

    #[test]
    fn placed_arguments_skip_options() {
        let options = parse_words(&["-p", "-s", "80", "-t", "5", "--churn-after"]).unwrap();
        assert_eq!(options.root, None);
        assert_eq!(options.minimum_score, Some(80.0));
        assert_eq!(options.threshold_score, Some(5));
        assert_eq!(options.churn_after, None);
        assert_eq!(
            parse_words(&["-t"]).unwrap_err(),
            Error::exception("TypeError", "can't convert nil into Integer")
        );
    }

    #[test]
    fn help_text_is_optparse_summary() {
        assert!(HELP_TEXT.starts_with("Usage: rubycritic [options] [paths]\n"));
        assert!(HELP_TEXT.ends_with("Show this message\n"));
    }
}

//! `# rubycritic:disable` and `# rubycritic:enable` comments, which turn
//! smells off for some lines of a file, as RuboCop's comments turn cops off:
//!
//! ```ruby
//! # rubycritic:disable Flog/HighComplexity, Reek/FeatureEnvy
//! def long_method
//!   # ...
//! end
//! # rubycritic:enable Flog/HighComplexity, Reek/FeatureEnvy
//!
//! def other_method(a) # rubycritic:disable Reek/UtilityFunction
//!   a.to_s
//! end
//! ```
//!
//! - A `disable` comment with only whitespace before it on its line disables
//!   the named smells from that line until an `enable` comment naming them,
//!   or the end of the file.
//! - A `disable` comment after code disables them for that line only.
//! - An `enable` comment ends the lines its names disabled, wherever it is.
//!   `enable all` ends them for every name. A name is matched as written:
//!   `enable Flog/HighComplexity` does not end `disable Flog`.
//! - The names are a comma-separated list of the names `.rubycritic.yml`
//!   takes (see `smell_settings`), or `all`.
//!
//! A comment that starts `# rubycritic:` and is not one of these, or that
//! names an unknown smell, raises. The Ruby RubyCritic has none of these
//! comments.

use indexmap::IndexMap;

use crate::comments::{comments_in, Comment};
use crate::core::{Analyser, Smell};
use crate::error::Result;
use crate::smell_settings::{argument_error, check_smell_name};

/// What starts a directive in a comment's text, after the `#` and any
/// whitespace.
const DIRECTIVE_PREFIX: &str = "rubycritic:";
const DISABLE: &str = "disable";
const ENABLE: &str = "enable";
/// The name that covers every smell.
const ALL: &str = "all";

/// The lines of one file the comments in it disable, by smell name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DisableComments {
    disabled_lines: Vec<DisabledLines>,
}

/// The lines, `first_line` to `last_line` included, where the smells with
/// `name` are disabled.
#[derive(Clone, Debug, PartialEq)]
struct DisabledLines {
    name: String,
    first_line: i64,
    last_line: i64,
}

/// One `# rubycritic:disable` or `# rubycritic:enable` comment.
struct Directive {
    line: i64,
    disable: bool,
    /// Whether code precedes the comment on its line.
    after_code: bool,
    names: Vec<String>,
}

impl DisableComments {
    /// The lines the comments in `source`, the text of the file at `path`,
    /// disable. Raises for a comment that starts `# rubycritic:` and is not
    /// a `disable` or `enable` comment, or that names an unknown smell.
    pub fn parse(source: &[u8], path: &str) -> Result<Self> {
        let mut disable_comments = DisableComments::default();
        let mut open_first_lines: IndexMap<String, i64> = IndexMap::new();
        for directive in directives_in(source, path)? {
            match (directive.disable, directive.after_code) {
                (true, true) => {
                    for name in directive.names {
                        disable_comments.push(name, directive.line, directive.line);
                    }
                }
                (true, false) => {
                    for name in directive.names {
                        open_first_lines.entry(name).or_insert(directive.line);
                    }
                }
                (false, _) => {
                    let ended: Vec<String> = if directive.names.iter().any(|name| name == ALL) {
                        open_first_lines.keys().cloned().collect()
                    } else {
                        directive.names
                    };
                    for name in ended {
                        if let Some(first_line) = open_first_lines.shift_remove(&name) {
                            disable_comments.push(name, first_line, directive.line - 1);
                        }
                    }
                }
            }
        }
        for (name, first_line) in open_first_lines {
            disable_comments.push(name, first_line, i64::MAX);
        }
        Ok(disable_comments)
    }

    fn push(&mut self, name: String, first_line: i64, last_line: i64) {
        self.disabled_lines.push(DisabledLines {
            name,
            first_line,
            last_line,
        });
    }

    /// Whether the comments disable `smell` in the file at `path`: it has
    /// at least one location in that file, and every one of them is on a
    /// disabled line. Its locations in other files are not looked at.
    pub fn smell_disabled(&self, smell: &Smell, path: &str) -> bool {
        let mut lines = smell
            .locations
            .iter()
            .filter(|location| location.pathname == path)
            .map(|location| location.line)
            .peekable();
        lines.peek().is_some()
            && lines.all(|line| self.line_disabled(smell.analyser, &smell.smell_type, line))
    }

    /// Whether the comments disable the smell `analyser` found with
    /// `smell_type` on `line`.
    pub fn line_disabled(&self, analyser: Analyser, smell_type: &str, line: i64) -> bool {
        let smell_name = format!("{}/{smell_type}", analyser.name());
        self.disabled_lines.iter().any(|disabled_lines| {
            (disabled_lines.first_line..=disabled_lines.last_line).contains(&line)
                && [ALL, analyser.name(), smell_name.as_str()]
                    .contains(&disabled_lines.name.as_str())
        })
    }
}

/// The directives among the comments in `source`, in source order. Prism
/// does not parse a file that never mentions `rubycritic:`.
fn directives_in(source: &[u8], path: &str) -> Result<Vec<Directive>> {
    if !source
        .windows(DIRECTIVE_PREFIX.len())
        .any(|window| window == DIRECTIVE_PREFIX.as_bytes())
    {
        return Ok(Vec::new());
    }
    let lines: Vec<&[u8]> = source.split(|&byte| byte == b'\n').collect();
    let mut directives = Vec::new();
    for comment in comments_in(source) {
        if let Some(directive) = parse_comment(&comment, &lines, path)? {
            directives.push(directive);
        }
    }
    Ok(directives)
}

/// The directive in `comment`, if its text starts with `#`, any
/// whitespace, then `rubycritic:`.
fn parse_comment(comment: &Comment, lines: &[&[u8]], path: &str) -> Result<Option<Directive>> {
    let after_hash = comment
        .text
        .strip_prefix('#')
        .unwrap_or(&comment.text)
        .trim_start();
    let Some(after_prefix) = after_hash.strip_prefix(DIRECTIVE_PREFIX) else {
        return Ok(None);
    };
    let location = format!("{path}:{}", comment.line);
    let (mode, names_text) = after_prefix
        .split_once(char::is_whitespace)
        .unwrap_or((after_prefix, ""));
    let disable = match mode {
        DISABLE => true,
        ENABLE => false,
        _ => {
            return Err(argument_error(format!(
                "Unknown comment \"{DIRECTIVE_PREFIX}{mode}\" in {location}; expected {DIRECTIVE_PREFIX}{DISABLE} or \
                 {DIRECTIVE_PREFIX}{ENABLE}"
            )))
        }
    };
    let names = parse_names(names_text, &location)?;
    if names.is_empty() {
        return Err(argument_error(format!(
            "{DIRECTIVE_PREFIX}{mode} in {location} names no smells"
        )));
    }
    Ok(Some(Directive {
        line: comment.line as i64,
        disable,
        after_code: after_code(lines, comment),
        names,
    }))
}

/// The comma-separated names in `text`, each `all` or a smell's name.
fn parse_names(text: &str, location: &str) -> Result<Vec<String>> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    text.split(',')
        .map(str::trim)
        .map(|name| {
            if name != ALL {
                check_smell_name(name, location)?;
            }
            Ok(name.to_string())
        })
        .collect()
}

/// Whether anything but whitespace precedes the comment on its line.
fn after_code(lines: &[&[u8]], comment: &Comment) -> bool {
    let line = lines.get(comment.line - 1).copied().unwrap_or_default();
    line[..comment.column.min(line.len())]
        .iter()
        .any(|byte| !byte.is_ascii_whitespace() && *byte != b'\x0b')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Location, SmellStatus};
    use crate::error::Error;

    const PATH: &str = "lib/a.rb";

    fn parse(source: &str) -> DisableComments {
        DisableComments::parse(source.as_bytes(), PATH).unwrap()
    }

    fn message(source: &str) -> String {
        match DisableComments::parse(source.as_bytes(), PATH) {
            Err(Error::Exception { class, message }) if class == "ArgumentError" => message,
            other => panic!("expected an ArgumentError, got {other:?}"),
        }
    }

    /// The lines from 1 to `last_line` where the comments disable the smell.
    fn disabled_lines(
        comments: &DisableComments,
        analyser: Analyser,
        smell_type: &str,
        last_line: i64,
    ) -> Vec<i64> {
        (1..=last_line)
            .filter(|&line| comments.line_disabled(analyser, smell_type, line))
            .collect()
    }

    fn smell(analyser: Analyser, smell_type: &str, locations: &[(&str, i64)]) -> Smell {
        Smell {
            context: "A#b".to_string(),
            cost: 0,
            locations: locations
                .iter()
                .map(|&(path, line)| Location::new(path, line))
                .collect(),
            message: String::new(),
            score: None,
            status: SmellStatus::New,
            smell_type: smell_type.to_string(),
            analyser,
        }
    }

    #[test]
    fn a_comment_on_its_own_line_disables_until_enable() {
        let comments = parse("a\n  # rubycritic:disable Flog/HighComplexity\nb\nc\n# rubycritic:enable Flog/HighComplexity\nd\n");
        assert_eq!(
            disabled_lines(&comments, Analyser::Flog, "HighComplexity", 6),
            [2, 3, 4]
        );
        assert_eq!(
            disabled_lines(&comments, Analyser::Flog, "VeryHighComplexity", 6),
            [] as [i64; 0]
        );
    }

    #[test]
    fn a_comment_on_its_own_line_disables_until_the_end_of_the_file() {
        let comments = parse("a\n# rubycritic:disable Reek\nb\n");
        assert_eq!(
            disabled_lines(&comments, Analyser::Reek, "FeatureEnvy", 3),
            [2, 3]
        );
        assert!(comments.line_disabled(Analyser::Reek, "UtilityFunction", 1_000));
        assert!(!comments.line_disabled(Analyser::Flog, "HighComplexity", 3));
    }

    #[test]
    fn a_comment_after_code_disables_its_line_only() {
        let comments =
            parse("a\ndef b(c) # rubycritic:disable Reek/UtilityFunction, Flog\n  c.to_s\nend\n");
        assert_eq!(
            disabled_lines(&comments, Analyser::Reek, "UtilityFunction", 4),
            [2]
        );
        assert_eq!(
            disabled_lines(&comments, Analyser::Flog, "HighComplexity", 4),
            [2]
        );
        assert_eq!(
            disabled_lines(&comments, Analyser::Reek, "FeatureEnvy", 4),
            [] as [i64; 0]
        );
    }

    #[test]
    fn all_covers_every_smell() {
        let comments = parse("# rubycritic:disable all\na\n# rubycritic:enable all\nb\n");
        assert_eq!(
            disabled_lines(&comments, Analyser::Flay, "DuplicateCode", 4),
            [1, 2]
        );
        assert_eq!(
            disabled_lines(&comments, Analyser::Reek, "FeatureEnvy", 4),
            [1, 2]
        );
    }

    #[test]
    fn enable_all_ends_every_name() {
        let comments =
            parse("# rubycritic:disable Flog, Reek/FeatureEnvy\na\n# rubycritic:enable all\nb\n");
        assert_eq!(
            disabled_lines(&comments, Analyser::Flog, "HighComplexity", 4),
            [1, 2]
        );
        assert_eq!(
            disabled_lines(&comments, Analyser::Reek, "FeatureEnvy", 4),
            [1, 2]
        );
    }

    #[test]
    fn enable_ends_only_the_names_it_gives() {
        let comments = parse("# rubycritic:disable Flog,Reek\na\n# rubycritic:enable Reek\nb\n");
        assert_eq!(
            disabled_lines(&comments, Analyser::Flog, "HighComplexity", 4),
            [1, 2, 3, 4]
        );
        assert_eq!(
            disabled_lines(&comments, Analyser::Reek, "FeatureEnvy", 4),
            [1, 2]
        );
    }

    #[test]
    fn comments_inside_strings_and_other_comments_are_not_directives() {
        assert_eq!(
            parse("x = \"# rubycritic:disable Flg\"\n# see rubycritic:disable Flg\n"),
            DisableComments::default()
        );
        assert_eq!(parse("a = 1 # no directive\n"), DisableComments::default());
    }

    #[test]
    fn an_unknown_name_raises() {
        assert_eq!(
            message("a\n# rubycritic:disable Flog/HighComplexit\n"),
            "Unknown smell \"Flog/HighComplexit\" in lib/a.rb:2\nDid you mean?  Flog/HighComplexity\n               Flog/VeryHighComplexity"
        );
        assert!(message("x # rubycritic:enable Reek, Flg\n")
            .starts_with("Unknown smell \"Flg\" in lib/a.rb:1"));
        assert!(message("# rubycritic:disable Flog because\n")
            .starts_with("Unknown smell \"Flog because\""));
    }

    #[test]
    fn a_comment_that_is_not_disable_or_enable_raises() {
        assert_eq!(
            message("# rubycritic:disabled Flog\n"),
            "Unknown comment \"rubycritic:disabled\" in lib/a.rb:1; expected rubycritic:disable or rubycritic:enable"
        );
        assert_eq!(
            message("# rubycritic: disable Flog\n"),
            "Unknown comment \"rubycritic:\" in lib/a.rb:1; expected rubycritic:disable or rubycritic:enable"
        );
        assert_eq!(
            message("# rubycritic:disable\n"),
            "rubycritic:disable in lib/a.rb:1 names no smells"
        );
    }

    #[test]
    fn a_smell_is_disabled_when_every_location_in_the_file_is() {
        let comments = parse(
            "a\n# rubycritic:disable Reek/DuplicateMethodCall\nb\n# rubycritic:enable all\nc\n",
        );
        assert!(comments.smell_disabled(
            &smell(
                Analyser::Reek,
                "DuplicateMethodCall",
                &[(PATH, 2), (PATH, 3)]
            ),
            PATH
        ));
        assert!(!comments.smell_disabled(
            &smell(
                Analyser::Reek,
                "DuplicateMethodCall",
                &[(PATH, 3), (PATH, 5)]
            ),
            PATH
        ));
    }

    #[test]
    fn only_the_locations_in_the_file_count() {
        let comments = parse("# rubycritic:disable Flay\na\n");
        let duplicate_code = smell(
            Analyser::Flay,
            "DuplicateCode",
            &[(PATH, 2), ("lib/b.rb", 9)],
        );
        assert!(comments.smell_disabled(&duplicate_code, PATH));
        assert!(!comments.smell_disabled(
            &smell(Analyser::Flay, "DuplicateCode", &[("lib/b.rb", 2)]),
            PATH
        ));
    }
}

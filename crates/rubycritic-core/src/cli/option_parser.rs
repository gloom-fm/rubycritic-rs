//! The parts of OptionParser 0.4.0 (Ruby 3.3) that `Cli::Options::Argv`
//! uses: `parse!` over a stack of switch lists, long-option completion,
//! clustered short options, `PlacedArgument`, `RequiredArgument` and
//! `NoArgument` switches, a completing list of argument values, and the
//! `ParseError` messages with DidYouMean suggestions.

use super::did_you_mean;
use crate::error::Error;

/// How a switch takes its argument (`Switch::NoArgument`,
/// `Switch::RequiredArgument`, `Switch::PlacedArgument`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgumentStyle {
    /// `--name`.
    NoArgument,
    /// `--name ARG`: the next word is taken even when it starts with `-`.
    RequiredArgument,
    /// `--name [ARG]`: the next word is taken unless it starts with `-` and
    /// is not `-` alone.
    PlacedArgument,
}

/// What a switch's argument must match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgumentPattern {
    /// Any text (OptionParser's default `/.*/m`).
    Any,
    /// One of these words, or an abbreviation of exactly one of them
    /// (a `CompletingHash` built from an Array of Symbols). The value
    /// passed on is the completed word.
    Completing(&'static [&'static str]),
}

/// A switch the caller defined.
#[derive(Clone, Copy, Debug)]
pub struct Switch<T> {
    pub action: T,
    pub style: ArgumentStyle,
    pub pattern: ArgumentPattern,
}

/// What a name in a list maps to.
#[derive(Clone, Copy, Debug)]
enum Target<T> {
    Switch(Switch<T>),
    /// `DefaultList.long['']`: `--` ends option parsing.
    Terminate,
    /// `DefaultList.short['-']`, which does nothing.
    Nothing,
}

impl<T: Copy> Target<T> {
    fn style(&self) -> ArgumentStyle {
        match self {
            Target::Switch(switch) => switch.style,
            Target::Terminate | Target::Nothing => ArgumentStyle::NoArgument,
        }
    }

    fn pattern(&self) -> ArgumentPattern {
        match self {
            Target::Switch(switch) => switch.pattern,
            Target::Terminate | Target::Nothing => ArgumentPattern::Any,
        }
    }
}

/// One `OptionParser::List`: short and long names in insertion order.
#[derive(Clone, Debug)]
pub struct List<T> {
    short: Vec<(String, Target<T>)>,
    long: Vec<(String, Target<T>)>,
}

impl<T: Copy> Default for List<T> {
    fn default() -> Self {
        List {
            short: Vec::new(),
            long: Vec::new(),
        }
    }
}

impl<T: Copy> List<T> {
    /// `List#append`: a name already in the list keeps its position and
    /// maps to the new switch.
    pub fn append(&mut self, short: Option<&str>, long: Option<&str>, switch: Switch<T>) {
        if let Some(short) = short {
            insert(&mut self.short, short, Target::Switch(switch));
        }
        if let Some(long) = long {
            insert(&mut self.long, long, Target::Switch(switch));
        }
    }

    fn names(&self, kind: NameKind) -> &[(String, Target<T>)] {
        match kind {
            NameKind::Short => &self.short,
            NameKind::Long => &self.long,
        }
    }
}

fn insert<T>(entries: &mut Vec<(String, Target<T>)>, name: &str, target: Target<T>) {
    match entries.iter_mut().find(|(existing, _)| existing == name) {
        Some(entry) => entry.1 = target,
        None => entries.push((name.to_string(), target)),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NameKind {
    Short,
    Long,
}

/// `OptionParser::ParseError` and its subclasses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub kind: ParseErrorKind,
    /// `args`, after `set_option`.
    pub args: Vec<String>,
    /// `additional[@arg0]`: the DidYouMean suggestions, or empty.
    pub additional: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseErrorKind {
    InvalidOption,
    AmbiguousOption,
    NeedlessArgument,
    MissingArgument,
    InvalidArgument,
    AmbiguousArgument,
}

impl ParseErrorKind {
    fn reason(self) -> &'static str {
        match self {
            ParseErrorKind::InvalidOption => "invalid option",
            ParseErrorKind::AmbiguousOption => "ambiguous option",
            ParseErrorKind::NeedlessArgument => "needless argument",
            ParseErrorKind::MissingArgument => "missing argument",
            ParseErrorKind::InvalidArgument => "invalid argument",
            ParseErrorKind::AmbiguousArgument => "ambiguous argument",
        }
    }

    fn class_name(self) -> &'static str {
        match self {
            ParseErrorKind::InvalidOption => "OptionParser::InvalidOption",
            ParseErrorKind::AmbiguousOption => "OptionParser::AmbiguousOption",
            ParseErrorKind::NeedlessArgument => "OptionParser::NeedlessArgument",
            ParseErrorKind::MissingArgument => "OptionParser::MissingArgument",
            ParseErrorKind::InvalidArgument => "OptionParser::InvalidArgument",
            ParseErrorKind::AmbiguousArgument => "OptionParser::AmbiguousArgument",
        }
    }
}

impl ParseError {
    fn new(kind: ParseErrorKind, args: Vec<String>) -> Self {
        ParseError {
            kind,
            args,
            additional: String::new(),
        }
    }

    /// `set_option(opt, eq)`: replaces the first argument with the option
    /// when `eq`, and puts the option in front otherwise.
    fn set_option(mut self, option: &str, eq: bool) -> Self {
        if eq && !self.args.is_empty() {
            self.args[0] = option.to_string();
        } else {
            self.args.insert(0, option.to_string());
        }
        self
    }

    /// `message`: `"#{reason}: #{args.join(' ')}#{additional}"`.
    pub fn message(&self) -> String {
        format!(
            "{}: {}{}",
            self.kind.reason(),
            self.args.join(" "),
            self.additional
        )
    }

    /// Only `OptionParser::InvalidOption` is rescued by
    /// `Cli::Application#execute`; every other parse error is uncaught.
    pub fn into_error(self) -> Error {
        match self.kind {
            ParseErrorKind::InvalidOption => Error::InvalidOption(self.message()),
            kind => Error::Exception {
                class: kind.class_name().to_string(),
                message: self.message(),
            },
        }
    }
}

/// How parsing goes on after a non-option argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// `permute!`: non-option arguments are collected and parsing goes on.
    Permute,
    /// `order!` (with `POSIXLY_CORRECT` set): the first non-option argument
    /// ends option parsing.
    Order,
}

/// An `OptionParser` whose stack is `[DefaultList, lists...]`, searched
/// from the last list to `DefaultList`.
pub struct OptionParser<T> {
    /// Searched first to last; `DefaultList` is added at the end.
    lists: Vec<List<T>>,
}

impl<T: Copy> OptionParser<T> {
    /// `lists` in search order (the most recently pushed first).
    pub fn new(mut lists: Vec<List<T>>) -> Self {
        let default_list = List {
            short: vec![("-".to_string(), Target::Nothing)],
            long: vec![(String::new(), Target::Terminate)],
        };
        lists.push(default_list);
        OptionParser { lists }
    }

    /// `parse!`: calls `on_switch` with each switch's action and converted
    /// argument as it is parsed, and returns the arguments left.
    pub fn parse(
        &self,
        mut argv: Vec<String>,
        mode: Mode,
        mut on_switch: impl FnMut(T, Option<String>) -> Result<(), Error>,
    ) -> Result<Vec<String>, Error> {
        argv.reverse(); // so that `argv.shift` is `pop`
        let mut non_options = Vec::new();
        while let Some(arg) = argv.pop() {
            let target_and_value = if let Some(body) = arg.strip_prefix("--") {
                self.parse_long(&arg, body, &mut argv)
                    .map_err(ParseError::into_error)?
            } else if arg.starts_with('-') && arg.chars().count() > 1 {
                self.parse_short(&arg, &mut argv)
                    .map_err(ParseError::into_error)?
            } else {
                match mode {
                    Mode::Permute => {
                        non_options.push(arg);
                        continue;
                    }
                    Mode::Order => {
                        argv.push(arg);
                        break;
                    }
                }
            };
            match target_and_value {
                (Target::Switch(switch), value) => on_switch(switch.action, value)?,
                (Target::Terminate, _) => break,
                (Target::Nothing, _) => {}
            }
        }
        argv.reverse();
        non_options.extend(argv);
        Ok(non_options)
    }

    /// The `when /\A--([^=]*)(?:=(.*))?/m` branch.
    fn parse_long(
        &self,
        arg: &str,
        body: &str,
        argv: &mut Vec<String>,
    ) -> Result<(Target<T>, Option<String>), ParseError> {
        let (name, rest) = match body.split_once('=') {
            Some((name, rest)) => (name.replace('_', "-"), Some(rest)),
            None => (body.replace('_', "-"), None),
        };
        let target = self
            .complete(NameKind::Long, &name, true)
            .map_err(|error| error.set_option(arg, true))?;
        let parsed = parse_switch(&target, rest, argv, true)
            .map_err(|error| error.set_option(arg, rest.is_some()))?;
        Ok((target, parsed.value))
    }

    /// The `when /\A-(.)((=).*|.+)?/m` branch.
    fn parse_short(
        &self,
        arg: &str,
        argv: &mut Vec<String>,
    ) -> Result<(Target<T>, Option<String>), ParseError> {
        let mut chars = arg[1..].chars();
        let name = chars
            .next()
            .expect("a short option has a character after the dash")
            .to_string();
        let rest = Some(chars.as_str()).filter(|rest| !rest.is_empty());
        let mut eq = rest.is_some_and(|rest| rest.starts_with('='));

        let target = match self.search(NameKind::Short, &name) {
            Some(target) => target,
            // A short name is one character, so completing it among the
            // short names finds nothing the exact search did not; OptionParser
            // then completes it among the long names.
            None => {
                let target = self
                    .complete(NameKind::Long, &name, false)
                    .map_err(|error| error.set_option(arg, true))?;
                eq = eq || rest.is_none();
                target
            }
        };
        let long_arg = arg.chars().count() > 2;
        let parsed = parse_switch(&target, rest, argv, eq)
            .map_err(|error| error.set_option(arg, long_arg))?;
        if let Some(left) = parsed.left_over {
            match rest {
                None => argv.push(left),
                Some(_) => {
                    let clustered = format!("-{}", left.trim_start_matches('-'));
                    if clustered != "-" {
                        argv.push(clustered);
                    }
                }
            }
        }
        Ok((target, parsed.value))
    }

    /// `search(id, key)`: the exact name, in the first list that has it.
    fn search(&self, kind: NameKind, name: &str) -> Option<Target<T>> {
        self.lists.iter().find_map(|list| {
            list.names(kind)
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, target)| *target)
        })
    }

    /// `complete(typ, opt, icase)`: the exact name, or else the only name
    /// the abbreviation completes to in the first list with any.
    fn complete(
        &self,
        kind: NameKind,
        name: &str,
        ignore_case: bool,
    ) -> Result<Target<T>, ParseError> {
        if let Some(target) = self.search(kind, name) {
            return Ok(target);
        }
        for list in &self.lists {
            match complete_in(list.names(kind), name, ignore_case) {
                Completion::Found(target) => return Ok(target),
                Completion::None => continue,
                Completion::Ambiguous => {
                    return Err(self.with_suggestions(ParseErrorKind::AmbiguousOption, name))
                }
            }
        }
        Err(self.with_suggestions(ParseErrorKind::InvalidOption, name))
    }

    /// The error with `additional_message(:long, opt)`: OptionParser asks
    /// DidYouMean for long names close to `opt`, also after a short option.
    fn with_suggestions(&self, kind: ParseErrorKind, name: &str) -> ParseError {
        let mut dictionary: Vec<&str> = Vec::new();
        for list in &self.lists {
            dictionary.extend(list.long.iter().map(|(key, _)| key.as_str()));
        }
        let corrections = did_you_mean::correct(&dictionary, name);
        // `all_candidates & corrections`: dictionary order, without repeats.
        let mut suggestions: Vec<String> = Vec::new();
        for word in &dictionary {
            if corrections.iter().any(|correction| correction == word)
                && !suggestions.iter().any(|seen| seen == word)
            {
                suggestions.push((*word).to_string());
            }
        }
        ParseError {
            kind,
            args: vec![name.to_string()],
            additional: did_you_mean::message_for(&suggestions),
        }
    }
}

/// What a switch's `parse` gives back.
struct ParsedSwitch {
    /// The text OptionParser puts back on `argv` (`opt`).
    left_over: Option<String>,
    /// The converted argument passed to the switch's block.
    value: Option<String>,
}

/// `Switch#parse(arg, argv) { |*exc| raise(*exc) if raise_on_mismatch }`.
fn parse_switch<T: Copy>(
    target: &Target<T>,
    arg: Option<&str>,
    argv: &mut Vec<String>,
    raise_on_mismatch: bool,
) -> Result<ParsedSwitch, ParseError> {
    match target.style() {
        ArgumentStyle::NoArgument => match arg {
            Some(arg) if raise_on_mismatch => Err(ParseError::new(
                ParseErrorKind::NeedlessArgument,
                vec![arg.to_string()],
            )),
            arg => Ok(ParsedSwitch {
                left_over: arg.map(str::to_string),
                value: None,
            }),
        },
        ArgumentStyle::RequiredArgument => {
            let text = match arg {
                Some(arg) => arg.to_string(),
                None => argv
                    .pop()
                    .ok_or_else(|| ParseError::new(ParseErrorKind::MissingArgument, Vec::new()))?,
            };
            match match_argument(target.pattern(), &text)? {
                Some(value) => Ok(ParsedSwitch {
                    left_over: None,
                    value: Some(value),
                }),
                None => Err(ParseError::new(ParseErrorKind::InvalidArgument, vec![text])),
            }
        }
        ArgumentStyle::PlacedArgument => {
            let text = match arg {
                Some(arg) => arg.to_string(),
                None => match argv.last() {
                    Some(next) if !starts_like_an_option(next) => next.clone(),
                    _ => {
                        return Ok(ParsedSwitch {
                            left_over: None,
                            value: None,
                        })
                    }
                },
            };
            match match_argument(target.pattern(), &text)? {
                Some(value) => {
                    if arg.is_none() {
                        argv.pop();
                    }
                    Ok(ParsedSwitch {
                        left_over: None,
                        value: Some(value),
                    })
                }
                None if raise_on_mismatch => {
                    Err(ParseError::new(ParseErrorKind::InvalidArgument, vec![text]))
                }
                // `parse_arg` returns the text and an empty match, so the
                // word taken from `argv` goes back to it, and the block gets
                // `nil`.
                None => {
                    if arg.is_none() {
                        argv.pop();
                        Ok(ParsedSwitch {
                            left_over: Some(text),
                            value: None,
                        })
                    } else {
                        Ok(ParsedSwitch {
                            left_over: None,
                            value: None,
                        })
                    }
                }
            }
        }
    }
}

/// `/\A-./`: `-` followed by any character but a newline.
fn starts_like_an_option(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next() == Some('-') && chars.next().is_some_and(|c| c != '\n')
}

/// `pattern.match(arg)`: the converted value, or `None` when it does not
/// match. `CompletingHash#match` raises `AmbiguousArgument` itself.
fn match_argument(pattern: ArgumentPattern, text: &str) -> Result<Option<String>, ParseError> {
    match pattern {
        ArgumentPattern::Any => Ok(Some(text.to_string())),
        ArgumentPattern::Completing(words) => {
            if let Some(word) = words.iter().find(|word| **word == text) {
                return Ok(Some((*word).to_string()));
            }
            let entries: Vec<(String, &str)> =
                words.iter().map(|word| (word.to_string(), *word)).collect();
            let matching: Vec<&(String, &str)> = entries
                .iter()
                .filter(|(word, _)| completion_matches(text, word, false))
                .collect();
            match resolve(&matching) {
                Completion::Found(index) => Ok(Some(matching[index].1.to_string())),
                Completion::None => Ok(None),
                Completion::Ambiguous => Err(ParseError::new(
                    ParseErrorKind::AmbiguousArgument,
                    vec![text.to_string()],
                )),
            }
        }
    }
}

enum Completion<R> {
    Found(R),
    None,
    Ambiguous,
}

/// `Completion#complete` over one list's names.
fn complete_in<T: Copy>(
    names: &[(String, Target<T>)],
    key: &str,
    ignore_case: bool,
) -> Completion<Target<T>> {
    let matching: Vec<&(String, Target<T>)> = names
        .iter()
        .filter(|(name, _)| completion_matches(key, name, ignore_case))
        .collect();
    match resolve(&matching) {
        Completion::Found(index) => Completion::Found(matching[index].1),
        Completion::None => Completion::None,
        Completion::Ambiguous => Completion::Ambiguous,
    }
}

/// The candidates sorted by name length: the shortest wins when every
/// other candidate starts with it, and any other pair is ambiguous. (Two
/// names never map to the same switch in RubyCritic's lists, so
/// `Completion#complete`'s `next if sw == v` never applies.)
fn resolve<V>(matching: &[&(String, V)]) -> Completion<usize> {
    let Some((shortest, _)) = matching
        .iter()
        .enumerate()
        .min_by_key(|(_, (name, _))| name.len())
    else {
        return Completion::None;
    };
    let shortest_name = &matching[shortest].0;
    if matching
        .iter()
        .all(|(name, _)| name.starts_with(shortest_name.as_str()))
    {
        Completion::Found(shortest)
    } else {
        Completion::Ambiguous
    }
}

/// Whether `name` matches `Completion.regexp(key, icase)`:
/// `\A` + the key with each run of word characters followed by `\w*`.
/// Each `\w*` stops at the next non-word character the key requires, so
/// the match needs no backtracking.
fn completion_matches(key: &str, name: &str, ignore_case: bool) -> bool {
    let name: Vec<char> = name.chars().collect();
    let mut position = 0;
    let mut key_chars = key.chars().peekable();
    while let Some(c) = key_chars.next() {
        let Some(&name_char) = name.get(position) else {
            return false;
        };
        let same = if ignore_case {
            name_char.eq_ignore_ascii_case(&c)
        } else {
            name_char == c
        };
        if !same {
            return false;
        }
        position += 1;
        let ends_word_run =
            is_word_char(c) && !key_chars.peek().is_some_and(|next| is_word_char(*next));
        if ends_word_run {
            while name.get(position).is_some_and(|c| is_word_char(*c)) {
                position += 1;
            }
        }
    }
    true
}

/// Ruby's `\w`: ASCII letters, digits and `_`.
fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_regexp_matches_abbreviations() {
        assert!(completion_matches("no-brow", "no-browser", true));
        assert!(completion_matches(
            "dedup-sym",
            "deduplicate-symlinks",
            true
        ));
        assert!(completion_matches("m-d", "maximum-decrease", true));
        assert!(!completion_matches("m-d", "mode-ci", true));
        assert!(completion_matches("PATH", "path", true));
        assert!(!completion_matches("PATH", "path", false));
        assert!(completion_matches("", "path", true));
        assert!(completion_matches(
            "*-completion-b",
            "*-completion-bash",
            false
        ));
        assert!(!completion_matches("pathx", "path", true));
    }
}

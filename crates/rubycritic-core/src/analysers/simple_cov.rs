//! The part of SimpleCov 1.3.2 that `Analyser::Coverage` uses: it reads
//! `.resultset.json`, builds `SimpleCov::Result.from_hash(resultset)`, and
//! asks the source file at `File.join(SimpleCov.root, path)` for its
//! `covered_percent`.
//!
//! `require 'simplecov'` loads the default profiles, which skip a file when
//! its path is under `vendor/bundle/`, starts with `.`, is outside
//! `SimpleCov.root`, or is under `test/`, `features/`, `spec/` or
//! `autotest/`. `.simplecov` and `~/.simplecov` are not loaded (see
//! DIVERGENCES.md), so no other filter applies.

use std::ffi::OsStr;
use std::fs::File;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::error::{Error, Result};
use crate::ruby_file::{expand_path, file_join};
use crate::ruby_json_parse::{self, JsonValue};

/// `RESULTSET_FILENAME`.
const RESULTSET_FILENAME: &str = ".resultset.json";

/// `SimpleCov.current_nocov_token`, never configured here.
const NOCOV_TOKEN: &str = "nocov";

/// `SimpleCov::Result`: the files of one test suite's run that exist and
/// that no filter skips, sorted by file name.
pub struct SimpleCovResult {
    /// `SimpleCov.root`.
    root: String,
    files: Vec<SourceFile>,
}

/// What reading the resultset produced: `results.first`, and the lines
/// `parse_resultset` printed.
pub struct Loaded {
    pub result: Option<SimpleCovResult>,
    pub stdout: Vec<Vec<u8>>,
}

impl SimpleCovResult {
    /// `results.first`, from `File.join(SimpleCov.coverage_path,
    /// RESULTSET_FILENAME)`. `root` is `SimpleCov.root` (the working
    /// directory) and `coverage_dir` is `Config.coverage_path`, which sets
    /// `SimpleCov.coverage_dir` when given.
    pub fn load(root: &str, coverage_dir: Option<&str>) -> Result<Loaded> {
        let coverage_path = expand_path(coverage_dir.unwrap_or("coverage"));
        let resultset_path = file_join(&coverage_path, RESULTSET_FILENAME);
        let mut stdout = Vec::new();
        let resultset = match stored_data(&resultset_path)? {
            None => JsonValue::Hash(Vec::new()),
            Some(data) => parse_resultset(&data, &mut stdout)?,
        };
        let mut results = from_hash(&resultset, root)?;
        let result = if results.is_empty() {
            None
        } else {
            Some(results.swap_remove(0))
        };
        Ok(Loaded { result, stdout })
    }

    /// `source_files.detect { |file| file.filename == needle }` with
    /// `needle = File.join(SimpleCov.root, path)`, then its
    /// `covered_percent`.
    pub fn covered_percent(&self, module_path: &str) -> Result<Option<f64>> {
        let needle = file_join(&self.root, module_path);
        match self
            .files
            .iter()
            .find(|file| file.filename == needle.as_bytes())
        {
            None => Ok(None),
            Some(file) => file.covered_percent().map(Some),
        }
    }
}

/// `stored_data`: the resultset's contents, or `None` when the file is
/// missing or shorter than two characters. When `.resultset.json.lock`
/// exists, the read holds an exclusive lock on it
/// (`synchronize_resultset`).
fn stored_data(resultset_path: &str) -> Result<Option<Vec<u8>>> {
    let writelock_path = format!("{resultset_path}.lock");
    let _lock = if Path::new(&writelock_path).exists() {
        Some(ExclusiveLock::acquire(&writelock_path)?)
    } else {
        None
    };

    if !Path::new(resultset_path).exists() {
        return Ok(None);
    }
    let data = std::fs::read(resultset_path)
        .map_err(|error| Error::io(&error, "rb_sysopen", resultset_path))?;
    if ruby_string_length(&data) < 2 {
        return Ok(None);
    }
    Ok(Some(data))
}

/// `File.open(resultset_writelock, 'w+') { |file| file.flock(File::LOCK_EX) }`,
/// released when dropped.
struct ExclusiveLock(File);

impl ExclusiveLock {
    fn acquire(path: &str) -> Result<Self> {
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)
            .map_err(|error| Error::io(&error, "rb_sysopen", path))?;
        flock(&file, libc::LOCK_EX).map_err(|error| Error::io(&error, "flock", path))?;
        Ok(ExclusiveLock(file))
    }
}

impl Drop for ExclusiveLock {
    fn drop(&mut self) {
        flock(&self.0, libc::LOCK_UN).ok();
    }
}

fn flock(file: &File, operation: libc::c_int) -> std::io::Result<()> {
    use std::os::fd::AsRawFd;
    // SAFETY: the descriptor belongs to `file`, which outlives the call.
    if unsafe { libc::flock(file.as_raw_fd(), operation) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// `String#length` of a UTF-8 string: each character, or each byte of an
/// invalid sequence, counts once.
fn ruby_string_length(bytes: &[u8]) -> usize {
    bytes
        .utf8_chunks()
        .map(|chunk| chunk.valid().chars().count() + chunk.invalid().len())
        .sum()
}

/// `parse_resultset`: `JSON.parse(data) || {}`, or `{}` after printing
/// `Error: Loading .resultset.json: #{message}` for a `JSON::ParserError`.
fn parse_resultset(data: &[u8], stdout: &mut Vec<Vec<u8>>) -> Result<JsonValue> {
    match ruby_json_parse::parse(data) {
        Ok(JsonValue::Nil | JsonValue::Bool(false)) => Ok(JsonValue::Hash(Vec::new())),
        Ok(value) => Ok(value),
        Err(error) if error.is_parser_error() => {
            let mut line = format!("Error: Loading {RESULTSET_FILENAME}: ").into_bytes();
            line.extend_from_slice(&error.message);
            stdout.push(line);
            Ok(JsonValue::Hash(Vec::new()))
        }
        Err(error) => Err(Error::exception(
            error.class_name,
            String::from_utf8_lossy(&error.message),
        )),
    }
}

/// `SimpleCov::Result.from_hash(resultset)`: one result per entry, each
/// built (and checked) in full, though only the first is used.
fn from_hash(resultset: &JsonValue, root: &str) -> Result<Vec<SimpleCovResult>> {
    each_pair(resultset, "map")?
        .into_iter()
        .map(|(_command_name, data)| {
            let coverage = fetch(data, "coverage")?;
            check_timestamp(fetch(data, "timestamp")?)?;
            check_tracked_files(index(data, "tracked_files"))?;
            build_result(coverage, root)
        })
        .collect()
}

/// The pairs a block with two parameters sees when `method` (`map` or
/// `filter_map`) iterates `value`: a Hash's key-value pairs, or each Array
/// element spread over the two parameters (`[a, b]` gives `a` and `b`; a
/// non-Array element gives itself and nil).
fn each_pair<'a>(value: &'a JsonValue, method: &str) -> Result<Vec<(JsonValue, &'a JsonValue)>> {
    const NIL: &JsonValue = &JsonValue::Nil;
    match value {
        JsonValue::Hash(pairs) => Ok(pairs
            .iter()
            .map(|(key, value)| (JsonValue::String(key.clone()), value))
            .collect()),
        JsonValue::Array(elements) => Ok(elements
            .iter()
            .map(|element| match element {
                JsonValue::Array(spread) => (
                    spread.first().cloned().unwrap_or(JsonValue::Nil),
                    spread.get(1).unwrap_or(NIL),
                ),
                other => (other.clone(), NIL),
            })
            .collect()),
        other => Err(no_method_error(method, other)),
    }
}

/// `data.fetch(key)`.
fn fetch<'a>(data: &'a JsonValue, key: &str) -> Result<&'a JsonValue> {
    match data {
        JsonValue::Hash(pairs) => pairs
            .iter()
            .find(|(candidate, _)| candidate == key.as_bytes())
            .map(|(_, value)| value)
            .ok_or_else(|| Error::exception("KeyError", format!("key not found: {key:?}"))),
        JsonValue::Array(_) => Err(Error::exception(
            "TypeError",
            "no implicit conversion of String into Integer",
        )),
        other => Err(no_method_error("fetch", other)),
    }
}

/// `data[key]` on a Hash (`fetch` has already ruled out anything else).
fn index<'a>(data: &'a JsonValue, key: &str) -> &'a JsonValue {
    match data {
        JsonValue::Hash(pairs) => pairs
            .iter()
            .find(|(candidate, _)| candidate == key.as_bytes())
            .map_or(&JsonValue::Nil, |(_, value)| value),
        _ => &JsonValue::Nil,
    }
}

/// `Time.at(timestamp)`, which takes only a number.
fn check_timestamp(timestamp: &JsonValue) -> Result<()> {
    match timestamp {
        JsonValue::Integer(_) | JsonValue::BigInteger(_) => Ok(()),
        JsonValue::Float(value) if value.is_finite() => Ok(()),
        JsonValue::Float(value) => Err(Error::exception(
            "FloatDomainError",
            if value.is_sign_negative() {
                "-Infinity"
            } else {
                "Infinity"
            },
        )),
        other => Err(Error::exception(
            "TypeError",
            format!(
                "can't convert {} into an exact number",
                inspect_or_class(other)
            ),
        )),
    }
}

/// `tracked_files.to_a`, which nil, an Array and a Hash answer.
fn check_tracked_files(tracked_files: &JsonValue) -> Result<()> {
    match tracked_files {
        JsonValue::Nil | JsonValue::Array(_) | JsonValue::Hash(_) => Ok(()),
        other => Err(no_method_error("to_a", other)),
    }
}

/// `Result.new(coverage)`: `SourceFileBuilder#call`, then the filters.
fn build_result(coverage: &JsonValue, root: &str) -> Result<SimpleCovResult> {
    let mut files = Vec::new();
    for (filename, file_coverage) in each_pair(coverage, "filter_map")? {
        let filename = match filename {
            JsonValue::String(filename) => filename,
            other => {
                return Err(Error::exception(
                    "TypeError",
                    format!(
                        "no implicit conversion of {} into String",
                        inspect_or_class(&other)
                    ),
                ))
            }
        };
        if filename.contains(&0) {
            return Err(Error::exception(
                "ArgumentError",
                "string contains null byte",
            ));
        }
        if !is_file(&filename) {
            continue;
        }
        let JsonValue::Hash(coverage_data) = file_coverage else {
            return Err(no_method_error("transform_keys", file_coverage));
        };
        files.push(SourceFile {
            filename,
            coverage_data: coverage_data.clone(),
            root: root.to_string(),
        });
    }
    files.sort_by(|a, b| a.filename.cmp(&b.filename));
    files.retain(|file| !file.skipped_by_default_profiles());
    Ok(SimpleCovResult {
        root: root.to_string(),
        files,
    })
}

/// `File.file?(filename)`.
fn is_file(filename: &[u8]) -> bool {
    Path::new(OsStr::from_bytes(filename)).is_file()
}

/// What Ruby names a value in `can't convert X` and `no implicit
/// conversion of X` messages: `nil`, `true` and `false` by name, anything
/// else by class.
fn inspect_or_class(value: &JsonValue) -> &'static str {
    match value {
        JsonValue::Nil => "nil",
        JsonValue::Bool(true) => "true",
        JsonValue::Bool(false) => "false",
        other => class_name(other),
    }
}

fn class_name(value: &JsonValue) -> &'static str {
    match value {
        JsonValue::Nil => "NilClass",
        JsonValue::Bool(true) => "TrueClass",
        JsonValue::Bool(false) => "FalseClass",
        JsonValue::Integer(_) | JsonValue::BigInteger(_) => "Integer",
        JsonValue::Float(_) => "Float",
        JsonValue::String(_) => "String",
        JsonValue::Array(_) => "Array",
        JsonValue::Hash(_) => "Hash",
    }
}

fn no_method_error(method: &str, receiver: &JsonValue) -> Error {
    Error::exception(
        "NoMethodError",
        format!(
            "undefined method '{method}' for an instance of {}",
            class_name(receiver)
        ),
    )
}

/// `SimpleCov::SourceFile`.
struct SourceFile {
    filename: Vec<u8>,
    coverage_data: Vec<(Vec<u8>, JsonValue)>,
    /// `SimpleCov.root`.
    root: String,
}

impl SourceFile {
    /// `bundler_filter`, `hidden_filter`, `root_filter` and
    /// `test_frameworks`, the profiles `require 'simplecov'` loads.
    fn skipped_by_default_profiles(&self) -> bool {
        self.under_vendor_bundle()
            || self.hidden()
            || self.outside_root()
            || self.under_test_framework_directory()
    }

    /// `bundler_filter`: `skip "/vendor/bundle/"`, a `StringFilter`
    /// matching `(?:\A|/)vendor/bundle/` in `project_filename`.
    fn under_vendor_bundle(&self) -> bool {
        let project_filename = self.project_filename();
        project_filename.starts_with(b"vendor/bundle/")
            || contains(project_filename, b"/vendor/bundle/")
    }

    /// `hidden_filter`: `skip(/\A\..*/)`.
    fn hidden(&self) -> bool {
        self.project_filename().starts_with(b".")
    }

    /// `root_filter`: `filename !~ UselessResultsRemover.root_regex`, the
    /// root with one trailing `/`, matched case-insensitively at the start.
    fn outside_root(&self) -> bool {
        let prefix = format!("{}/", self.root.strip_suffix('/').unwrap_or(&self.root));
        !starts_with_ignoring_case(&self.filename, &prefix)
    }

    /// `test_frameworks`: `skip %r{\A(test|features|spec|autotest)/}`.
    fn under_test_framework_directory(&self) -> bool {
        let project_filename = self.project_filename();
        [&b"test/"[..], b"features/", b"spec/", b"autotest/"]
            .iter()
            .any(|prefix| project_filename.starts_with(prefix))
    }

    /// `project_filename`: the file name without `SimpleCov.root` and then
    /// one leading `/` or `\`.
    fn project_filename(&self) -> &[u8] {
        let relative = self
            .filename
            .strip_prefix(self.root.as_bytes())
            .unwrap_or(&self.filename);
        relative
            .strip_prefix(b"/")
            .or_else(|| relative.strip_prefix(b"\\"))
            .unwrap_or(relative)
    }

    /// `covered_percent(:line)`: of the lines that are neither skipped nor
    /// without coverage, the share with a positive count; 100.0 when none
    /// is missed.
    fn covered_percent(&self) -> Result<f64> {
        let src = self.src()?;
        let line_coverage = self.line_coverage(src.len())?;
        let skipped = self.skipped_lines(&src);

        let mut covered = 0usize;
        let mut missed = 0usize;
        for (index, coverage) in line_coverage.iter().enumerate() {
            if skipped[index] {
                continue;
            }
            match coverage {
                LineCoverage::Never => {}
                LineCoverage::Count(true) => covered += 1,
                LineCoverage::Count(false) => missed += 1,
            }
        }
        if missed == 0 {
            return Ok(100.0);
        }
        Ok(covered as f64 * 100.0 / (covered + missed) as f64)
    }

    /// `SourceLoader.call(filename)`: the file's lines, each with its `\n`,
    /// invalid UTF-8 replaced.
    fn src(&self) -> Result<Vec<String>> {
        let path = OsStr::from_bytes(&self.filename);
        let bytes = std::fs::read(path).map_err(|error| {
            Error::io(
                &error,
                "rb_sysopen",
                &String::from_utf8_lossy(&self.filename),
            )
        })?;
        Ok(bytes
            .split_inclusive(|&byte| byte == b'\n')
            .map(|line| String::from_utf8_lossy(line).into_owned())
            .collect())
    }

    /// `LineBuilder#build_lines`: each source line's entry in
    /// `coverage_data["lines"]`, which `Line.new` accepts only as an
    /// Integer or nil.
    fn line_coverage(&self, line_count: usize) -> Result<Vec<LineCoverage>> {
        let lines = match self
            .coverage_data
            .iter()
            .find(|(key, _)| key == b"lines")
            .map(|(_, value)| value)
        {
            None | Some(JsonValue::Nil | JsonValue::Bool(false)) => &[][..],
            Some(JsonValue::Array(lines)) => lines.as_slice(),
            Some(other) => return Err(no_method_error("at", other)),
        };
        (0..line_count)
            .map(|index| match lines.get(index) {
                None | Some(JsonValue::Nil) => Ok(LineCoverage::Never),
                Some(JsonValue::Integer(count)) => Ok(LineCoverage::Count(*count > 0)),
                Some(JsonValue::BigInteger(digits)) => {
                    Ok(LineCoverage::Count(!digits.starts_with('-')))
                }
                Some(_) => Err(Error::exception(
                    "ArgumentError",
                    "Only Integer and nil accepted for coverage",
                )),
            })
            .collect()
    }

    /// Which lines `LineBuilder#mark_skipped` marks: the nocov chunks and
    /// the `:line` directive ranges (`skip_chunks_for(:line)`).
    fn skipped_lines(&self, src: &[String]) -> Vec<bool> {
        let mut skipped = vec![false; src.len()];
        let chunks = self
            .nocov_chunks(src)
            .into_iter()
            .chain(directive::disabled_line_ranges(src));
        for (first, last) in chunks {
            for line_number in first..=last.min(src.len()) {
                skipped[line_number - 1] = true;
            }
        }
        skipped
    }

    /// `SkipChunks#build_nocov_chunks`: the lines between each pair of
    /// `# :nocov:` lines, both included; an unpaired one runs to the last
    /// line. Warns, as SimpleCov does, that the token is deprecated.
    fn nocov_chunks(&self, src: &[String]) -> Vec<(usize, usize)> {
        let mut no_cov_lines: Vec<usize> = src
            .iter()
            .enumerate()
            .filter(|(_, line)| is_no_cov_line(line))
            .map(|(index, _)| index + 1)
            .collect();
        if let Some(first_line_number) = no_cov_lines.first() {
            let mut stderr = std::io::stderr();
            stderr.write_all(&self.filename).ok();
            writeln!(
                stderr,
                ":{first_line_number}: [DEPRECATION] `# :{NOCOV_TOKEN}:` is deprecated and will be removed in a future \
                 release. Replace with `# simplecov:disable` / `# simplecov:enable` block comments."
            )
            .ok();
        }
        if no_cov_lines.len() % 2 == 1 {
            no_cov_lines.push(src.len());
        }
        no_cov_lines
            .chunks(2)
            .map(|pair| (pair[0], pair[1]))
            .collect()
    }
}

/// A source line's coverage: none (`never?`), or a count, positive or not.
enum LineCoverage {
    Never,
    Count(bool),
}

/// `LinesClassifier.no_cov_line?`: `/^(\s*)#(\s*)(:nocov:)/`.
fn is_no_cov_line(line: &str) -> bool {
    let after_indent = line.trim_start_matches(is_ruby_space);
    let Some(comment) = after_indent.strip_prefix('#') else {
        return false;
    };
    comment
        .trim_start_matches(is_ruby_space)
        .starts_with(&format!(":{NOCOV_TOKEN}:"))
}

/// Ruby's `\s`: space, `\t`, `\n`, `\v`, `\f`, `\r`.
fn is_ruby_space(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\n' | '\u{b}' | '\u{c}' | '\r')
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

/// Whether `filename` starts with `prefix`, compared as `/\A#{prefix}/i`
/// compares: character by character, ignoring case.
fn starts_with_ignoring_case(filename: &[u8], prefix: &str) -> bool {
    let Ok(filename) = std::str::from_utf8(filename) else {
        return filename.len() >= prefix.len()
            && filename[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes());
    };
    let mut filename_characters = filename.chars();
    prefix.chars().all(|expected| {
        filename_characters
            .next()
            .is_some_and(|actual| actual.to_lowercase().eq(expected.to_lowercase()))
    })
}

/// `SimpleCov::Directive`: `# simplecov:disable` / `# simplecov:enable`
/// comments.
mod directive {
    /// `Directive.disabled_ranges(lines).fetch(:line)`: the line ranges
    /// the directives that name `line` (or no category) disable. A block
    /// `disable` runs to its `enable`, or to the last line; an inline one
    /// (after code on its line) disables that line alone.
    pub(super) fn disabled_line_ranges(lines: &[String]) -> Vec<(usize, usize)> {
        let mut ranges = Vec::new();
        let mut open_start: Option<usize> = None;
        for directive in directives_in(lines) {
            if !directive.applies_to_lines {
                continue;
            }
            match (directive.inline, directive.disable) {
                (true, true) => ranges.push((directive.line_number, directive.line_number)),
                (true, false) => {}
                (false, true) => {
                    open_start.get_or_insert(directive.line_number);
                }
                (false, false) => {
                    if let Some(start) = open_start.take() {
                        ranges.push((start, directive.line_number));
                    }
                }
            }
        }
        if let Some(start) = open_start {
            ranges.push((start, lines.len()));
        }
        ranges
    }

    struct Directive {
        line_number: usize,
        disable: bool,
        /// Whether its categories include `line`.
        applies_to_lines: bool,
        inline: bool,
    }

    /// `Directive.directives_in`: the directives among the file's
    /// comments, in source order; none when no line mentions `simplecov`.
    fn directives_in(lines: &[String]) -> Vec<Directive> {
        if !lines.iter().any(|line| line.contains("simplecov")) {
            return Vec::new();
        }
        comments_in(lines)
            .into_iter()
            .filter_map(|(line_number, column, text)| {
                parse_comment(lines, line_number, column, &text)
            })
            .collect()
    }

    /// `Directive.comments_in`: each comment's line, byte column and text.
    /// SimpleCov takes them from `Ripper.lex`; Prism finds the same `#`
    /// comments (`=begin` blocks are not among them in either).
    fn comments_in(lines: &[String]) -> Vec<(usize, usize, String)> {
        let source: String = lines
            .iter()
            .map(|line| {
                if line.ends_with('\n') {
                    line.clone()
                } else {
                    format!("{line}\n")
                }
            })
            .collect();
        crate::comments::comments_in(source.as_bytes())
            .into_iter()
            .map(|comment| (comment.line, comment.column, comment.text))
            .collect()
    }

    /// `Directive.parse_comment`: the directive `PATTERN` finds in the
    /// comment, if any.
    fn parse_comment(
        lines: &[String],
        line_number: usize,
        column: usize,
        text: &str,
    ) -> Option<Directive> {
        let found = find_directive(text)?;
        let applies_to_lines = found
            .categories
            .as_ref()
            .is_none_or(|categories| categories.iter().any(|category| category == "line"));
        Some(Directive {
            line_number,
            disable: found.disable,
            applies_to_lines,
            inline: is_inline(lines, line_number, column + found.start_in_characters),
        })
    }

    struct FoundDirective {
        /// `match.begin(0)`: where the match starts, in characters.
        start_in_characters: usize,
        disable: bool,
        /// The `categories` capture split on commas, or `None` without one.
        categories: Option<Vec<String>>,
    }

    /// The leftmost match of
    /// `/\#\s*simplecov\s*:\s*(?<mode>disable|enable)\b(?:\s+(?<categories>CATEGORIES)\b)?.*?\s*\z/x`.
    /// Comment text holds no line break, so the trailing `.*?\s*\z` always
    /// matches.
    fn find_directive(text: &str) -> Option<FoundDirective> {
        text.char_indices()
            .enumerate()
            .find_map(|(start_in_characters, (start, character))| {
                if character != '#' {
                    return None;
                }
                let rest = skip_spaces(&text[start + 1..]);
                let rest = skip_spaces(rest.strip_prefix("simplecov")?);
                let rest = skip_spaces(rest.strip_prefix(':')?);
                let (disable, rest) = if let Some(rest) = rest.strip_prefix("disable") {
                    (true, rest)
                } else {
                    (false, rest.strip_prefix("enable")?)
                };
                if !at_word_boundary(rest) {
                    return None;
                }
                Some(FoundDirective {
                    start_in_characters,
                    disable,
                    categories: categories(rest),
                })
            })
    }

    /// `(?:\s+(?<categories>CATEGORY(?:\s*,\s*CATEGORY)*)\b)?`: the longest
    /// list of categories followed by a word boundary, split with
    /// `split(/\s*,\s*/)`.
    fn categories(text: &str) -> Option<Vec<String>> {
        let after_space = skip_spaces(text);
        if after_space.len() == text.len() {
            return None;
        }
        let mut rest = after_space;
        let mut matched = Vec::new();
        let mut longest = None;
        loop {
            let (category, after_category) = category_at(rest)?;
            matched.push(category.to_string());
            if at_word_boundary(after_category) {
                longest = Some(matched.clone());
            }
            let after_comma = skip_spaces(after_category);
            let Some(after_comma) = after_comma.strip_prefix(',') else {
                break;
            };
            rest = skip_spaces(after_comma);
            if category_at(rest).is_none() {
                break;
            }
        }
        longest
    }

    /// `(?:line|branch|method)` at the start of `text`.
    fn category_at(text: &str) -> Option<(&'static str, &str)> {
        ["line", "branch", "method"]
            .into_iter()
            .find_map(|category| text.strip_prefix(category).map(|rest| (category, rest)))
    }

    /// `\b` after a word character: the next character is not one (Onigmo
    /// counts Unicode letters and digits as word characters here).
    fn at_word_boundary(rest: &str) -> bool {
        !rest
            .chars()
            .next()
            .is_some_and(|character| character.is_alphanumeric() || character == '_')
    }

    fn skip_spaces(text: &str) -> &str {
        text.trim_start_matches(super::is_ruby_space)
    }

    /// `Directive.inline?`: whether anything but whitespace precedes the
    /// directive on its line (`line.byteslice(0, column).lstrip.empty?`).
    fn is_inline(lines: &[String], line_number: usize, column: usize) -> bool {
        let line = lines
            .get(line_number - 1)
            .map_or(&b""[..], |line| line.as_bytes());
        let prefix = &line[..column.min(line.len())];
        prefix.iter().any(|&byte| {
            !matches!(
                byte,
                b'\0' | b' ' | b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r'
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(source: &str) -> Vec<String> {
        source.split_inclusive('\n').map(str::to_string).collect()
    }

    #[test]
    fn no_cov_line() {
        assert!(is_no_cov_line("  # :nocov:\n"));
        assert!(is_no_cov_line("#:nocov: reason\n"));
        assert!(!is_no_cov_line("x = 1 # :nocov:\n"));
        assert!(!is_no_cov_line("# nocov\n"));
    }

    #[test]
    fn block_and_inline_directives() {
        let src =
            lines("a\n# simplecov:disable\nb\n# simplecov:enable\nc # simplecov:disable line\nd\n");
        assert_eq!(directive::disabled_line_ranges(&src), vec![(2, 4), (5, 5)]);
    }

    #[test]
    fn directive_for_other_categories() {
        let src = lines("# simplecov:disable branch, method\na\n");
        assert!(directive::disabled_line_ranges(&src).is_empty());
        let src = lines("# simplecov:disable lines\na\n");
        assert_eq!(directive::disabled_line_ranges(&src), vec![(1, 2)]);
        let src = lines("# simplecov:disable branch, liner\na\n");
        assert!(directive::disabled_line_ranges(&src).is_empty());
    }

    #[test]
    fn directive_inside_string_is_ignored() {
        let src = lines("x = \"# simplecov:disable\"\ny\n");
        assert!(directive::disabled_line_ranges(&src).is_empty());
    }

    #[test]
    fn string_length_counts_invalid_bytes() {
        assert_eq!(ruby_string_length("é".as_bytes()), 1);
        assert_eq!(ruby_string_length(b"\xff\xfe"), 2);
    }
}

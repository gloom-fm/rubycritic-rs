//! `PathExpander#filter_files` from the path_expander gem 2.0.1, which
//! RubyCritic's `Flay.new` calls with `.flayignore`.

use std::io;
use std::path::Path;

use reek_core::config::{expand_path, ruby_dirname};

use crate::ruby_file::fnmatch;

/// `PathExpander.new([], "").filter_files(files, ignore)`: `files` without
/// those an ignore pattern in the file at `ignore` matches, or all of them
/// when there is no such file. One pattern per line:
///
/// - A pattern without a `/` is a shell glob matched against the whole
///   expanded path (its `*` matches `/` too).
/// - A pattern ending in `/` matches files in that directory.
/// - Any other pattern is matched against the expanded path, segment by
///   segment.
///
/// Patterns and files are expanded from the current directory first.
pub fn filter_files(files: Vec<String>, ignore: &Path) -> io::Result<Vec<String>> {
    if !ignore.exists() {
        return Ok(files);
    }
    let text = std::fs::read_to_string(ignore)?;
    let patterns = IgnorePatterns::parse(&text);
    Ok(files
        .into_iter()
        .filter(|file| !patterns.ignores(file))
        .collect())
}

/// The patterns of an ignore file, expanded.
struct IgnorePatterns {
    /// Lines ending in `/`, without it.
    directories: Vec<String>,
    /// Lines without a `/`.
    globs: Vec<String>,
    /// Other lines with a `/`.
    paths: Vec<String>,
}

impl IgnorePatterns {
    fn parse(text: &str) -> Self {
        let mut patterns = IgnorePatterns {
            directories: Vec::new(),
            globs: Vec::new(),
            paths: Vec::new(),
        };
        for line in ruby_split_lines(text) {
            if !line.contains('/') {
                patterns.globs.push(expand_path(line));
            } else if let Some(directory) = line.strip_suffix('/') {
                patterns.directories.push(expand_path(directory));
            } else {
                patterns.paths.push(expand_path(line));
            }
        }
        patterns
    }

    fn ignores(&self, file: &str) -> bool {
        let file = expand_path(file);
        let directory = ruby_dirname(&file);
        self.directories
            .iter()
            .any(|pattern| fnmatch(pattern, &directory, true, false))
            || self
                .globs
                .iter()
                .any(|pattern| fnmatch(pattern, &file, false, false))
            || self
                .paths
                .iter()
                .any(|pattern| fnmatch(pattern, &file, true, false))
    }
}

/// `text.split("\n")`: trailing empty strings are dropped.
fn ruby_split_lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.split('\n').collect();
    while lines.last() == Some(&"") {
        lines.pop();
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_drops_trailing_empty_lines_only() {
        assert_eq!(ruby_split_lines("a\n\nb\n\n"), ["a", "", "b"]);
        assert_eq!(ruby_split_lines(""), Vec::<&str>::new());
    }

    #[test]
    fn patterns_follow_the_three_kinds() {
        let current = std::env::current_dir()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let patterns = IgnorePatterns::parse("*_spec.rb\nvendor/\nlib/generated/*.rb\n");
        assert!(patterns.ignores("spec/models/user_spec.rb"));
        assert!(patterns.ignores("vendor/a.rb"));
        assert!(!patterns.ignores("vendor/bundle/a.rb"));
        assert!(patterns.ignores("lib/generated/a.rb"));
        assert!(!patterns.ignores("lib/generated/deep/a.rb"));
        assert!(!patterns.ignores("lib/a.rb"));
        assert!(patterns.ignores(&format!("{current}/x_spec.rb")));
    }
}

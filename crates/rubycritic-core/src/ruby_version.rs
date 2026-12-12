//! The Ruby version whose syntax the engines parse with. Without a running
//! Ruby to ask for `RUBY_VERSION`, it comes from `.ruby-version`.

use std::io;
use std::path::{Path, PathBuf};

/// `.ruby-version`, as rbenv, chruby and asdf read it.
pub const RUBY_VERSION_FILE: &str = ".ruby-version";

/// The version the engines are given when there is no `.ruby-version`, or
/// it names no version number (such as `system`): Prism's latest syntax.
pub const LATEST: &str = "latest";

/// An error reading `.ruby-version`.
#[derive(Debug)]
pub enum RubyVersionError {
    Read { path: PathBuf, error: io::Error },
    Empty { path: PathBuf },
}

impl std::fmt::Display for RubyVersionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RubyVersionError::Read { path, error } => {
                write!(formatter, "cannot read {}: {error}", path.display())
            }
            RubyVersionError::Empty { path } => {
                write!(formatter, "{} names no Ruby version", path.display())
            }
        }
    }
}

impl std::error::Error for RubyVersionError {}

/// The version in the `.ruby-version` in `directory` or the nearest
/// directory above it: its first word, without a leading `ruby-`
/// (`ruby-3.3.6` gives `3.3.6`). [`LATEST`] when there is no such file or
/// the word does not start with a digit.
pub fn ruby_version(directory: &Path) -> Result<String, RubyVersionError> {
    let Some(path) = directory
        .ancestors()
        .map(|ancestor| ancestor.join(RUBY_VERSION_FILE))
        .find(|path| path.is_file())
    else {
        return Ok(LATEST.to_string());
    };
    let text = std::fs::read_to_string(&path).map_err(|error| RubyVersionError::Read {
        path: path.clone(),
        error,
    })?;
    let Some(word) = text.split_whitespace().next() else {
        return Err(RubyVersionError::Empty { path });
    };
    let version = word.strip_prefix("ruby-").unwrap_or(word);
    if version.starts_with(|c: char| c.is_ascii_digit()) {
        Ok(version.to_string())
    } else {
        Ok(LATEST.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn directory(name: &str) -> PathBuf {
        let directory = std::env::temp_dir().join(format!(
            "rubycritic-ruby-version-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(directory.join("lib/deep")).unwrap();
        directory
    }

    #[test]
    fn reads_the_nearest_file_above() {
        let root = directory("nearest");
        std::fs::write(root.join(RUBY_VERSION_FILE), "ruby-3.3.6\n").unwrap();
        assert_eq!(ruby_version(&root.join("lib/deep")).unwrap(), "3.3.6");
        std::fs::write(
            root.join("lib").join(RUBY_VERSION_FILE),
            "3.4.1 # comment\n",
        )
        .unwrap();
        assert_eq!(ruby_version(&root.join("lib/deep")).unwrap(), "3.4.1");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn names_without_a_number_are_latest() {
        let root = directory("named");
        std::fs::write(root.join(RUBY_VERSION_FILE), "system\n").unwrap();
        assert_eq!(ruby_version(&root).unwrap(), LATEST);
        std::fs::write(root.join(RUBY_VERSION_FILE), "jruby-9.4.0.0\n").unwrap();
        assert_eq!(ruby_version(&root).unwrap(), LATEST);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_empty_file_is_an_error() {
        let root = directory("empty");
        std::fs::write(root.join(RUBY_VERSION_FILE), "\n").unwrap();
        assert!(matches!(
            ruby_version(&root),
            Err(RubyVersionError::Empty { .. })
        ));
        std::fs::remove_dir_all(root).unwrap();
    }
}

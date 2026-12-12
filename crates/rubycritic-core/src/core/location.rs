use std::cmp::Ordering;

use crate::ruby_file::{basename, extname};
use crate::ruby_json::Json;

/// `Location`: a line in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    /// `pathname`, as given.
    pub pathname: String,
    pub line: i64,
}

impl Location {
    pub fn new(path: impl Into<String>, line: i64) -> Self {
        Location {
            pathname: path.into(),
            line,
        }
    }

    /// `Location.new(path, line)` with `line` a String: `line.to_i`.
    pub fn with_line_text(path: impl Into<String>, line: &str) -> Self {
        Location {
            pathname: path.into(),
            line: crate::ruby_string::to_i(line),
        }
    }

    /// `file_name`: the basename without its extension.
    pub fn file_name(&self) -> String {
        let name = basename(&self.pathname);
        name.strip_suffix(extname(name)).unwrap_or(name).to_string()
    }

    /// `to_s`: `"path:line"`.
    pub fn to_s(&self) -> String {
        format!("{}:{}", self.pathname, self.line)
    }

    /// `to_h`, as JSON.
    pub fn to_json(&self) -> Json {
        Json::Object(vec![
            ("path".to_string(), Json::from(self.pathname.as_str())),
            ("line".to_string(), Json::Integer(self.line)),
        ])
    }
}

/// `<=>`: by `Pathname#<=>`, then line.
impl Ord for Location {
    fn cmp(&self, other: &Self) -> Ordering {
        pathname_cmp(&self.pathname, &other.pathname).then(self.line.cmp(&other.line))
    }
}

impl PartialOrd for Location {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// `Pathname#<=>`: byte by byte, with `/` lower than any other byte.
pub fn pathname_cmp(a: &str, b: &str) -> Ordering {
    let key = |byte: &u8| if *byte == b'/' { 0 } else { *byte };
    a.as_bytes()
        .iter()
        .map(key)
        .cmp(b.as_bytes().iter().map(key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slashes_sort_first() {
        assert_eq!(pathname_cmp("a/b", "a-b"), Ordering::Less);
        assert_eq!(pathname_cmp("a", "a/b"), Ordering::Less);
        assert_eq!(pathname_cmp("ab", "a/b"), Ordering::Greater);
        let mut locations = vec![
            Location::new("lib/a-b.rb", 1),
            Location::new("lib/a/b.rb", 9),
            Location::new("lib/a/b.rb", 2),
        ];
        locations.sort();
        assert_eq!(
            locations,
            [
                Location::new("lib/a/b.rb", 2),
                Location::new("lib/a/b.rb", 9),
                Location::new("lib/a-b.rb", 1)
            ]
        );
    }

    #[test]
    fn file_name_drops_the_extension() {
        assert_eq!(Location::new("lib/foo_bar.rb", 1).file_name(), "foo_bar");
    }
}

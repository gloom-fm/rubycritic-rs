//! `file:` URIs and the paths they name.

use std::path::{Path, PathBuf};

use lsp_types::Uri;

/// The path a `file:` URI names, percent-decoded; `None` for another
/// scheme or a path that is not UTF-8.
pub fn to_path(uri: &Uri) -> Option<PathBuf> {
    let rest = uri.as_str().strip_prefix("file://")?;
    // Skip the authority (empty in `file:///path`, `localhost` at most).
    let path = &rest[rest.find('/')?..];
    let path = path.split(['?', '#']).next().unwrap_or(path);
    String::from_utf8(percent_decoded(path.as_bytes()))
        .ok()
        .map(PathBuf::from)
}

fn percent_decoded(bytes: &[u8]) -> Vec<u8> {
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let hex = bytes
            .get(index + 1..index + 3)
            .and_then(|hex| std::str::from_utf8(hex).ok());
        match (
            bytes[index],
            hex.and_then(|hex| u8::from_str_radix(hex, 16).ok()),
        ) {
            (b'%', Some(byte)) => {
                decoded.push(byte);
                index += 3;
            }
            (byte, _) => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    decoded
}

/// The `file:` URI of an absolute path, with every byte other than an
/// unreserved character or `/` percent-encoded.
pub fn from_path(path: &Path) -> Uri {
    let mut uri = String::from("file://");
    for &byte in path.to_string_lossy().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri.parse().expect("a percent-encoded file URI parses")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_path() {
        let uri: Uri = "file:///home/me/my%20project/lib/caf%C3%A9.rb"
            .parse()
            .unwrap();
        assert_eq!(
            to_path(&uri),
            Some(PathBuf::from("/home/me/my project/lib/café.rb"))
        );
    }

    #[test]
    fn skips_the_authority() {
        let uri: Uri = "file://localhost/lib/foo.rb".parse().unwrap();
        assert_eq!(to_path(&uri), Some(PathBuf::from("/lib/foo.rb")));
    }

    #[test]
    fn other_schemes_name_no_path() {
        let uri: Uri = "untitled:Untitled-1".parse().unwrap();
        assert_eq!(to_path(&uri), None);
    }

    #[test]
    fn encodes_and_decodes_the_same_path() {
        let path = Path::new("/home/me/my project/lib/café+1.rb");
        let uri = from_path(path);
        assert_eq!(
            uri.as_str(),
            "file:///home/me/my%20project/lib/caf%C3%A9%2B1.rb"
        );
        assert_eq!(to_path(&uri).as_deref(), Some(path));
    }
}

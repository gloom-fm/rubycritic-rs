//! `ModulesLocator`.

use crate::ruby_file::{basename, sub_ext};

/// `ModulesLocator.new(analysed_module).first_name`: the file's name
/// without its extension, split on `_`, each part capitalized.
pub fn first_name(pathname: &str) -> String {
    let file_name = sub_ext(basename(pathname), "");
    ruby_split(&file_name, '_')
        .iter()
        .map(|part| capitalize(part))
        .collect()
}

/// `String#split(separator)`: trailing empty fields are dropped.
fn ruby_split(text: &str, separator: char) -> Vec<&str> {
    let mut parts: Vec<&str> = text.split(separator).collect();
    while parts.last() == Some(&"") {
        parts.pop();
    }
    parts
}

/// `String#capitalize`.
fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first
            .to_uppercase()
            .chain(chars.as_str().to_lowercase().chars())
            .collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_come_from_the_file_name() {
        assert_eq!(first_name("lib/foo_bar.rb"), "FooBar");
        assert_eq!(first_name("lib/HTTP_client.rb"), "HttpClient");
        assert_eq!(first_name("_private__x_.rb"), "PrivateX");
        assert_eq!(first_name("Rakefile"), "Rakefile");
    }
}

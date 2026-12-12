//! The `#` comments Prism finds in Ruby source.

/// One `#` comment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comment {
    /// The line the comment is on, counted from 1.
    pub line: usize,
    /// The byte column of its `#`, counted from 0.
    pub column: usize,
    /// Its text, from `#` to the end of the line (invalid UTF-8 replaced).
    pub text: String,
}

/// Each `#` comment in `source`, in source order. `=begin` blocks are not
/// among them. After a syntax error, Prism finds the comments it reached.
pub fn comments_in(source: &[u8]) -> Vec<Comment> {
    let line_starts: Vec<usize> = std::iter::once(0)
        .chain(
            source
                .iter()
                .enumerate()
                .filter(|(_, &byte)| byte == b'\n')
                .map(|(index, _)| index + 1),
        )
        .collect();
    let parse_result = ruby_prism::parse(source);
    parse_result
        .comments()
        .filter(|comment| comment.type_() == ruby_prism::CommentType::InlineComment)
        .map(|comment| {
            let start = comment.location().start() as usize;
            let line_index = line_starts.partition_point(|&line_start| line_start <= start) - 1;
            Comment {
                line: line_index + 1,
                column: start - line_starts[line_index],
                text: String::from_utf8_lossy(comment.text()).into_owned(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_hash_comments_with_their_line_and_column() {
        let source = b"# a\nx = 1 # b\ny = \"# not one\"\n=begin\nc\n=end\n  # d\n";
        let comments = comments_in(source);
        let found: Vec<(usize, usize, &str)> = comments
            .iter()
            .map(|comment| (comment.line, comment.column, comment.text.as_str()))
            .collect();
        assert_eq!(found, [(1, 0, "# a"), (2, 6, "# b"), (7, 2, "# d")]);
    }
}

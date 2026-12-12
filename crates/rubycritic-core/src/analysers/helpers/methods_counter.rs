//! `MethodsCounter` and `RubyCritic::Parser`.
//!
//! `RubyCritic::Parser` parses with the parser gem (`Parser::CurrentRuby`)
//! when `Gem::Version.new(RUBY_VERSION) <= '3.3'`, which holds for 3.3.0
//! but not 3.3.1 and later, and with
//! `Prism::Translation::ParserCurrent` otherwise. Either way a syntax error
//! gives `AST::EmptyNode`, which counts 0.

use reek_core::ast::{NodeId, Tree};
use reek_core::source::{decode, syntax_tree, DecodedSource, SourceError};
use ruby_prism::Visit;

use crate::error::{Error, Result};

/// The file name `Parser.parse(content)` gives the source buffer.
const ORIGIN: &str = "(string)";

/// `MethodsCounter.new(analysed_module).count`: the `def` and `defs` nodes
/// below the root of the file's tree (`count_nodes_of_type` does not count
/// the root itself). A file that does not parse, or parses to nothing,
/// counts 0.
pub fn count(path: &str, ruby_version: &str) -> Result<i64> {
    let content = std::fs::read(path).map_err(|error| Error::io(&error, "rb_sysopen", path))?;
    let counted = if uses_parser_gem(ruby_version) {
        count_with_parser_gem(&content)
    } else {
        count_with_prism_translation(&content, ruby_version)
    };
    counted.map_err(|error| source_error(error, path))
}

/// `Gem::Version.new(RUBY_VERSION) <= '3.3'`: the leading numeric
/// segments, compared with `3.3` padded with zeros. A prerelease
/// (`3.3.0-preview1`) sorts before its release, so its suffix cannot
/// change the answer. `latest` is newer than any.
fn uses_parser_gem(ruby_version: &str) -> bool {
    let mut numbers: Vec<u64> = ruby_version
        .split(['.', '-'])
        .map_while(|segment| segment.parse().ok())
        .collect();
    if numbers.is_empty() {
        return false;
    }
    numbers.resize(numbers.len().max(2), 0);
    let mut release = vec![0; numbers.len()];
    release[..2].copy_from_slice(&[3, 3]);
    numbers <= release
}

/// `Parser::CurrentRuby.parse(content)`, through `reek-core`'s port of
/// the parser gem.
fn count_with_parser_gem(content: &[u8]) -> std::result::Result<i64, SourceError> {
    let tree = match syntax_tree(content, ORIGIN) {
        Ok(tree) => tree,
        Err(SourceError::Syntax(_)) => return Ok(0),
        Err(error) => return Err(error),
    };
    Ok(tree
        .root
        .map_or(0, |root| count_nodes_of_type(&tree, root, &["def", "defs"])))
}

/// `count_nodes_of_type(*types)`: the nodes of those types among all the
/// descendants of `node`.
fn count_nodes_of_type(tree: &Tree, node: NodeId, types: &[&str]) -> i64 {
    tree.child_nodes(node)
        .map(|child| {
            i64::from(types.contains(&tree.ty(child))) + count_nodes_of_type(tree, child, types)
        })
        .sum()
}

/// `Prism::Translation::ParserCurrent.parse(content)`: the parser gem's
/// source buffer decodes the content, then Prism parses it with the
/// version's syntax, `partial_script: true`, and the encoding kept as
/// UTF-8 unless the buffer is binary. Any Prism error is a syntax error.
///
/// The translated tree has a `def` or `defs` node for each `DefNode`. Its
/// root is the program's only statement when there is one, so a file that
/// is a single method definition does not count that one.
fn count_with_prism_translation(
    content: &[u8],
    ruby_version: &str,
) -> std::result::Result<i64, SourceError> {
    let DecodedSource { bytes, binary, .. } = decode(content)?;
    let mut options = ruby_prism::Options::default()
        .filepath(ORIGIN)
        .partial_script(true)
        .version(flog_core::syntax_version_for_ruby(ruby_version));
    if !binary {
        options = options.encoding("UTF-8").encoding_locked(true);
    }
    let options = options.build();
    let parse_result = ruby_prism::parse_with_options(&bytes, &options);
    if parse_result.errors().next().is_some() {
        return Ok(0);
    }

    let program = parse_result.node();
    let mut counter = DefCounter(0);
    counter.visit(&program);
    let statements = program
        .as_program_node()
        .expect("Prism's root is a ProgramNode")
        .statements()
        .body();
    let root_is_a_def = statements.iter().count() == 1
        && statements
            .iter()
            .all(|statement| statement.as_def_node().is_some());
    Ok(counter.0 - i64::from(root_is_a_def))
}

struct DefCounter(i64);

impl<'pr> Visit<'pr> for DefCounter {
    fn visit_def_node(&mut self, node: &ruby_prism::DefNode<'pr>) {
        self.0 += 1;
        ruby_prism::visit_def_node(self, node);
    }
}

/// The errors decoding raises, which `RubyCritic::Parser` does not rescue.
fn source_error(error: SourceError, path: &str) -> Error {
    match error {
        SourceError::Encoding => {
            Error::exception("EncodingError", format!("invalid byte sequence in {path}"))
        }
        SourceError::Incomprehensible(message) | SourceError::UnsupportedEncoding(message) => {
            Error::exception("Parser::UnknownEncodingInMagicComment", message)
        }
        SourceError::Syntax(message) => Error::exception("Parser::SyntaxError", message),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_source(name: &str, source: &str, ruby_version: &str) -> i64 {
        let path = std::env::temp_dir().join(format!(
            "rubycritic-methods-{name}-{ruby_version}-{}.rb",
            std::process::id()
        ));
        std::fs::write(&path, source).unwrap();
        let counted = count(&path.to_string_lossy(), ruby_version).unwrap();
        std::fs::remove_file(path).unwrap();
        counted
    }

    #[test]
    fn counts_defs_below_the_root() {
        for ruby_version in ["3.3.0", "3.3.14", "3.4.1", "4.0.0", "latest"] {
            assert_eq!(
                count_source(
                    "class",
                    "class A\n  def a; end\n  def self.b; end\nend\n",
                    ruby_version
                ),
                2
            );
            assert_eq!(
                count_source("single", "def a\n  def b; end\nend\n", ruby_version),
                1
            );
            assert_eq!(
                count_source("two", "def a; end\ndef b; end\n", ruby_version),
                2
            );
            assert_eq!(
                count_source("private", "private def a; end\n", ruby_version),
                1
            );
            assert_eq!(count_source("empty", "", ruby_version), 0);
            assert_eq!(count_source("broken", "def a(\n", ruby_version), 0);
        }
    }

    #[test]
    fn parser_by_version() {
        assert!(uses_parser_gem("3.3"));
        assert!(uses_parser_gem("3.3.0"));
        assert!(uses_parser_gem("3.3.0-preview1"));
        assert!(!uses_parser_gem("3.3.1"));
        assert!(!uses_parser_gem("3.3.14"));
        assert!(!uses_parser_gem("3.4.0-preview1"));
        assert!(!uses_parser_gem("4.0.0"));
        assert!(!uses_parser_gem("latest"));
    }

    #[test]
    fn syntax_only_newer_rubies_accept() {
        // A block taking `it` and numbered parameters at once is an error
        // from 3.4 on, but not under the parser gem's Ruby 3.3 grammar.
        let source = "def a\n  [1].each { it; _1 }\nend\ndef b; end\n";
        assert_eq!(count_source("it", source, "3.3.0"), 2);
        assert_eq!(count_source("it", source, "3.4.1"), 0);
    }
}

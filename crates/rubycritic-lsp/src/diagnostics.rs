//! A module's smells as LSP diagnostics.

use std::path::Path;

use lsp_types::{
    CodeDescription, Diagnostic, DiagnosticRelatedInformation, DiagnosticSeverity, NumberOrString,
    Position, Range,
};
use rubycritic_core::core::{AnalysedModule, Location, Smell};

use crate::file_uri;

/// One diagnostic per smell, in the module's order. `text` is the buffer's
/// text, for the length of each smell's line.
pub fn diagnostics(analysed_module: &AnalysedModule, text: &str, root: &Path) -> Vec<Diagnostic> {
    let lines: Vec<&str> = text.split('\n').collect();
    analysed_module
        .smells
        .iter()
        .map(|smell| diagnostic(smell, &analysed_module.pathname, &lines, root))
        .collect()
}

/// The diagnostic covers the whole line of the smell's location at
/// [`location_index`]. The other locations are its `relatedInformation`.
fn diagnostic(smell: &Smell, path: &str, lines: &[&str], root: &Path) -> Diagnostic {
    let index = location_index(smell, path);
    let related_information = smell
        .locations
        .iter()
        .enumerate()
        .filter(|(other_index, _)| *other_index != index)
        .map(|(_, location)| related_information(location, root))
        .collect::<Vec<_>>();
    Diagnostic {
        range: diagnostic_line(smell, path)
            .map_or_else(Range::default, |line| line_range(line, lines)),
        severity: Some(DiagnosticSeverity::WARNING),
        code: Some(NumberOrString::String(smell.smell_type.clone())),
        code_description: smell
            .doc_url()
            .parse()
            .ok()
            .map(|href| CodeDescription { href }),
        source: Some("rubycritic".to_string()),
        message: smell.to_s(),
        related_information: (!related_information.is_empty()).then_some(related_information),
        tags: None,
        data: None,
    }
}

/// The smell's first location in the file at `path` (a Flay smell's
/// locations are sorted by path, so its first location can be in another
/// file), else its first location.
fn location_index(smell: &Smell, path: &str) -> usize {
    smell
        .locations
        .iter()
        .position(|location| location.pathname == path)
        .unwrap_or(0)
}

fn related_information(location: &Location, root: &Path) -> DiagnosticRelatedInformation {
    let line = zero_based_line(location.line);
    DiagnosticRelatedInformation {
        location: lsp_types::Location {
            uri: file_uri::from_path(&root.join(&location.pathname)),
            range: Range::new(Position::new(line, 0), Position::new(line, 0)),
        },
        message: location.to_s(),
    }
}

/// The 1-based `line` as an LSP line, with lines before the first as the
/// first.
fn zero_based_line(line: i64) -> u32 {
    let line = usize::try_from(line - 1).unwrap_or(0);
    u32::try_from(line).unwrap_or(u32::MAX)
}

/// The 0-based line of the smell's diagnostic in the file at `path`, or
/// `None` when the smell has no locations.
pub fn diagnostic_line(smell: &Smell, path: &str) -> Option<u32> {
    let location = smell.locations.get(location_index(smell, path))?;
    Some(zero_based_line(location.line))
}

/// The whole of the 0-based `line`, with its length in UTF-16 code units
/// (the LSP's default position encoding), without a trailing `\r`.
fn line_range(line: u32, lines: &[&str]) -> Range {
    let length = usize::try_from(line)
        .ok()
        .and_then(|index| lines.get(index))
        .map_or(0, |text| {
            text.strip_suffix('\r')
                .unwrap_or(text)
                .encode_utf16()
                .count()
        });
    Range::new(
        Position::new(line, 0),
        Position::new(line, u32::try_from(length).unwrap_or(u32::MAX)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rubycritic_core::core::{Analyser, SmellStatus};

    fn smell(locations: Vec<Location>, analyser: Analyser, smell_type: &str) -> Smell {
        Smell {
            context: "Foo#bar".to_string(),
            cost: 0,
            locations,
            message: "has a flog score of 30".to_string(),
            score: Some(30),
            status: SmellStatus::New,
            smell_type: smell_type.to_string(),
            analyser,
        }
    }

    #[test]
    fn covers_the_whole_line_in_utf16() {
        let smell = smell(
            vec![Location::new("lib/foo.rb", 2)],
            Analyser::Flog,
            "HighComplexity",
        );
        let diagnostic = diagnostic(
            &smell,
            "lib/foo.rb",
            &["class Foo", "  def é😀\r", "end"],
            Path::new("/w"),
        );

        assert_eq!(
            diagnostic.range,
            Range::new(Position::new(1, 0), Position::new(1, 9))
        );
        assert_eq!(
            diagnostic.message,
            "(HighComplexity) Foo#bar has a flog score of 30"
        );
        assert_eq!(
            diagnostic.code,
            Some(NumberOrString::String("HighComplexity".to_string()))
        );
        assert_eq!(
            diagnostic.code_description.unwrap().href.as_str(),
            "http://docs.seattlerb.org/flog/"
        );
        assert_eq!(diagnostic.severity, Some(DiagnosticSeverity::WARNING));
        assert_eq!(diagnostic.source.as_deref(), Some("rubycritic"));
        assert!(diagnostic.related_information.is_none());
    }

    #[test]
    fn the_range_is_on_this_file_and_the_other_locations_are_related() {
        let locations = vec![
            Location::new("lib/a.rb", 5),
            Location::new("lib/b.rb", 1),
            Location::new("lib/b.rb", 3),
        ];
        let smell = smell(locations, Analyser::Flay, "DuplicateCode");
        let diagnostic = diagnostic(&smell, "lib/b.rb", &["x = 1", "y = 2"], Path::new("/w"));

        assert_eq!(
            diagnostic.range,
            Range::new(Position::new(0, 0), Position::new(0, 5))
        );
        let related: Vec<(String, u32, String)> = diagnostic
            .related_information
            .unwrap()
            .into_iter()
            .map(|info| {
                (
                    info.location.uri.as_str().to_string(),
                    info.location.range.start.line,
                    info.message,
                )
            })
            .collect();
        assert_eq!(
            related,
            [
                (
                    "file:///w/lib/a.rb".to_string(),
                    4,
                    "lib/a.rb:5".to_string()
                ),
                (
                    "file:///w/lib/b.rb".to_string(),
                    2,
                    "lib/b.rb:3".to_string()
                ),
            ]
        );
    }
}

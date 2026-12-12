//! The documentation of the smells on a line, as an LSP hover.

use lsp_types::{Hover, HoverContents, MarkupContent, MarkupKind};
use rubycritic_core::core::{AnalysedModule, Analyser, Smell};

use crate::{diagnostics, docs};

/// The smells whose diagnostics are on the 0-based `line`, as Markdown:
/// each smell's message (`Smell#to_s`, as in its diagnostic), then the
/// documentation of each smell type among them. `None` when no diagnostic
/// is on the line.
pub fn hover(analysed_module: &AnalysedModule, line: u32) -> Option<Hover> {
    let smells: Vec<&Smell> = analysed_module
        .smells
        .iter()
        .filter(|smell| {
            diagnostics::diagnostic_line(smell, &analysed_module.pathname) == Some(line)
        })
        .collect();
    if smells.is_empty() {
        return None;
    }
    let messages: Vec<String> = smells
        .iter()
        .map(|smell| format!("- {}", smell.to_s()))
        .collect();
    let mut sections = vec![messages.join("\n")];
    let mut smell_types: Vec<&str> = Vec::new();
    for smell in smells {
        if !smell_types.contains(&smell.smell_type.as_str()) {
            smell_types.push(&smell.smell_type);
            sections.push(documentation(smell));
        }
    }
    Some(Hover {
        contents: HoverContents::Markup(MarkupContent {
            kind: MarkupKind::Markdown,
            value: sections.join("\n\n---\n\n"),
        }),
        range: None,
    })
}

/// The authored page for a Reek smell. Flay and Flog have no page for each
/// smell, and a Reek smell may not have its page written yet, so for both a
/// link to `Smell#doc_url`.
fn documentation(smell: &Smell) -> String {
    let page = match smell.analyser {
        Analyser::Reek => docs::smell_page(&smell.smell_type).map(str::to_owned),
        Analyser::Flay | Analyser::Flog => None,
    };
    page.unwrap_or_else(|| {
        let doc_url = smell.doc_url();
        format!("Documentation: [{doc_url}]({doc_url})")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rubycritic_core::core::{Location, SmellStatus};

    fn smell(line: i64, analyser: Analyser, smell_type: &str, message: &str) -> Smell {
        Smell {
            context: "Foo".to_string(),
            cost: 0,
            locations: vec![Location::new("lib/foo.rb", line)],
            message: message.to_string(),
            score: None,
            status: SmellStatus::New,
            smell_type: smell_type.to_string(),
            analyser,
        }
    }

    fn value(hover: Hover) -> String {
        match hover.contents {
            HoverContents::Markup(markup) => markup.value,
            other => panic!("not Markdown: {other:?}"),
        }
    }

    #[test]
    fn a_reek_smell_without_a_written_page_links_to_its_documentation() {
        let analysed_module = AnalysedModule {
            smells: vec![smell(
                2,
                Analyser::Reek,
                "IrresponsibleModule",
                "has no descriptive comment",
            )],
            ..AnalysedModule::new("lib/foo.rb")
        };

        let value = value(hover(&analysed_module, 1).unwrap());

        assert_eq!(
            value,
            "- (IrresponsibleModule) Foo has no descriptive comment\n\n---\n\nDocumentation: [https://github.com/troessner/reek/blob/master/docs/Irresponsible-Module.md](https://github.com/troessner/reek/blob/master/docs/Irresponsible-Module.md)"
        );
    }

    #[test]
    fn a_flog_smell_links_to_its_documentation() {
        let analysed_module = AnalysedModule {
            smells: vec![smell(
                1,
                Analyser::Flog,
                "HighComplexity",
                "has a flog score of 30",
            )],
            ..AnalysedModule::new("lib/foo.rb")
        };

        let value = value(hover(&analysed_module, 0).unwrap());

        assert_eq!(
            value,
            "- (HighComplexity) Foo has a flog score of 30\n\n---\n\nDocumentation: [http://docs.seattlerb.org/flog/](http://docs.seattlerb.org/flog/)"
        );
    }

    #[test]
    fn each_smell_type_on_the_line_is_documented_once() {
        let analysed_module = AnalysedModule {
            smells: vec![
                smell(
                    3,
                    Analyser::Reek,
                    "FeatureEnvy",
                    "refers to 'a' more than self",
                ),
                smell(
                    3,
                    Analyser::Reek,
                    "UtilityFunction",
                    "doesn't depend on instance state",
                ),
                smell(
                    3,
                    Analyser::Reek,
                    "FeatureEnvy",
                    "refers to 'b' more than self",
                ),
                smell(
                    4,
                    Analyser::Reek,
                    "TooManyStatements",
                    "has approx 9 statements",
                ),
            ],
            ..AnalysedModule::new("lib/foo.rb")
        };

        let value = value(hover(&analysed_module, 2).unwrap());

        let sections: Vec<&str> = value.split("\n\n---\n\n").collect();
        assert_eq!(
            sections[0],
            "- (FeatureEnvy) Foo refers to 'a' more than self\n\
             - (UtilityFunction) Foo doesn't depend on instance state\n\
             - (FeatureEnvy) Foo refers to 'b' more than self"
        );
        assert_eq!(sections.len(), 3);
        assert!(
            sections[1].starts_with("Feature Envy describes"),
            "{}",
            sections[1]
        );
        assert_eq!(
            sections[2],
            "Documentation: [https://github.com/troessner/reek/blob/master/docs/Utility-Function.md](https://github.com/troessner/reek/blob/master/docs/Utility-Function.md)"
        );
    }

    #[test]
    fn a_line_without_a_diagnostic_has_no_hover() {
        let analysed_module = AnalysedModule {
            smells: vec![smell(
                2,
                Analyser::Reek,
                "IrresponsibleModule",
                "has no descriptive comment",
            )],
            ..AnalysedModule::new("lib/foo.rb")
        };

        assert_eq!(hover(&analysed_module, 0), None);
    }
}

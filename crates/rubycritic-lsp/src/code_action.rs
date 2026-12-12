//! `textDocument/codeAction`: a quick fix per smell on the requested
//! lines, which appends a `# rubycritic:disable <name>` side comment to
//! the line the smell is reported on (`disable_comments`: such a comment
//! disables the name for that line, so a smell is dropped when all of its
//! lines are covered, as `'def other_method(a) # rubycritic:disable
//! Reek/UtilityFunction'` does).

use std::collections::HashMap;

use lsp_types::{
    CodeAction, CodeActionKind, CodeActionOrCommand, Position, Range, TextEdit, Uri, WorkspaceEdit,
};
use rubycritic_core::core::AnalysedModule;

use crate::diagnostics;

/// A `# rubycritic:disable <name>` side comment per smell whose diagnostic
/// is on one of the lines of `range`, for the buffer's `text` at `uri`.
/// No action when the diagnostic's line has no code, or already has the
/// comment.
pub fn actions(
    analysed_module: &AnalysedModule,
    text: &str,
    root: &std::path::Path,
    uri: &Uri,
    requested: Range,
) -> Vec<CodeActionOrCommand> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut actions = Vec::new();
    for (smell, diagnostic) in std::iter::zip(
        &analysed_module.smells,
        diagnostics::diagnostics(analysed_module, text, root),
    ) {
        if !(requested.start.line <= diagnostic.range.start.line
            && diagnostic.range.start.line <= requested.end.line)
        {
            continue;
        }
        let line = diagnostic.range.start.line;
        let Some(row) = lines
            .get(usize::try_from(line).unwrap_or(usize::MAX))
            .map(|row| row.strip_suffix('\r').unwrap_or(row))
        else {
            continue;
        };
        if row.trim().is_empty() {
            continue;
        }
        let name = format!("{}/{}", smell.analyser.name(), smell.smell_type);
        let comment = format!("rubycritic:disable {name}");
        if row.contains(&comment) {
            continue;
        }
        let column = u32::try_from(row.encode_utf16().count()).unwrap_or(u32::MAX);
        let edit = TextEdit {
            range: Range::new(Position::new(line, column), Position::new(line, column)),
            new_text: format!(" # {comment}"),
        };
        actions.push(CodeActionOrCommand::CodeAction(CodeAction {
            title: format!("Disable {name} on this line"),
            kind: Some(CodeActionKind::QUICKFIX),
            diagnostics: Some(vec![diagnostic]),
            edit: Some(WorkspaceEdit {
                changes: Some(HashMap::from([(uri.clone(), vec![edit])])),
                ..WorkspaceEdit::default()
            }),
            ..CodeAction::default()
        }));
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    use rubycritic_core::core::{Analyser, Location, Smell, SmellStatus};

    const TEXT: &str = "text\n  def bar(a)\n    a.to_s\n  end\n";

    fn smell(line: i64, analyser: Analyser, smell_type: &str) -> Smell {
        Smell {
            context: "Foo#bar".to_string(),
            cost: 0,
            locations: vec![Location::new("lib/foo.rb", line)],
            message: "message".to_string(),
            score: None,
            status: SmellStatus::New,
            smell_type: smell_type.to_string(),
            analyser,
        }
    }

    fn actions_on(module: &AnalysedModule, line: u32) -> Vec<(String, String, Position)> {
        actions(
            module,
            TEXT,
            std::path::Path::new("/w"),
            &"file:///w/lib/foo.rb".parse().unwrap(),
            Range::new(Position::new(line, 0), Position::new(line, 0)),
        )
        .into_iter()
        .map(|action| match action {
            CodeActionOrCommand::CodeAction(action) => {
                assert_eq!(action.kind, Some(CodeActionKind::QUICKFIX));
                let edits = action
                    .edit
                    .as_ref()
                    .unwrap()
                    .changes
                    .as_ref()
                    .unwrap()
                    .get(&"file:///w/lib/foo.rb".parse::<Uri>().unwrap())
                    .unwrap();
                let edit = &edits[0];
                assert_eq!(edit.range.start.line, edit.range.end.line);
                (action.title, edit.new_text.clone(), edit.range.start)
            }
            other => panic!("not a code action: {other:?}"),
        })
        .collect()
    }

    #[test]
    fn the_action_side_comments_the_smells_line() {
        let module = AnalysedModule {
            smells: vec![smell(2, Analyser::Reek, "UtilityFunction")],
            ..AnalysedModule::new("lib/foo.rb")
        };

        assert_eq!(
            actions_on(&module, 1),
            [(
                "Disable Reek/UtilityFunction on this line".to_string(),
                " # rubycritic:disable Reek/UtilityFunction".to_string(),
                Position::new(1, 12)
            )]
        );
        assert!(actions_on(&module, 0).is_empty());
    }

    #[test]
    fn the_name_is_the_analysers_and_the_smells() {
        let module = AnalysedModule {
            smells: vec![smell(2, Analyser::Flog, "HighComplexity")],
            ..AnalysedModule::new("lib/foo.rb")
        };

        assert_eq!(
            actions_on(&module, 1),
            [(
                "Disable Flog/HighComplexity on this line".to_string(),
                " # rubycritic:disable Flog/HighComplexity".to_string(),
                Position::new(1, 12)
            )]
        );
    }

    #[test]
    fn a_row_without_code_or_out_of_the_text_takes_no_action() {
        let on_a_gap = AnalysedModule {
            smells: vec![smell(9, Analyser::Reek, "UtilityFunction")],
            ..AnalysedModule::new("lib/foo.rb")
        };

        assert!(actions_on(&on_a_gap, 4).is_empty());

        let blank_text_module = AnalysedModule {
            smells: vec![smell(4, Analyser::Reek, "UtilityFunction")],
            ..AnalysedModule::new("lib/foo.rb")
        };
        assert!(actions(
            &blank_text_module,
            "\n\n\n\n\n",
            std::path::Path::new("/w"),
            &"file:///w/lib/foo.rb".parse().unwrap(),
            Range::new(Position::new(3, 0), Position::new(3, 0)),
        )
        .is_empty());
    }

    #[test]
    fn several_smells_take_several_actions() {
        let module = AnalysedModule {
            smells: vec![
                smell(2, Analyser::Reek, "UtilityFunction"),
                smell(2, Analyser::Flog, "HighComplexity"),
            ],
            ..AnalysedModule::new("lib/foo.rb")
        };

        let actions = actions_on(&module, 1);
        assert_eq!(actions.len(), 2);
        assert!(actions.windows(2).all(|pair| pair[0].0 != pair[1].0));
    }
}

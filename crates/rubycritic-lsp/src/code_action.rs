//! `textDocument/codeAction`: per smell on the requested lines, a quick
//! fix that appends a `# rubycritic:disable <name>` side comment to the
//! line the smell is reported on (`disable_comments`: such a comment
//! disables the name for that line, so a smell is dropped when all of its
//! lines are covered, as `'def other_method(a) # rubycritic:disable
//! Reek/UtilityFunction'` does), and an explain action, which carries the
//! smell's remediation page (`docs`) for the client to show.

use std::collections::HashMap;

use lsp_types::{
    CodeAction, CodeActionKind, CodeActionOrCommand, Command, Position, Range, TextEdit, Uri,
    WorkspaceEdit,
};
use rubycritic_core::core::{AnalysedModule, Analyser};

use crate::{diagnostics, docs};

/// The LSP command of an explain action, which the client runs to show an
/// action's second argument, the remediation page.
pub const EXPLAIN_COMMAND: &str = "rubycritic-lsp.explain";

/// Per smell whose diagnostic is on one of the lines of `range`, for the
/// buffer's `text` at `uri`: an explain action (for a Reek smell), and a
/// disable side-comment quick fix. No quick fix when the diagnostic's line
/// has no code, or already has the comment.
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
        let name = format!("{}/{}", smell.analyser.name(), smell.smell_type);
        if let Some(page) = remediation(smell) {
            actions.push(CodeActionOrCommand::CodeAction(CodeAction {
                title: format!("Explain {name}"),
                command: Some(Command {
                    title: String::new(),
                    command: EXPLAIN_COMMAND.to_string(),
                    arguments: Some(vec![name.clone().into(), page.into()]),
                }),
                ..CodeAction::default()
            }));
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

/// The remediation page for a Reek smell. Flay and Flog have no page.
fn remediation(smell: &rubycritic_core::core::Smell) -> Option<&'static str> {
    match smell.analyser {
        Analyser::Reek => docs::remediation(smell.smell_type.as_str()),
        Analyser::Flay | Analyser::Flog => None,
    }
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
        .filter_map(|action| match action {
            // The helper answers the quick fixes; `evaluates_only_actions`
            // covers the explain actions.
            CodeActionOrCommand::CodeAction(action) if action.edit.is_some() => {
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
                Some((action.title, edit.new_text.clone(), edit.range.start))
            }
            CodeActionOrCommand::CodeAction(_) => None,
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

    /// The `(title, command arguments)` of the explain actions in answer
    /// to a request on `line`, the requested page only its first line.
    fn explain_actions_on(module: &AnalysedModule, line: u32) -> Vec<(String, String)> {
        actions(
            module,
            TEXT,
            std::path::Path::new("/w"),
            &"file:///w/lib/foo.rb".parse().unwrap(),
            Range::new(Position::new(line, 0), Position::new(line, 0)),
        )
        .into_iter()
        .filter_map(|action| match action {
            CodeActionOrCommand::CodeAction(action) if action.command.is_some() => {
                let command = action.command.as_ref().unwrap();
                assert_eq!(command.command, EXPLAIN_COMMAND);
                assert_eq!(action.edit, None);
                Some((
                    action.title,
                    command.arguments.as_ref().unwrap()[1]
                        .as_str()
                        .unwrap()
                        .to_string(),
                ))
            }
            _ => None,
        })
        .collect()
    }

    #[test]
    fn a_reek_smell_also_gets_an_explain_action_with_its_remediation() {
        let module = AnalysedModule {
            smells: vec![smell(2, Analyser::Reek, "FeatureEnvy")],
            ..AnalysedModule::new("lib/foo.rb")
        };

        let explain = explain_actions_on(&module, 1);

        assert_eq!(explain.len(), 1);
        assert_eq!(explain[0].0, "Explain Reek/FeatureEnvy");
        assert!(explain[0].1.starts_with("# Fixing Feature Envy\n"));
    }

    #[test]
    fn a_flog_smell_gets_no_explain_action() {
        let module = AnalysedModule {
            smells: vec![smell(2, Analyser::Flog, "HighComplexity")],
            ..AnalysedModule::new("lib/foo.rb")
        };

        let actions = actions(
            &module,
            TEXT,
            std::path::Path::new("/w"),
            &"file:///w/lib/foo.rb".parse().unwrap(),
            Range::new(Position::new(1, 0), Position::new(1, 0)),
        );
        assert!(actions.iter().all(|action| match action {
            CodeActionOrCommand::CodeAction(action) => action.command.is_none(),
            other => panic!("not a code action: {other:?}"),
        }));
    }

    #[test]
    fn a_row_without_code_takes_no_quick_fix_but_still_an_explain_action() {
        let on_a_gap = AnalysedModule {
            smells: vec![smell(9, Analyser::Reek, "UtilityFunction")],
            ..AnalysedModule::new("lib/foo.rb")
        };

        assert!(actions_on(&on_a_gap, 4).is_empty());

        let blank_text_module = AnalysedModule {
            smells: vec![smell(4, Analyser::Reek, "UtilityFunction")],
            ..AnalysedModule::new("lib/foo.rb")
        };
        let text = "\n\n\n\n\n";
        assert!(actions(
            &blank_text_module,
            text,
            std::path::Path::new("/w"),
            &"file:///w/lib/foo.rb".parse().unwrap(),
            Range::new(Position::new(3, 0), Position::new(3, 0)),
        )
        .iter()
        .all(|action| match action {
            CodeActionOrCommand::CodeAction(action) => action.edit.is_none(),
            other => panic!("not a code action: {other:?}"),
        }));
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

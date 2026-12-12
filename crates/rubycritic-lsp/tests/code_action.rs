//! `rubycritic-lsp` over stdio: a code action side-comments a smell off,
//! and its diagnostic drops on the following change.

mod support;

use lsp_types::notification::{DidChangeTextDocument, DidOpenTextDocument};
use lsp_types::request::CodeActionRequest;
use lsp_types::{
    CodeActionContext, CodeActionKind, CodeActionOrCommand, CodeActionParams, CodeActionResponse,
    DidChangeTextDocumentParams, DidOpenTextDocumentParams, PartialResultParams, Position, Range,
    TextDocumentContentChangeEvent, TextDocumentIdentifier, TextDocumentItem,
    VersionedTextDocumentIdentifier, WorkDoneProgressParams,
};
use support::{last_diagnostics_for, uri, Client, TempDir};

const A: &str = "\
class Counter
  def double(a)
    a * 2
  end
end
";

/// `A` with the `# rubycritic:disable Reek/UtilityFunction` side comment a
/// code action appends. Double(a) is on the 3rd row, 15 characters in.
const A_DISABLED: &str = "\
class Counter
  def double(a) # rubycritic:disable Reek/UtilityFunction
    a * 2
  end
end
";

/// The smells a code action on the def row names, in the module's order:
/// the class smell is on the row above and takes no action.
const DEF_ROW_TITLES: [&str; 2] = [
    "Disable Reek/UncommunicativeParameterName on this line",
    "Disable Reek/UtilityFunction on this line",
];

#[test]
fn a_code_action_side_comments_the_smell_and_its_diagnostics_drop() {
    let workspace = TempDir::new("code-action");
    let lib = workspace.path.join("lib");
    std::fs::create_dir_all(&lib).unwrap();
    std::fs::write(lib.join("a.rb"), A).unwrap();
    let a = uri(&lib.join("a.rb"));

    let mut client = Client::start(&workspace.path, false);
    client.notify::<DidOpenTextDocument>(DidOpenTextDocumentParams {
        text_document: TextDocumentItem {
            uri: a.clone(),
            language_id: "ruby".to_string(),
            version: 1,
            text: A.to_string(),
        },
    });
    // A request blocks until the server has handled every message before
    // it, so the didOpen is published by then.
    let _ = client.rating_lens_title(&a);
    let published = client.take_published_diagnostics();
    let opened = last_diagnostics_for(&published, &a).unwrap();
    assert_eq!(opened.len(), 3, "{opened:?}");

    // A quick fix per smell on the requested row, each appending its side
    // comment at the row's end, and an explain action per smell carrying
    // its remediation page for the client's `rubycritic-lsp.explain`
    // command.
    let actions: CodeActionResponse = client
        .request::<CodeActionRequest>(code_action_params(&a, 1))
        .expect("the code actions");
    assert_eq!(actions.len(), 4);
    let quick_fixes: Vec<&lsp_types::CodeAction> = actions
        .iter()
        .filter_map(|action| match action {
            CodeActionOrCommand::CodeAction(action) if action.edit.is_some() => Some(action),
            _ => None,
        })
        .collect();
    assert_eq!(quick_fixes.len(), 2);
    for (action, title) in std::iter::zip(&quick_fixes, DEF_ROW_TITLES) {
        assert_eq!(action.title, title);
        assert_eq!(action.kind, Some(CodeActionKind::QUICKFIX));
        let edits = &action
            .edit
            .as_ref()
            .expect("the action has an edit")
            .changes
            .as_ref()
            .expect("the edit holds changes")[&a];
        assert_eq!(edits.len(), 1);
        assert_eq!(edits[0].range.start, Position::new(1, 15));
        assert_eq!(edits[0].range.end, Position::new(1, 15));
        assert_eq!(
            edits[0].new_text,
            format!(
                " # rubycritic:disable Reek/{}",
                title
                    .strip_prefix("Disable Reek/")
                    .unwrap()
                    .strip_suffix(" on this line")
                    .unwrap()
            )
        );
    }

    // The explain actions carry the remediation page for the client's
    // command to show: the smell name, then its full page.
    let explains: Vec<&lsp_types::CodeAction> = actions
        .iter()
        .filter_map(|action| match action {
            CodeActionOrCommand::CodeAction(action) if action.command.is_some() => Some(action),
            _ => None,
        })
        .collect();
    assert_eq!(explains.len(), 2);
    for action in &explains {
        let command = action.command.as_ref().unwrap();
        assert_eq!(command.command, "rubycritic-lsp.explain");
        let arguments = command.arguments.as_ref().unwrap();
        assert_eq!(
            action.title,
            format!("Explain {}", arguments[0].as_str().unwrap())
        );
        assert!(
            arguments[1].as_str().unwrap().starts_with("# Fixing "),
            "{}",
            arguments[1].as_str().unwrap()
        );
    }
    client.take_published_diagnostics();

    // With the UtilityFunction action's edit applied, its diagnostic is
    // gone.
    change(&mut client, &a, 2, A_DISABLED);
    let _ = client.rating_lens_title(&a);
    let published = client.take_published_diagnostics();
    let after = last_diagnostics_for(&published, &a).unwrap();
    assert_eq!(after.len(), 2, "{after:?}");
    assert!(
        after.iter().all(|diagnostic| diagnostic.code
            != Some(lsp_types::NumberOrString::String(
                "UtilityFunction".to_string()
            ))),
        "{after:?}"
    );

    assert!(client.shutdown().success());
}

/// A request on the def row (0-based 1), where `def double(a)` is 15
/// characters.
fn code_action_params(uri: &lsp_types::Uri, line: u32) -> CodeActionParams {
    CodeActionParams {
        text_document: TextDocumentIdentifier { uri: uri.clone() },
        range: Range::new(Position::new(line, 0), Position::new(line, 0)),
        context: CodeActionContext {
            diagnostics: Vec::new(),
            only: Some(vec![CodeActionKind::QUICKFIX]),
            trigger_kind: None,
        },
        work_done_progress_params: WorkDoneProgressParams::default(),
        partial_result_params: PartialResultParams::default(),
    }
}

fn change(client: &mut Client, uri: &lsp_types::Uri, version: i32, text: &str) {
    client.notify::<DidChangeTextDocument>(DidChangeTextDocumentParams {
        text_document: VersionedTextDocumentIdentifier {
            uri: uri.clone(),
            version,
        },
        content_changes: vec![TextDocumentContentChangeEvent {
            range: None,
            range_length: None,
            text: text.to_string(),
        }],
    });
}

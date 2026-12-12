//! `rubycritic-lsp` with a `.rubycritic.yml` that turns smells off and
//! `# rubycritic:disable` comments: the settings load at `initialize`
//! (an unknown smell name fails it), and a comment in the buffer drops its
//! smells on `didChange`, before the file is saved.

mod support;

use lsp_types::notification::{DidChangeTextDocument, DidOpenTextDocument};
use lsp_types::{
    DidChangeTextDocumentParams, DidOpenTextDocumentParams, NumberOrString,
    PublishDiagnosticsParams, TextDocumentContentChangeEvent, TextDocumentItem, Uri,
    VersionedTextDocumentIdentifier,
};
use support::{last_diagnostics_for, uri, Client, TempDir};

/// A class with no comment (`IrresponsibleModule`) and a method that uses
/// no instance state (`UtilityFunction`).
const A: &str = "\
class Counter
  def total(values)
    values.sum + values.size
  end
end
";

/// `A` with the `UtilityFunction` disabled on the `def` line.
const A_WITH_DISABLE_COMMENT: &str = "\
class Counter
  def total(values) # rubycritic:disable Reek/UtilityFunction
    values.sum + values.size
  end
end
";

/// `A` with a disable comment naming no smell `.rubycritic.yml` accepts.
const A_WITH_UNKNOWN_NAME: &str = "\
class Counter
  def total(values) # rubycritic:disable Reek/Utility
    values.sum + values.size
  end
end
";

#[test]
fn the_settings_and_the_buffers_comments_drop_smells() {
    let workspace = TempDir::new("smell-settings");
    std::fs::write(
        workspace.path.join(".rubycritic.yml"),
        "Reek/IrresponsibleModule:\n  Enabled: false\n",
    )
    .unwrap();
    std::fs::write(workspace.path.join("a.rb"), A).unwrap();
    let a = uri(&workspace.path.join("a.rb"));

    let mut client = Client::start(&workspace.path, false);

    // didOpen: `.rubycritic.yml` drops `IrresponsibleModule`.
    open(&mut client, &a, A);
    client.rating_lens_title(&a);
    assert_eq!(
        codes(&client.take_published_diagnostics(), &a),
        ["UtilityFunction"]
    );

    // didChange: the comment in the buffer drops `UtilityFunction`, with
    // the file on disk unchanged.
    change(&mut client, &a, 2, A_WITH_DISABLE_COMMENT);
    client.rating_lens_title(&a);
    assert_eq!(
        codes(&client.take_published_diagnostics(), &a),
        Vec::<String>::new()
    );

    // didChange: an unknown name in a comment is shown as an error, and
    // no diagnostics are published.
    change(&mut client, &a, 3, A_WITH_UNKNOWN_NAME);
    client.rating_lens_title(&a);
    let shown = client.take_shown_messages();
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(
        shown[0].contains("Unknown smell \"Reek/Utility\""),
        "{shown:?}"
    );
    assert!(client.take_published_diagnostics().is_empty());

    assert!(client.shutdown().success());
}

#[test]
fn an_unknown_smell_name_in_rubycritic_yml_fails_initialize() {
    let workspace = TempDir::new("smell-settings-unknown");
    std::fs::write(
        workspace.path.join(".rubycritic.yml"),
        "Flog/HighComplexit:\n  Enabled: false\n",
    )
    .unwrap();

    let (message, status) = Client::initialize_error(&workspace.path);
    assert!(
        message.contains("Unknown smell \"Flog/HighComplexit\""),
        "{message}"
    );
    assert!(!status.success());
}

#[test]
fn an_engine_setting_changes_the_diagnostics() {
    let workspace = TempDir::new("smell-settings-engine");
    std::fs::write(
        workspace.path.join(".rubycritic.yml"),
        "Reek/TooManyStatements:\n  MaxStatements: 2\n",
    )
    .unwrap();
    std::fs::write(workspace.path.join("long.rb"), LONG_WITH_MANY_STATEMENTS).unwrap();
    let long = uri(&workspace.path.join("long.rb"));

    let mut client = Client::start(&workspace.path, false);
    open(&mut client, &long, LONG_WITH_MANY_STATEMENTS);
    client.rating_lens_title(&long);
    assert!(codes(&client.take_published_diagnostics(), &long)
        .contains(&"TooManyStatements".to_string()));

    // The buffer's text alone decides the diagnostics, so a shorter
    // version in the buffer drops the smell before the file is saved.
    change(&mut client, &long, 2, LONG_WITH_FEW_STATEMENTS);
    client.rating_lens_title(&long);
    assert!(!codes(&client.take_published_diagnostics(), &long)
        .contains(&"TooManyStatements".to_string()));

    assert!(client.shutdown().success());
}

#[test]
fn an_unknown_engine_option_fails_initialize() {
    let workspace = TempDir::new("smell-settings-engine-unknown");
    std::fs::write(
        workspace.path.join(".rubycritic.yml"),
        "Reek/TooManyStatements:\n  MaxStatementss: 2\n",
    )
    .unwrap();

    let (message, status) = Client::initialize_error(&workspace.path);
    assert!(
        message.contains("Unknown key \"MaxStatementss\" under Reek/TooManyStatements"),
        "{message}"
    );
    assert!(!status.success());
}

/// A `TooManyStatements` under `MaxStatements: 2`, six statements.
const LONG_WITH_MANY_STATEMENTS: &str = "\
class Counter
  def total(values)
    total = 0
    values.each { |value| total += value }
    values.each { |value| total += value if value.odd? }
    values.each { |value| total += value if value.even? }
    total > 100
  end
end
";

/// The method with two statements, which no `MaxStatements` reports.
const LONG_WITH_FEW_STATEMENTS: &str = "\
class Counter
  def total(values)
    values.sum > 100
  end
end
";

fn open(client: &mut Client, uri: &Uri, text: &str) {
    let text_document = TextDocumentItem {
        uri: uri.clone(),
        language_id: "ruby".to_string(),
        version: 1,
        text: text.to_string(),
    };
    client.notify::<DidOpenTextDocument>(DidOpenTextDocumentParams { text_document });
}

fn change(client: &mut Client, uri: &Uri, version: i32, text: &str) {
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

/// The codes of the last diagnostics published for `uri`.
fn codes(published: &[PublishDiagnosticsParams], uri: &Uri) -> Vec<String> {
    last_diagnostics_for(published, uri)
        .expect("diagnostics were published")
        .iter()
        .map(|diagnostic| match &diagnostic.code {
            Some(NumberOrString::String(code)) => code.clone(),
            other => panic!("not a string code: {other:?}"),
        })
        .collect()
}

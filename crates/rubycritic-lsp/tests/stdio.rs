//! `rubycritic-lsp` over stdio, in a workspace of two files: the
//! complexity follows the unsaved buffer, Flay's smells follow saves
//! (across files), a buffer that does not parse keeps its last
//! diagnostics and rating, and hovering over a diagnostic's line shows its
//! smell's documentation.

mod support;

use lsp_types::notification::{
    DidChangeTextDocument, DidCloseTextDocument, DidOpenTextDocument, DidSaveTextDocument,
};
use lsp_types::request::{CodeLensRefresh, HoverRequest, Request as _};
use lsp_types::{
    DidChangeTextDocumentParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams,
    DidSaveTextDocumentParams, HoverContents, HoverParams, NumberOrString, Position,
    PublishDiagnosticsParams, TextDocumentContentChangeEvent, TextDocumentIdentifier,
    TextDocumentItem, TextDocumentPositionParams, Uri, VersionedTextDocumentIdentifier,
};
use support::{last_diagnostics_for, uri, Client, RatingLens, TempDir};

const A: &str = "\
# Counts.
class Counter
  def one
    1
  end
end
";

/// `A` with a method that has branches, so a higher Flog score.
const A_WITH_BRANCHES: &str = "\
# Counts.
class Counter
  def one
    1
  end

  def pick(value)
    if value > 1
      value.round
    elsif value < 0
      value.abs
    else
      value.floor
    end
  end
end
";

/// `A` with the method `B` has, which Flay reports as duplicated.
const A_WITH_B_METHOD: &str = "\
# Counts.
class Counter
  def one
    1
  end

  def flay(parts)
    parts -= 1
    parts -= 2
    parts -= 3
    parts -= 4
  end
end
";

const B: &str = "\
# Flays.
class Ramsay
  def flay(parts)
    parts -= 1
    parts -= 2
    parts -= 3
    parts -= 4
  end
end
";

const SYNTAX_ERROR: &str = "\
# Counts.
class Counter
  def one(
end
";

#[test]
fn the_buffer_and_saves_update_diagnostics_and_rating_lenses() {
    let workspace = TempDir::new("stdio");
    let lib = workspace.path.join("lib");
    std::fs::create_dir_all(&lib).unwrap();
    std::fs::write(lib.join("a.rb"), A).unwrap();
    std::fs::write(lib.join("b.rb"), B).unwrap();
    let a = uri(&lib.join("a.rb"));
    let b = uri(&lib.join("b.rb"));

    let mut client = Client::start(&workspace.path, true);

    // didOpen
    open(&mut client, &b, B);
    open(&mut client, &a, A);
    let opened = lens(&mut client, &a);
    assert_eq!(lens(&mut client, &b).duplication, 0);
    let published = client.take_published_diagnostics();
    assert!(last_diagnostics_for(&published, &a).is_some());
    assert!(last_diagnostics_for(&published, &b).is_some());
    assert_eq!(
        client.take_server_requests(),
        [CodeLensRefresh::METHOD, CodeLensRefresh::METHOD]
    );

    // hover: the line of each of `b.rb`'s diagnostics shows its message;
    // the line after the last does not.
    let b_diagnostics = last_diagnostics_for(&published, &b).unwrap();
    assert!(!b_diagnostics.is_empty());
    for diagnostic in b_diagnostics {
        let markdown = hover(&mut client, &b, diagnostic.range.start.line)
            .expect("a hover on the diagnostic's line");
        assert!(markdown.contains(&diagnostic.message), "{markdown}");
    }
    assert_eq!(hover(&mut client, &b, B.lines().count() as u32), None);

    // didChange: the complexity is the buffer's, not the file's on disk.
    change(&mut client, &a, 2, A_WITH_BRANCHES);
    let changed = lens(&mut client, &a);
    assert!(
        changed.complexity > opened.complexity,
        "{changed:?} after {opened:?}"
    );
    let published = client.take_published_diagnostics();
    assert_eq!(
        published
            .iter()
            .map(|params| (&params.uri, params.version))
            .collect::<Vec<_>>(),
        [(&a, Some(2))]
    );
    assert_eq!(client.take_server_requests(), [CodeLensRefresh::METHOD]);

    // didChange then didSave: Flay finds the method both files have, so
    // both files get a DuplicateCode diagnostic and `b.rb`'s lens changes.
    change(&mut client, &a, 3, A_WITH_B_METHOD);
    lens(&mut client, &a);
    assert_eq!(
        duplicate_code_count(&client.take_published_diagnostics(), &a),
        0
    );
    std::fs::write(lib.join("a.rb"), A_WITH_B_METHOD).unwrap();
    client.notify::<DidSaveTextDocument>(DidSaveTextDocumentParams {
        text_document: TextDocumentIdentifier { uri: a.clone() },
        text: None,
    });
    let saved = lens(&mut client, &a);
    let b_saved = lens(&mut client, &b);
    assert!(saved.duplication > 0, "{saved:?}");
    assert!(b_saved.duplication > 0, "{b_saved:?}");
    let published = client.take_published_diagnostics();
    assert_eq!(duplicate_code_count(&published, &a), 1);
    assert_eq!(duplicate_code_count(&published, &b), 1);
    client.take_server_requests();

    // didChange with a syntax error: no diagnostics are published and the
    // lens stays.
    change(&mut client, &a, 4, SYNTAX_ERROR);
    assert_eq!(lens(&mut client, &a), saved);
    assert!(client.take_published_diagnostics().is_empty());

    // didClose
    client.notify::<DidCloseTextDocument>(DidCloseTextDocumentParams {
        text_document: TextDocumentIdentifier { uri: a.clone() },
    });
    assert_eq!(client.rating_lens_title(&a), None);
    let published = client.take_published_diagnostics();
    assert_eq!(last_diagnostics_for(&published, &a), Some(&[][..]));

    assert!(client.shutdown().success());
}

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

/// The hover's Markdown at the start of the 0-based `line`.
fn hover(client: &mut Client, uri: &Uri, line: u32) -> Option<String> {
    let params = HoverParams {
        text_document_position_params: TextDocumentPositionParams {
            text_document: TextDocumentIdentifier { uri: uri.clone() },
            position: Position::new(line, 0),
        },
        work_done_progress_params: Default::default(),
    };
    client
        .request::<HoverRequest>(params)
        .map(|hover| match hover.contents {
            HoverContents::Markup(markup) => markup.value,
            other => panic!("not Markdown: {other:?}"),
        })
}

fn lens(client: &mut Client, uri: &Uri) -> RatingLens {
    RatingLens::parse(
        &client
            .rating_lens_title(uri)
            .expect("the buffer has a rating lens"),
    )
}

/// The DuplicateCode diagnostics among the last published for `uri`.
fn duplicate_code_count(published: &[PublishDiagnosticsParams], uri: &Uri) -> usize {
    let duplicate_code = NumberOrString::String("DuplicateCode".to_string());
    last_diagnostics_for(published, uri)
        .unwrap_or_default()
        .iter()
        .filter(|diagnostic| diagnostic.code.as_ref() == Some(&duplicate_code))
        .count()
}

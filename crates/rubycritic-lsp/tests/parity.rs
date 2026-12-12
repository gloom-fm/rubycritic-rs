//! The server against the CLI on the parity fixtures (`parity/fixtures`):
//! after a save, each module's diagnostics are its lines in `lint.txt`
//! and its rating lens has its `rating`, `cost`, `complexity` and
//! `duplication` in `report.json`.
//!
//! The CLI runs in this process (`cli::application::execute`), in the
//! fixture's directory. This file holds one test, so nothing else in the
//! process depends on the working directory.

mod support;

use std::path::Path;
use std::process::Command;

use lsp_types::notification::{DidOpenTextDocument, DidSaveTextDocument};
use lsp_types::{
    Diagnostic, DidOpenTextDocumentParams, DidSaveTextDocumentParams, TextDocumentIdentifier,
    TextDocumentItem,
};
use serde_json::Value;
use support::{last_diagnostics_for, uri, Client, RatingLens, TempDir};

/// The fixtures the CLI exits on with an error, writing no report.
const FIXTURES_THE_CLI_FAILS_ON: [&str; 5] = [
    // `.rubycritic.yml` is empty: `undefined method 'dig' for false`.
    "config_empty",
    // `.rubycritic.yml` is not YAML: `Psych::SyntaxError`.
    "config_invalid",
    // The server does not read coverage. A line count is a float:
    // `ArgumentError`.
    "coverage_float_line",
    // `.resultset.json` has no `timestamp`: `KeyError`.
    "coverage_no_timestamp",
    // Reek raises on `lib/broken.rb`, which Prism cannot parse.
    "syntax_error",
];

#[test]
fn diagnostics_and_rating_lenses_match_the_cli_on_every_fixture() {
    let fixtures = TempDir::new("parity-fixtures");
    let reports = TempDir::new("parity-reports");
    build_fixtures(&fixtures.path);

    let mut names: Vec<String> = std::fs::read_dir(&fixtures.path)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for name in FIXTURES_THE_CLI_FAILS_ON {
        assert!(
            names.iter().any(|fixture| fixture == name),
            "no fixture {name}"
        );
    }

    for name in names
        .iter()
        .filter(|name| !FIXTURES_THE_CLI_FAILS_ON.contains(&name.as_str()))
    {
        let fixture = fixtures.path.join(name);
        let report_directory = reports.path.join(name);
        fill_in_resultset(&fixture);
        run_cli(&fixture, &report_directory);
        assert_server_matches_report(name, &fixture, &report_directory);
    }
}

fn build_fixtures(directory: &Path) {
    let build = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../parity/fixtures/build.sh");
    let status = Command::new(build)
        .arg(directory)
        .status()
        .expect("parity/fixtures/build.sh runs");
    assert!(status.success(), "parity/fixtures/build.sh failed");
}

/// Replaces `@PROJECT@` and `@TIMESTAMP@` in `coverage/.resultset.json` (or
/// `cov/`) as `parity/run.sh` does, so the CLI reads the coverage. Coverage
/// does not change the rating.
fn fill_in_resultset(fixture: &Path) {
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    for directory in ["coverage", "cov"] {
        let path = fixture.join(directory).join(".resultset.json");
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let text = text
            .replace("@PROJECT@", &fixture.to_string_lossy())
            .replace("@TIMESTAMP@", &timestamp.to_string());
        std::fs::write(&path, text).unwrap();
    }
}

/// `rubycritic -f lint -f json --no-browser -p REPORT_DIRECTORY` in the
/// fixture's directory. The status is not checked: the `config` fixture's
/// score is below its `minimum_score`.
fn run_cli(fixture: &Path, report_directory: &Path) {
    let previous = std::env::current_dir().unwrap();
    std::env::set_current_dir(fixture).unwrap();
    let argv = [
        "-f",
        "lint",
        "-f",
        "json",
        "--no-browser",
        "-p",
        &report_directory.to_string_lossy(),
    ]
    .map(str::to_string)
    .to_vec();
    rubycritic_core::cli::application::execute(argv, false);
    std::env::set_current_dir(previous).unwrap();
}

/// Opens every module of `report.json` in the server, saves the first,
/// then compares each module's last diagnostics and its rating lens with
/// the reports.
fn assert_server_matches_report(name: &str, fixture: &Path, report_directory: &Path) {
    let report: Value =
        serde_json::from_slice(&read(&report_directory.join("report.json"))).unwrap();
    let lint = String::from_utf8(read(&report_directory.join("lint.txt"))).unwrap();
    let modules = report["analysed_modules"].as_array().unwrap();

    let mut client = Client::start(fixture, false);
    for module in modules {
        let path = fixture.join(module["path"].as_str().unwrap());
        let text = String::from_utf8(read(&path)).unwrap();
        let text_document = TextDocumentItem {
            uri: uri(&path),
            language_id: "ruby".to_string(),
            version: 1,
            text,
        };
        client.notify::<DidOpenTextDocument>(DidOpenTextDocumentParams { text_document });
    }
    let first_path = fixture.join(modules[0]["path"].as_str().unwrap());
    client.notify::<DidSaveTextDocument>(DidSaveTextDocumentParams {
        text_document: TextDocumentIdentifier {
            uri: uri(&first_path),
        },
        text: None,
    });

    let mut lenses = Vec::new();
    for module in modules {
        let module_path = module["path"].as_str().unwrap();
        let title = client
            .rating_lens_title(&uri(&fixture.join(module_path)))
            .unwrap_or_else(|| panic!("{name}: no lens for {module_path}"));
        lenses.push((module_path, RatingLens::parse(&title)));
    }
    let published = client.take_published_diagnostics();
    assert!(client.shutdown().success());

    let mut server_lint_blocks = Vec::new();
    for module in modules {
        let module_path = module["path"].as_str().unwrap();
        let module_uri = uri(&fixture.join(module_path));
        let diagnostics = last_diagnostics_for(&published, &module_uri)
            .unwrap_or_else(|| panic!("{name}: no diagnostics for {module_path}"))
            .to_vec();
        let smells = module["smells"].as_array().unwrap();
        assert_eq!(
            diagnostics.len(),
            smells.len(),
            "{name}: {module_path}: one diagnostic per smell"
        );
        for (diagnostic, smell) in diagnostics.iter().zip(smells) {
            assert_diagnostic_matches_smell(name, module_path, diagnostic, smell);
        }
        if !diagnostics.is_empty() {
            server_lint_blocks.push(lint_block(&diagnostics, smells));
        }
    }

    let expected_lenses: Vec<(&str, RatingLens)> = modules
        .iter()
        .map(|module| {
            let lens = RatingLens {
                rating: module["rating"].as_str().unwrap().to_string(),
                cost: module["cost"].as_f64().unwrap(),
                complexity: module["complexity"].as_f64().unwrap(),
                duplication: module["duplication"].as_i64().unwrap(),
            };
            (module["path"].as_str().unwrap(), lens)
        })
        .collect();
    assert_eq!(lenses, expected_lenses, "{name}: rating lenses");

    let mut cli_lint_blocks = lint_blocks(&lint);
    cli_lint_blocks.sort();
    server_lint_blocks.sort();
    assert_eq!(server_lint_blocks, cli_lint_blocks, "{name}: lint.txt");
}

fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The diagnostic's code is the smell's type, its range is on the line of
/// the smell's first location in the module's file, and the smell's other
/// locations are its related information.
fn assert_diagnostic_matches_smell(
    name: &str,
    module_path: &str,
    diagnostic: &Diagnostic,
    smell: &Value,
) {
    let locations = locations(smell);
    let index = locations
        .iter()
        .position(|(path, _)| path == module_path)
        .unwrap_or(0);
    let related: Vec<String> = locations
        .iter()
        .enumerate()
        .filter(|(other_index, _)| *other_index != index)
        .map(|(_, (path, line))| format!("{path}:{line}"))
        .collect();
    let context = format!("{name}: {module_path}: {}", diagnostic.message);

    assert_eq!(
        diagnostic.code,
        Some(lsp_types::NumberOrString::String(
            smell["type"].as_str().unwrap().to_string()
        )),
        "{context}"
    );
    assert_eq!(
        i64::from(diagnostic.range.start.line),
        locations[index].1 - 1,
        "{context}"
    );
    let server_related: Vec<String> = diagnostic
        .related_information
        .iter()
        .flatten()
        .map(|information| information.message.clone())
        .collect();
    assert_eq!(server_related, related, "{context}");
}

fn locations(smell: &Value) -> Vec<(String, i64)> {
    smell["locations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|location| {
            (
                location["path"].as_str().unwrap().to_string(),
                location["line"].as_i64().unwrap(),
            )
        })
        .collect()
}

/// The module's lines as `lint.txt` has them: `location: message`, with
/// the smell's first location.
fn lint_block(diagnostics: &[Diagnostic], smells: &[Value]) -> Vec<String> {
    diagnostics
        .iter()
        .zip(smells)
        .map(|(diagnostic, smell)| {
            let (path, line) = &locations(smell)[0];
            format!("{path}:{line}: {}", diagnostic.message)
        })
        .collect()
}

/// `lint.txt`'s modules: each module's lines end with a newline and the
/// modules are joined with newlines, so a module's lines are a run of
/// lines that are not empty (a module with no smells has none).
fn lint_blocks(lint: &str) -> Vec<Vec<String>> {
    lint.split('\n')
        .collect::<Vec<_>>()
        .split(|line| line.is_empty())
        .filter(|block| !block.is_empty())
        .map(|block| block.iter().map(|line| line.to_string()).collect())
        .collect()
}

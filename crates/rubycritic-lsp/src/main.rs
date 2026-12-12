//! `rubycritic-lsp`: a language server on stdin and stdout that publishes
//! RubyCritic's smells as diagnostics, the module's rating as a code lens,
//! and each smell's documentation on hover, while a Ruby file is being
//! edited.
//!
//! Reek's smells get the authored pages in `docs/` (hover, remediation);
//! `reek_docs/` holds the unmodified upstream copies.

mod code_lens;
mod diagnostics;
mod docs;
mod file_uri;
mod hover;
// The unmodified upstream copies, kept as the reference `docs/` restate.
#[allow(dead_code)]
mod reek_docs;
mod server;

use std::process::ExitCode;

use lsp_server::Connection;

fn main() -> ExitCode {
    let (connection, io_threads) = Connection::stdio();
    // `server::run` drops the connection, which ends the writer thread.
    let result = server::run(connection);
    let joined = io_threads.join();
    match result.and(joined.map_err(Into::into)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rubycritic-lsp: {error}");
            ExitCode::FAILURE
        }
    }
}

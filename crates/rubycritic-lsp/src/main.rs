//! `rubycritic-lsp`: a language server on stdin and stdout that publishes
//! RubyCritic's smells as diagnostics, the module's rating as a code lens,
//! and each smell's documentation on hover, while a Ruby file is being
//! edited.

mod code_action;
mod code_lens;
mod diagnostics;
mod docs;
mod file_uri;
mod hover;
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

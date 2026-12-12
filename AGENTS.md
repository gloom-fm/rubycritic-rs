# AGENTS.md

A Rust port of the RubyCritic 5.0.0 Ruby gem. `rubycritic` (CLI) and
`rubycritic-lsp` (language server) are built on the external engine crates
`flay-core`, `flog-core` and `reek-core`. The product is byte-for-byte
agreement with RubyCritic 5.0.0's output, so **behavioral parity is the
primary constraint** — not idiom, not refactoring.

## Commands

```sh
cargo build --release                                # target/release/rubycritic, rubycritic-lsp
cargo test --workspace
cargo test -p rubycritic-core --test analysers_reek_smells   # one test file
cargo test -p rubycritic-lsp  --test stdio          # LSP over stdio
cargo clippy --all-targets --workspace -- -D warnings   # what CI runs (with --locked)
cargo fmt --all                                         # default rustfmt (max 100)
```

CI enforces `cargo fmt --all -- --check`; run `cargo fmt --all` alongside clippy.

Parity harness (needs Ruby 3.3+, rbenv, and the oracle gems):

```sh
(cd parity && BUNDLE_PATH=vendor/bundle bundle install)
cargo build --release
parity/check.sh                    # all cases
parity/check.sh coverage           # substring filter over the case list, not a fixture name
```

Gem packaging (CI job `gem`): `gem build rubycritic-rs.gemspec` then
`gem install --local rubycritic-rs-*.gem`; `ext/rubycritic/extconf.rb`
generates a Makefile that runs `cargo build --release --locked` for both
binaries. Releases follow `docs/releasing.md`.

## Layout and data flow

```
crates/rubycritic-core/   library: analysers, core model, generators, cli parsing, SCM
crates/rubycritic-cli/    the `rubycritic` binary: argv -> application::execute -> exit status
crates/rubycritic-lsp/    the `rubycritic-lsp` binary (stdin/stdout JSON-RPC)
ext/ lib/ bin/            the Ruby gem: Binary.path, RakeTask, exec wrappers
parity/                   oracle-vs-binary harness and fixtures
test/samples/             Ruby sample files the crate tests analyse
docs/                     user docs (not shipped in the gem)
DIVERGENCES.md            the register of accepted differences from RubyCritic 5.0.0
```

CLI flow (`cli::application::run`): `cli::options::parse` (argv merged over
`.rubycritic.yml`, argv wins unless empty) → `Configuration::set` →
`commands::execute` by `Config.mode` (Version / Help / Default /
CompareBranches+Ci) → `reporter::generate_report` → `StatusReporter`
(`status`, `status_message`).

Analysis flow (`analysers::run`, order is load-bearing because cost depends
on it): source_locator (minus `AllSmells: Exclude` files) → flay smells →
flog smells → reek smells → drop disabled smells → complexity → attributes
→ churn → coverage. Then `revision_comparator::set_statuses`.

LSP flow: `server.rs` holds one `Configuration`, a `BufferAnalyser`
(Flog + Reek on unsaved text) and a `WorkspaceFlay` (Flay re-run across all
files on save, because Flay cannot drop a single file's nodes). Flog/Reek
follow edits; Flay and the duplication part of the rating follow saves.
`.rubycritic.yml` errors fail `initialize` rather than the buffer analysis.

## Conventions

- Every item carries a doc comment naming the Ruby original it mirrors
  (`` /// `Config#set`. `, ``//! `templates/layouts/application.html.erb``,
  ``/// `AnalysersRunner.new(paths).run` ``). Keep these when adding or
  changing code; they are the map back to upstream and the reason parity
  holds. Comments here are documentation, not noise.
- Module paths mirror RubyCritic's namespaces: `analysers::flay_smells` =
  `RubyCritic::Analyser::FlaySmells`, `core::analysed_module` =
  `RubyCritic::AnalysedModule`. One `mod.rs` per group.
- Ruby semantics live in dedicated shim modules and must be used instead of
  Rust equivalents: `ruby_sort::ruby_qsort` (Ruby's *unstable* qsort —
  report ordering depends on it, never `sort_unstable`/`sort_by`),
  `ruby_float` (`Float#to_s`, `Float#round`), `ruby_string` (lenient
  `String#to_i`, strict `Integer()`), `ruby_json`/`ruby_json_parse`
  (`JSON.dump` of the json gem 3.2.0), `ruby_file` (`expand_path`, `glob`,
  `cleanpath`, `fnmatch`). Some live in the engine crates and are re-exported.
- Errors are Ruby exceptions, not Rust ones: `error::Error::{InvalidOption,
  Abort, Exception { class, message }}` maps to OptionParser's rescue,
  `Kernel#abort`, and an uncaught exception. `Error::io` builds Ruby's
  `Errno::…` message with the syscall name (`"rb_sysopen"` etc.). Failed
  runs print one line to stderr and exit 1 (no backtrace — that is a listed
  divergence).
- HTML is rendered in Rust as ERB *without* trim mode: whitespace around
  `<% %>` is preserved, so output is byte-identical to upstream templates.
  Static report assets are embedded with `include_bytes!` from
  `crates/rubycritic-core/assets/` (including `vendor/`) via
  `generators/html/assets.rs`; the list must match what upstream copies.
- Tests are ports of upstream Minitest files, named
  `tests/<area>_<subject>.rs` for `test/lib/rubycritic/<area>/<subject>_test.rb`,
  and their module doc names the Ruby file. `test/samples/` is shared with
  upstream; sample paths are relative to the repo root, resolved with
  `project_path()` (`CARGO_MANIFEST_DIR/../..`).
- Tests that change the process working directory or environment **must**
  hold the provided mutex (`analysers_common::lock_process_state`,
  `report_support::ENVIRONMENT`, `core_support`'s directory guard) — cargo
  runs a test file's tests in threads and cwd/env is process-global. The
  RAII helpers restore on drop including on panic.
- Shared test helpers sit in `tests/<name>_support/mod.rs` (and
  `crates/rubycritic-lsp/tests/support/mod.rs`, whose `Client` spawns the
  binary via `env!("CARGO_BIN_EXE_rubycritic-lsp")` from a temp cwd); unused
  helpers in a given test binary are tolerated with `#![allow(dead_code)]`.
- Fixture data is Ruby: `crates/rubycritic-core/tests/coverage/` holds
  `double.rb` (upstream's `SourceControlSystem::Double`) and
  `.resultset.json`, analysed as coverage inputs, and `.reek.yml` at the repo
  root is read by the tests that run Reek over `test/samples` (it excludes
  `test/samples/reek/excluded.rb`). Add or remove a file under `test/samples`
  and the counts asserted in several tests move with it.

## Parity rules

- Any change to what `rubycritic` prints, writes, or exits must either keep
  `parity/check.sh` green or add a row to `DIVERGENCES.md` with the RubyCritic
  behaviour, the binary's behaviour and a status. New behaviour with no
  upstream equivalent (e.g. `Flay: Mass`, `# rubycritic:disable`) needs a row.
- `parity/check.sh` runs `parity/fixtures/build.sh` into a temp dir and
  compares exit status, stdout, `git status --porcelain --ignored` and every
  report file for each `FIXTURE|REPORT_DIR|ARGS` case. **stderr is compared
  but only reported** ("note: stderr differs"), so stderr drift does not fail
  the run. `PARITY_FIXTURES` reuses a fixture dir, `PARITY_KEEP` keeps
  outputs, `RUBYCRITIC_BINARY` picks the binary, `RBENV_VERSION` the oracle Ruby.
- `run.sh` rewrites each fixture's `.ruby-version` to the oracle's Ruby,
  because the binary parses with the syntax version that file names (a listed
  divergence). It also strips the oracle's Highcharts `<script>` tag and
  file, and skips `application.js`/`application.css` (charts are redrawn as
  SVG here).
- The `smell_settings` fixture is intentionally not in the case list (Ruby
  ignores those keys); the `engine_settings` fixture mirrors its Reek values
  in a `.reek.yml` so both sides must agree.

## Gotchas

- Engines come from crates.io. To build against sibling checkouts, create
  `.cargo/config.toml` with `[patch.crates-io]` (gitignored, see
  CONTRIBUTING.md), and **never commit a `Cargo.lock` that names local paths**:
  CI and the gem build with `--locked`. Once published, bump
  `[workspace.dependencies]`, delete the patch file and
  `cargo update -p flay-core -p flog-core -p reek-core`.
- All three engines and `rubycritic-core` must pin the same `ruby-prism`
  (`=2.1.0`) or the shared Prism types break. MSRV is 1.88 because of
  `encoding_rs` via `reek-core`.
- `bin/rubycritic` and `bin/rubycritic-lsp` are Ruby wrappers that `exec`
  the compiled binary found by `RubyCritic::Binary.path`:
  `RUBYCRITIC_BINARY` / `RUBYCRITIC_LSP_BINARY`, else the gem's extension
  `bin/`, else `target/release/` in this checkout. They abort with a "build
  it with `cargo build --release`" message otherwise.
- Custom formatters are not supported: `--custom-format` / `formatters`
  writes the built-in reports, then `NotImplementedError`, exit 1
  (`docs/formatters.md`). Same for OptionParser's
  `--*-completion-bash`/`-zsh` switches.
- Beyond upstream, this port reads smell settings and engine settings from
  `.rubycritic.yml` plus `# rubycritic:disable` / `# rubycritic:enable`
  comments (`docs/turning-smells-off.md`, `docs/engine-settings.md`); an
  unknown smell name, key or wrongly typed value stops the run with exit 1.
  Reek option names are capitalized here (`MaxStatements`) but merged over
  `.reek.yml`'s snake case per option, `.rubycritic.yml` winning.
- Branch snapshots are JSON under a CRC-32-named directory, not Marshal under
  MD5, so the two programs never read each other's snapshots.
- Report tests copy the project into a temp directory
  (`report_support::project_copy`), delete the previous reports there
  (`report.json`, `lint.txt`, `*.html`, `assets/`, `test/`), then `chdir`
  into it so they keep the Ruby tests' relative paths. Those paths are
  gitignored under `test/samples/` for strays left in the checkout.
- `docs/plans/PORTING.md` is referenced by older text in `DIVERGENCES.md`
  but no longer exists in the repo.
- Upstream design questions belong in whitesmith/rubycritic; issues here are
  about the port.

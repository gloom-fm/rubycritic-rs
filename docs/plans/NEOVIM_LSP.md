# Showing RubyCritic results inline in Neovim

Plan for a language server, `rubycritic-lsp`, that shows smells as
diagnostics and the module's rating as a code lens while a Ruby file is
being edited. File paths are relative to the directory
holding the `rubycritic-rs`, `flay-rs`, `flog-rs` and `reek-rs` checkouts
(written before this file moved into `rubycritic-rs/docs/plans/`). Under
`rubycritic-rs/`, class and module names are in the `RubyCritic` namespace
unless stated otherwise.

## What the plan rests on

- All three engines can analyse source that is in memory:
  `flog_core::score_source`, `flay_core::parse_source` with
  `Flay::process_parsed`, and `reek_core::examiner::examine` take a `&[u8]`.
  `rubycritic-core` calls the wrappers that read the file
  (`score_file` in `analysers/helpers/flog.rs`, `examine_file` in
  `analysers/helpers/reek.rs`), so an unsaved buffer can be analysed without
  temporary files.
- `analysers::run` cannot be reused: it prints `running <name>` and progress
  dots to stdout (the LSP channel), runs `Analyser::Churn` (`git log`) and
  `Analyser::Coverage`, and the commands write reports under
  `tmp/rubycritic`.
- `AnalysedModule#rating` is `Rating.from_cost(cost)`, and `cost` is the sum
  of the smells' `cost` plus `complexity / COMPLEXITY_FACTOR` (25). Only Flay
  smells have a non-zero `cost` (`mass / 25`). `complexity` is Flog's
  `total_score` for the file, rounded to 2 places (`Analyser::Complexity`).
  Churn, `methods_count` and coverage do not affect the rating.
- Neovim 0.12 configures servers with `vim.lsp.config` and `vim.lsp.enable`;
  nvim-lspconfig is not needed. `vim.lsp.codelens.enable()` shows code
  lenses.

## Decisions

- A separate binary crate, not a subcommand: `Cli::Options::Argv` matches
  Ruby's OptionParser, so `rubycritic lsp` would be read as a path.
- Flog and Reek run on every `didChange`. Flay across files runs on
  `didSave`.
- Between saves, the rating uses the Flay smells from the last save, with
  `complexity` recomputed from the buffer. This way the rating at each save
  matches the CLI, and only its duplication part is out of date while typing.
- `Smell` has no severity field. Every diagnostic uses `Warning`.
- The rating is a code lens on line 1, not a diagnostic.

## 1. Analysing source in `rubycritic-core`

New module `buffer_analysis`: `BufferAnalyser::new(&Configuration)` loads
Flog and `.reek.yml` once, and `BufferAnalyser#analyse(path, source,
flay_smells)` returns an `AnalysedModule` with `smells` and
`complexity` set, so `cost()` and `rating()` work unchanged.

- [x] Flog: one `score_source` call gives both the Flog smells and
  `complexity = round(total_score, 2)`. Move the threshold check and
  `create_smell` out of `FlogSmells::add_smells_to` into a function both
  paths call (`HIGH_COMPLEXITY_SCORE_THRESHOLD`, `smell_type` unchanged)
- [x] Reek: `ReekConfiguration::smells_in_source(path, source)`
  (`directive_for` then `examine`), skipping paths where `path_excluded` is
  true, with `reek_smells::create_smell`
- [x] Flay: the file's smells from the cross-file Flay run (section 4),
  passed in
- [x] A Prism parse error returns no result, so the server keeps the last
  diagnostics and rating
- [x] Nothing in this path calls `print_progress`, `announce` or `println!`

## 2. `rubycritic-rs/crates/rubycritic-lsp` (binary `rubycritic-lsp`)

- [x] Workspace member using `lsp-server` and `lsp-types` (synchronous, no
  async runtime)
- [x] `initialize`: `set_current_dir` to the workspace root
  (`AppConfiguration::from_default_path`, the `.ruby-version` search and
  `.rubycritic.yml` resolve from the current directory), build the
  `Configuration` once, advertise `TextDocumentSyncKind::FULL` and a code
  lens provider
- [x] `didOpen` / `didChange`: analyse the full text, publish diagnostics,
  send `workspace/codeLens/refresh`. Neovim debounces `didChange`
  (`flags.debounce_text_changes`, 150 ms by default)
- [x] `didClose`: publish empty diagnostics and drop the buffer's state
- [x] State: the workspace `Flay` index, the Flay smells per file from the
  last save, and the last `AnalysedModule` per open buffer
- [x] `Smell` to `Diagnostic`:
  - `range`: the first `Location` in this file (a Flay smell's locations
    are sorted by path, so its first can be in another file), line minus 1,
    the whole line
  - `relatedInformation`: the other `Location`s
  - `message`: `Smell#to_s` (the text in `lint.txt`)
  - `code`: `smell_type`
  - `codeDescription.href`: `Smell#doc_url`
  - `source`: `"rubycritic"`
  - `severity`: `Warning`

## 3. The rating as a code lens

- [x] `textDocument/codeLens`: one lens on line 0, e.g.
  `Rating: C  (cost 5.84, complexity 96.0, duplication 50)`, from
  `AnalysedModule#rating`, `cost`, `complexity` and `duplication`, printed
  with `ruby_float::float_to_s` as in the HTML report

## 4. Flay across files, on save

- [x] `initialize`: parse every file under the configured paths (minus
  `.flayignore`, through `path_expander::filter_files`) with `parse_source`,
  then `analyze`
- [x] `didSave`: replace the file's parsed tree with the saved text, run
  `analyze` again, build smells and add up `duplication` as
  `FlaySmells::run` does, then publish diagnostics and refresh the code lens
  for every open file whose Flay smells changed
- [x] Check whether `Flay` can drop one file's nodes without processing every
  file again. If not, rebuild from the stored `ParsedFile`s on each save,
  without parsing them again. It cannot: `analyze` deletes the buckets with
  one node, files are numbered by position, and the order of `hashes` (the
  order of the smells) follows the order the files were processed in.
  `WorkspaceFlay` (`rubycritic-core/src/workspace_flay.rs`) rebuilds from
  the stored `ParsedFile`s, reading the saved file and any new file from
  disk

## 5. Tests

- [x] Parity with the CLI: for each fixture under `rubycritic-rs/parity/`,
  after a save, each file's diagnostics match its lines in `lint.txt`, and
  its `rating`, `cost`, `complexity` and `duplication` match its entry in
  `report.json`. `rubycritic-lsp/tests/parity.rs` builds the fixtures with
  `parity/fixtures/build.sh` and runs the CLI in the test process
  (`cli::application::execute`). It skips the five fixtures the CLI
  exits on with an error (`config_empty`, `config_invalid`,
  `coverage_float_line`, `coverage_no_timestamp`, `syntax_error`)
- [x] Stdio test of the binary: `initialize`, `didOpen`, `didChange` (checks
  `complexity` changes), `didSave` (checks the Flay smells and another
  file's code lens change), and a buffer with a syntax error (checks the
  last rating stays): `rubycritic-lsp/tests/stdio.rs`

## 6. Neovim config, packaging and docs

- [x] `~/.config/nvim/lsp/rubycritic.lua`:

  ```lua
  return {
    cmd = { "rubycritic-lsp" },
    filetypes = { "ruby" },
    root_markers = { ".rubycritic.yml", ".reek.yml", "Gemfile", ".git" },
  }
  ```

- [x] In `~/.config/nvim/lua/plugins/lsp/init.lua`, next to `ruby_lsp`:
  `vim.lsp.enable("rubycritic")` and `vim.lsp.codelens.enable(true)`
- [x] `rubycritic-rs/ext/rubycritic/extconf.rb` installs `rubycritic-lsp`
  next to `rubycritic`
- [x] `rubycritic-rs/docs/neovim.md` with the config above. This is a new
  feature, not a difference from the Ruby version, so it does not go in
  `rubycritic-rs/DIVERGENCES.md`

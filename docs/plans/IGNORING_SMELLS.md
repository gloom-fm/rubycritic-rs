# Ignoring smells with `.rubycritic.yml` and inline comments

Plan for turning smells off the way RuboCop turns cops off: by name in
`.rubycritic.yml`, by file with `Exclude` globs, and inline with
`# rubycritic:disable` comments. It applies to both the `rubycritic` binary
and `rubycritic-lsp`. File paths are relative to the directory
holding the `rubycritic-rs`, `flay-rs`, `flog-rs` and `reek-rs` checkouts
(written before this file moved into `rubycritic-rs/docs/plans/`). Under
`rubycritic-rs/`, class and module names are in the `RubyCritic` namespace
unless stated otherwise.

## What the plan rests on

- `.rubycritic.yml` is read by `Cli::Options::File`
  (`rubycritic-core/src/cli/file.rs`), which keeps only the keys it knows.
  `rubycritic-lsp` reads it in `Server::new` (`rubycritic-lsp/src/server.rs`).
  The Ruby oracle (`parity/oracle.rb`) also ignores keys it does not know,
  so existing files and fixtures are unaffected.
- Reek smells can already be turned off through `.reek.yml` (`exclude_paths`,
  `detectors.<Name>.enabled`, `detectors.<Name>.exclude`, `directories`) and
  `# :reek:<Name>` comments. Both programs honor them. This plan leaves
  them as they are and adds its own settings on top.
- Flog smells (`HighComplexity`, `VeryHighComplexity`) and Flay smells
  (`DuplicateCode`) have no way to be turned off, except `.flayignore`,
  which takes whole files out of Flay.
- `Smell` has `analyser` (`Analyser::Flay`, `Flog`, `Reek`) and `smell_type`.
- `AnalysedModule#cost` is the sum of its smells' `cost` plus
  `complexity / COMPLEXITY_FACTOR`. Only Flay smells have a non-zero `cost`
  (`mass / 25`).
- `FlaySmells::run` pushes the same `Smell` into the module of every file
  the duplication is in, and adds each node's mass to its file's
  `duplication`.
- `ruby_file::fnmatch(pattern, path, pathname)` ports `File.fnmatch?`
  with `FNM_PATHNAME` only. Braces are literal (no `FNM_EXTGLOB`).
- `analysers/simple_cov.rs` (`comments_in`) already gets each `#`
  comment's line, column and text from Prism.

## Decisions

- Both the binary and the LSP drop the disabled smells, so after a save
  the LSP's diagnostics and rating still match the CLI's.
- Disabled smells are dropped before `cost` is computed, so a disabled
  Flay smell adds nothing to `cost` or the rating. `duplication` still
  includes its nodes' mass.
- Only `.rubycritic.yml` at the root (the current directory, the
  workspace root for the LSP) is read. No nested files, no `inherit_from`.
- Keys: `AllSmells`, `Enabled`, `Exclude`.
- A smell's name is `<Analyser>/<smell_type>`: `Flay/DuplicateCode`,
  `Flog/HighComplexity`, `Flog/VeryHighComplexity`, `Reek/<detector>`.
  The analyser name alone (`Flay`, `Flog`, `Reek`) covers all of its
  smells, as a RuboCop department does.
- An unknown smell name, an unknown key under a smell, or a value of the
  wrong type raises an error and stops the run (the binary exits 1; the LSP
  fails `initialize`). They are not skipped.

## 1. Settings in `.rubycritic.yml`

```yaml
AllSmells:
  Exclude:
    - "db/schema.rb"
    - "vendor/**/*"

Flog/HighComplexity:
  Enabled: false

Reek/FeatureEnvy:
  Exclude:
    - "app/serializers/**/*.rb"

Flay:
  Exclude:
    - "spec/**/*"
```

- [x] Parse `AllSmells` and every key containing `/` or equal to `Flay`,
  `Flog` or `Reek` from the YAML `Cli::Options::File` already loads.
  The other keys stay as `Cli::Options::File` reads them today
- [x] `Enabled: false` drops every smell with that name
- [x] `Exclude` under a smell drops that smell in files matching one of the
  globs
- [x] `AllSmells: Exclude` removes matching files from the analysis: they
  get no `AnalysedModule` and are not given to Flay (see section 3)
- [x] When both the analyser and the full name are configured, the full
  name's `Enabled` wins, as in RuboCop
- [x] Globs are matched against the path relative to the root, with
  `FNM_PATHNAME` and `FNM_EXTGLOB` as RuboCop does. Add `FNM_EXTGLOB`
  (brace expansion) to `ruby_file::fnmatch` behind a parameter, leaving
  existing callers unchanged
- [x] The list of valid names: the three Flog/Flay names above plus Reek's
  detector names from `reek_core::detectors`

## 2. Inline comments

- [x] `# rubycritic:disable <names>` on a line with only whitespace before
  it disables the named smells from that line until a
  `# rubycritic:enable <names>` naming them, or the end of the file
- [x] The same comment after code on a line disables them for that line
  only
- [x] `<names>` is a comma-separated list of names as in section 1, or
  `all`
- [x] An unknown name in a comment raises, as in `.rubycritic.yml`
- [x] Comments come from Prism, as in `simple_cov.rs`'s `comments_in`.
  Move that function where both can use it rather than copying it
- [x] A smell is dropped from a module when every one of its locations in
  that module's file is on a disabled line (a Flog smell has one location,
  the `def` line; a Reek smell has one per line in `lines`)

## 3. Applying the settings in `rubycritic-core`

- [x] A new module holding the parsed settings, with one check: is the
  smell with this name disabled in this file at these lines
- [x] `analysers::run`: drop disabled smells from each module after the
  Reek step and before `Complexity`, reading each file's comments once
- [x] `BufferAnalyser::analyse`: drop disabled smells after collecting
  Flay, Flog and Reek smells, using the comments in `source`
- [x] Flay: filter per module, using only the smell's locations in that
  module's file, so a disable comment in `a.rb` keeps the duplication in
  `b.rb`
- [x] `AllSmells: Exclude`: remove matching paths from what `SourceLocator`
  returns, in `analysers::run` and in `WorkspaceFlay` (`paths_for_flay`)
- [x] Compare and CI modes read the settings once, from the current
  directory, and apply them to both branches

## 4. `rubycritic-lsp`

- [x] The settings load in `Server::new` with the `Configuration`
- [x] Comments are read from the buffer on every `didChange`, so a
  `# rubycritic:disable` takes effect before the file is saved

## 5. Tests

- [x] Unit tests for parsing the settings: `Enabled`, `Exclude`,
  `AllSmells: Exclude`, analyser name vs. full name, each error
- [x] Unit tests for comments: a comment on its own line until `enable`,
  until the end of the file, after code, `all`, an unknown name
- [x] A Flay smell disabled in one of its files stays in the other
- [x] A disabled Flay smell lowers `cost` and leaves `duplication` alone
- [x] Fixtures under `rubycritic-rs/parity/fixtures/` with a
  `.rubycritic.yml` and disable comments. These differ from the Ruby
  oracle on purpose: `parity/check.sh` skips them, and
  `rubycritic-lsp/tests/parity.rs` still checks that the LSP matches the CLI
  on them

## 6. Docs

- [x] `rubycritic-rs/README.md`: the keys and comments
- [x] `rubycritic-rs/docs/neovim.md`: the server honors them, and
  inline comments apply before saving
- [x] `rubycritic-rs/DIVERGENCES.md`: a row for the new keys and comments
  (the Ruby `rubycritic-rs` ignores both)

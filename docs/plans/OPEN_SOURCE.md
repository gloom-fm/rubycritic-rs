# Packaging for open source

Plan for turning this workspace into five repositories that can be
published: the three engines, `rubycritic-rs`, and a Neovim plugin pulled
out of `~/.config/nvim/lsp/rubycritic.lua`. Nothing is pushed; every step
here is local. File paths are relative to the directory
holding the `rubycritic-rs`, `flay-rs`, `flog-rs` and `reek-rs` checkouts
(written before this file moved into `rubycritic-rs/docs/plans/`).

## What the plan rests on

- Four Cargo workspaces, each also a Ruby gem:

  | Directory | Crates | Binary | Gem | Git |
  | --- | --- | --- | --- | --- |
  | `flog-rs` | `flog-core`, `flog-cli`, `ext/flog_rs` (`publish = false`) | `flog-rs` | `flog_rs` | none (now a git repo) |
  | `flay-rs` | `flay-core`, `flay-cli`, `ext/flay_rs` (`publish = false`) | `flay-rs` | `flay_rs` | none (now a git repo) |
  | `reek-rs` | `reek-core`, `reek-cli`, `ext/reek_rs` (`publish = false`) | `reek-rs` | `reek_rs` | none (now a git repo) |
  | `rubycritic-rs` | `rubycritic-core`, `rubycritic-cli`, `rubycritic-lsp` | `rubycritic`, `rubycritic-lsp` | `rubycritic-rs` | clone of `whitesmith/rubycritic`, all Rust work uncommitted |

- `rubycritic-rs/Cargo.toml` takes `flay-core`, `flog-core` and `reek-core`
  by `path` through `rubycritic-rs/vendor/engines/*`, which are symlinks to
  `../../../flay-rs` etc. `rubycritic-rs.gemspec` packs copies of the
  engine crates through those symlinks so `ext/rubycritic/extconf.rb`
  builds without the network. A clone of `rubycritic-rs` alone does not
  build.
- None of the crate names (`flog-core`, `flay-core`, `reek-core`, the
  `-cli` crates, `rubycritic-core`, `rubycritic-cli`, `rubycritic-lsp`) or
  gem names (`flog_rs`, `flay_rs`, `reek_rs`, `rubycritic-rs`) are taken on
  crates.io or rubygems.org (checked 2026-12-06).
- All three engines pin `ruby-prism = "=2.1.0"`, and `rubycritic-core`
  pins the same, so the published crates resolve to one Prism.
- The engine gemspecs list a `LICENSE` file that does not exist. Each
  engine is a port of an MIT gem (Flog and Flay by Ryan Davis, Reek by
  Kevin Rutherford and contributors), and `rubycritic-lsp` contains Reek
  6.5.0's smell docs, so their copyright notices have to be kept.
- `rubycritic-rs.gemspec` still names Guilherme Simoes as author and
  `github.com/whitesmith/rubycritic` as homepage.
- The Neovim side is one file, `~/.config/nvim/lsp/rubycritic.lua`, plus
  `vim.lsp.enable("rubycritic")` in
  `~/.config/nvim/lua/plugins/lsp/init.lua`. The same code is copied into
  `rubycritic-rs/docs/neovim.md`. Neovim 0.11+ reads `lsp/<name>.lua` from
  every directory on `runtimepath`, so a plugin that ships
  `lsp/rubycritic.lua` works with `vim.lsp.enable("rubycritic")` and no
  `setup()` call.
- `PORTING.md`, `NEOVIM_LSP.md`, `IGNORING_SMELLS.md` and this file sit at
  the workspace root, outside every repository.

## Decisions

- Repository names: `flog-rs`, `flay-rs`, `reek-rs`, `rubycritic-rs`
  (Rust's `-rs` convention; the gems keep the names `flog_rs`, `flay_rs`,
  `reek_rs`), and `rubycritic.nvim` (the `<name>.nvim` convention; Lua
  module `rubycritic`, LSP config name `rubycritic` so existing
  `vim.lsp.enable("rubycritic")` calls keep working).
- `rubycritic-core` depends on the engines by crates.io version. Local
  development keeps using the sibling checkouts through a `[patch.crates-io]`
  in `rubycritic-rs/.cargo/config.toml`, which git ignores.
- Publish order: `flog-core`, `flay-core`, `reek-core`, then
  `rubycritic-core`, then `rubycritic-cli` and `rubycritic-lsp` (so
  `cargo install rubycritic-lsp` works for plugin users who don't use the
  gem).
- `rubycritic-rs` keeps its upstream history (it is a fork). The remote
  `origin` is renamed to `upstream`.
- Every crate except the `ext/*` ones is published, including `flog-cli`,
  `flay-cli` and `reek-cli`. Claude prepares them; the owner publishes,
  following `PUBLISHING.md` (section 4).
- The `rubycritic-rs` gem gets the engine crates from crates.io at
  install, pinned by `Cargo.lock`.
- GitHub owner `gloom-fm` (`https://github.com/gloom-fm/<repo>`); homepage
  `https://gloom.fm`. Set in the three engines' manifests and gemspecs.
- The plan documents move to `rubycritic-rs/docs/plans/`.

## 1. Engines (`flog-rs`, `flay-rs`, `reek-rs`)

For each:

- [x] `git init`, check `.gitignore` covers `target/`, `tmp/`, `vendor/`,
  `parity/vendor/`, built `.so`/`.bundle` (it does today) before the first
  commit
- [x] Add `LICENSE` (MIT, ours) and `THIRD_PARTY_NOTICES.md` (the
  upstream gem and every other project the crates port, with their
  notices); both symlinked into each crate so `cargo package` includes them
- [x] Workspace `[workspace.package]`: add `authors = ["Eric Burns"]`
- [x] `*-core/Cargo.toml`: add `description`, `keywords`, `categories`,
  `readme`; check `cargo package --list` holds only `src/`, `Cargo.toml`,
  `README.md`, `LICENSE`
- [x] `*-cli/Cargo.toml`: same metadata as `*-core`; its
  `flog-core = { version = "0.1.0", path = "../flog-core" }` already
  publishes as a version dependency
- [x] `README.md`: install (gem and crate), use, link to `DIVERGENCES.md`
  and the upstream gem
- [x] Gemspec: replace `"flog_rs contributors"` with real authors, add
  `metadata["rubygems_mfa_required"]`
- [ ] Check `parity/fixtures` for files copied from other projects and
  their licenses
- [x] `cargo package --workspace --exclude <engine>_rs` (packages and
  builds `-core` and `-cli` together, `-cli` against the packaged
  `-core`), `cargo clippy -D warnings` and `gem build` succeed
- [x] CI workflow (`.github/workflows/ci.yml`): `cargo clippy -D
  warnings`, `cargo test`, `rake test` under Ruby 3.2, 3.3, 3.4 and 4.0.
  Not run yet; the parity harness is not in it

## 2. `rubycritic-rs`

- [x] Commit the uncommitted Rust work locally. It is based on v5.0.0
  (`0bd2f52`), which the parity oracle ports, so the fork's `main` starts
  there; the 9 later upstream commits (`upstream/main`, among them #574 and
  #577, which change `lib` and `.rubycritic.yml`) are not merged
- [x] `git remote rename origin upstream`; `origin` is
  `git@github.com:gloom-fm/rubycritic-rs.git`
- [x] Drop Ruby 3.2, as the engines did. flog-core dropped `ruby_qsort`,
  which `rubycritic-core` still uses, so it moved to
  `rubycritic-core/src/ruby_sort.rs`
- [x] `Cargo.toml`: changed from the plan. Each engine is
  `{ version = "0.1.0", git = "https://github.com/gloom-fm/<repo>" }`, so a
  clone, CI and the gem build before the engines are on crates.io;
  `cargo publish` uses the version. `exclude = ["vendor"]` dropped
- [x] `.cargo/config.toml` patch: opt-in, documented in `CONTRIBUTING.md`
  rather than kept in the checkout, because with it `Cargo.lock` names the
  checkouts and `--locked` builds without it fail
- [x] Remove `vendor/engines/` and the loop that packs it in
  `rubycritic-rs.gemspec`. `extconf.rb` fetches the engines at gem install,
  pinned by `Cargo.lock`
- [x] Crate metadata as in section 1 for `rubycritic-core`,
  `rubycritic-cli`, `rubycritic-lsp`. `rubycritic-core/assets` links to
  `lib/rubycritic/generators/html/assets` so `cargo package` includes the
  HTML report's assets; `tests/` is excluded from the packages
- [x] Gemspec: Eric Burns as author, homepage `https://gloom.fm`,
  `source_code_uri` and `bug_tracker_uri` on gloom-fm
- [x] `LICENSE` (renamed from `LICENSE.txt`, as the engines name it): ours
  and RubyCritic's notice. `THIRD_PARTY_NOTICES.md`: RubyCritic, Reek's
  smell docs, the other ported projects and the HTML report's assets.
  Highcharts 4.0.1, under Highsoft's license, was later replaced by SVG charts
  in `javascripts/application.js`
- [x] `.github/workflows/ci.yml` replaces upstream's: clippy, `cargo test`
  (including `rubycritic-lsp/tests/parity.rs`), `rake test` under Ruby
  3.3, 3.4 and 4.0. RuboCop is not run: newer cops flag upstream v5.0.0
  code that #579 fixes
- [x] `README.md`: warning and credit as in the engines' READMEs,
  `gem install rubycritic-rs`, links to the engines and `rubycritic.nvim`
- [x] `docs/neovim.md`: point to `rubycritic.nvim`; keep the minimal
  `lsp/rubycritic.lua` for people who don't want the plugin; drop the
  copied rating code
- [x] Move `PORTING.md`, `NEOVIM_LSP.md`, `IGNORING_SMELLS.md` and this
  file into `rubycritic-rs/docs/plans/`

### Dropping the Ruby implementation

- [x] Keep only what is used: the crates, `ext/rubycritic/extconf.rb`,
  `bin/`, `lib/rubycritic.rb` and `lib/rubycritic/{version,binary,rake_task}.rb`,
  the parity harness, the docs and images the README links to, and the
  `test/samples` and `.reek.yml` the Rust tests read. Upstream's Ruby
  implementation, its tests and cucumber features, `CHANGELOG.md`,
  `ROADMAP.md`, the Appraisals and the RuboCop, mdl, Solargraph, YARD and
  JRuby configuration are deleted
- [x] The HTML report's assets move to `crates/rubycritic-core/assets`
- [x] `parity/` compares the binary with RubyCritic 5.0.0 from rubygems
  (`parity/Gemfile`, with Flay 2.14.5, Flog 4.10.0 and Reek 6.5.0), as the
  engines' parity harnesses use the original gems. All 74 cases match
- [x] The `RUBYCRITIC_{FLAY,FLOG,REEK}_ENGINE` and `{flay,flog,reek}_engine`
  handling in `rubycritic-core` is deleted: it mirrored the old `lib/`, and
  RubyCritic 5.0.0 has none
- [x] CI: clippy and `cargo test`, then build and install the gem under
  Ruby 3.3, 3.4 and 4.0
- [x] New history: the repository starts again without upstream's commits
- [x] `README.md` follows the engines' READMEs (warning, credit, layout,
  installing, building, CLI, parity harness, license) instead of RubyCritic's.
  Its "Turning Smells Off" section moves to `docs/turning-smells-off.md`;
  RubyCritic's `docs/core-metrics.md`, `docs/building-own-code-climate.md`
  and `images/` are deleted. The Rust minimum is 1.88, reek-core's

## 3. `rubycritic.nvim`

```
rubycritic.nvim/
├── lsp/rubycritic.lua          -- returns the config table: cmd,
│                                  filetypes, root_markers, on_init,
│                                  on_attach, handlers
├── lua/rubycritic/rating.lua   -- highlight groups, codeLens request,
│                                  extmark drawing, topfill autocmds
├── doc/rubycritic.txt          -- :help rubycritic, from docs/neovim.md
├── README.md                   -- requirements (Neovim 0.12,
│                                  rubycritic-lsp on PATH), install with
│                                  vim.pack / lazy.nvim, config, colors
└── LICENSE
```

- [x] Create `rubycritic.nvim/` next to the other repositories, `git init`
- [x] Split `~/.config/nvim/lsp/rubycritic.lua`: the autocmds and
  highlight definitions move to `lua/rubycritic/rating.lua` behind one
  function that runs once, so loading the config table twice does not
  register the autocmds twice
- [x] Generate `doc/tags` check: `:helptags doc` succeeds
- [x] Remove `~/.config/nvim/lsp/rubycritic.lua`; load the plugin from the
  local checkout (`vim.opt.runtimepath:prepend(...)`) until it is pushed,
  then through `vim.pack.add`
- [x] Check in Neovim: diagnostics, colored rating line, rating stays
  after a colorscheme change (headless, with the full config)

## 4. `PUBLISHING.md` (handoff)

Written last, in `rubycritic-rs/docs/plans/PUBLISHING.md`, for the owner
to follow:

- [ ] Before: fill in `repository` / `homepage` once there is a GitHub
  owner (every file to touch listed), create the five GitHub repositories,
  push
- [ ] crates.io, in dependency order, with the command for each:
  `flog-core`, `flay-core`, `reek-core`, `flog-cli`, `flay-cli`,
  `reek-cli`, `rubycritic-core`, `rubycritic-cli`, `rubycritic-lsp`
- [ ] After the engines are up: remove
  `rubycritic-rs/.cargo/config.toml`'s patch, `cargo update -p` the
  engines, check `rubycritic-rs` builds from crates.io alone
- [ ] rubygems.org: `flog_rs`, `flay_rs`, `reek_rs`, then
  `rubycritic-rs` (`gem build`, `gem push`)
- [ ] `rubycritic.nvim`: tag `v0.1.0`; switch
  `~/.config/nvim` from the local `runtimepath` to `vim.pack.add`
- [ ] Each step's check (`cargo install rubycritic-lsp` in a clean
  `CARGO_HOME`, `gem install rubycritic-rs` in a clean `GEM_HOME`)

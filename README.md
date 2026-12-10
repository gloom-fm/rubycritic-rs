# rubycritic-rs

> [!WARNING]
> This is a vibe coded, pseudo port of the [RubyCritic](https://github.com/whitesmith/rubycritic) Ruby gem. Use at your own risk. When things go right, credit goes to the authors this code is based on. When things go wrong, blame goes to you for installing it.

## Credit

The code in `rubycritic-rs` was generated from the work of Guilherme Simões, Nuno Silva, Lucas Mazza, Timo Rößner and the other contributors to [RubyCritic](https://github.com/whitesmith/rubycritic). All credit for the design of the reports and ratings this is based on goes to them.

See `THIRD_PARTY_NOTICES.md`, for all notices.

## Layout

```
crates/rubycritic-core/   analysis, ratings and reports, on flay-core, flog-core and reek-core
crates/rubycritic-cli/    rubycritic binary: RubyCritic 5.0.0's command line
crates/rubycritic-lsp/    rubycritic-lsp binary: smells and ratings in an editor
ext/rubycritic/           gem install builds both binaries with Cargo
lib/rubycritic/           Binary (finds the binaries) and RakeTask
bin/                      rubycritic and rubycritic-lsp, which run the binaries
parity/                   fixtures, and a runner that compares the binary with RubyCritic 5.0.0
```

The engines are [flay-rs](https://github.com/gloom-fm/flay-rs), [flog-rs](https://github.com/gloom-fm/flog-rs) and [reek-rs](https://github.com/gloom-fm/reek-rs).

## Installing

The Ruby gem builds the binaries with Cargo, so you will need Rust 1.88 or later.

As a Ruby gem:

```sh
gem install rubycritic-rs
```

As Rust binaries:

```sh
cargo install rubycritic-cli rubycritic-lsp
```

Set `RUBYCRITIC_BINARY` or `RUBYCRITIC_LSP_BINARY` to run a binary other than the one the gem built.

## Building

Rust 1.88 or later (reek-core requires it), and Ruby 3.3 or later for the parity harness.

```sh
cargo build --release          # target/release/rubycritic and rubycritic-lsp
cargo test --workspace && cargo clippy --all-targets --workspace
```

`CONTRIBUTING.md` covers building against local checkouts of the engines.

## CLI

The options and `.rubycritic.yml` settings of RubyCritic 5.0.0 (see [its README](https://github.com/whitesmith/rubycritic/blob/v5.0.0/README.md)), except custom formatters (`docs/formatters.md`):

```sh
rubycritic [options] [PATHS...]
rubycritic --help
```

Smells can also be turned off by name in `.rubycritic.yml` and with `# rubycritic:disable` comments (`docs/turning-smells-off.md`), and the engines tuned — `Flay: Mass`, `Flog: Score`, `Reek/TooManyStatements: MaxStatements` (`docs/engine-settings.md`).

## Rake task

```ruby
require "rubycritic/rake_task"

RubyCritic::RakeTask.new do |task|
  task.paths = FileList["lib/**/*.rb"]
  task.options = "--mode-ci --format json"   # any rubycritic option except -p / --path
end
```

`RakeTask` takes the same settings as RubyCritic's (`name`, `paths`, `options`, `verbose`, `fail_on_error`) and runs the `rubycritic` binary.

## Editor

`rubycritic-lsp` is a language server that shows each smell as a diagnostic and the module's rating as a code lens. For Neovim, use [rubycritic.nvim](https://github.com/gloom-fm/rubycritic.nvim). `docs/neovim.md` describes the server and configures Neovim without the plugin.

## Parity harness

```sh
(cd parity && BUNDLE_PATH=vendor/bundle bundle install)
cargo build --release
parity/check.sh                # every case
parity/check.sh coverage       # only the cases whose line contains "coverage"
```

`check.sh` builds the fixtures (`parity/fixtures/build.sh`) and runs each case with both RubyCritic 5.0.0 (the gem, with Flay, Flog and Reek) and the `rubycritic` binary, then compares the exit status, stdout, `git status` and every file of the report. `crates/rubycritic-lsp/tests/parity.rs` checks that the server's diagnostics and ratings match the binary's reports.

On parity:
- `parity/README.md` describes the harness
- `DIVERGENCES.md` lists known differences

## License

MIT (see `LICENSE`). `rubycritic-rs` ports code from RubyCritic and other projects. Their notices are in `THIRD_PARTY_NOTICES.md`.

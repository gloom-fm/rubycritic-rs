# Contributing

Issues and pull requests go to
[gloom-fm/rubycritic-rs](https://github.com/gloom-fm/rubycritic-rs). Changes
to how RubyCritic itself should behave belong in
[RubyCritic](https://github.com/whitesmith/rubycritic).

## Building and testing

You need Rust 1.88 or later, and Ruby 3.3 or later for the parity checks
and the gem.

```sh
cargo build --release           # target/release/rubycritic and rubycritic-lsp
cargo clippy --all-targets --workspace -- -D warnings
cargo test --workspace          # the crates, including rubycritic-lsp's parity tests
parity/check.sh                 # the binary against RubyCritic 5.0.0, see parity/README.md
```

A change in what `rubycritic` prints or writes should either keep
`parity/check.sh` passing or add a row to `DIVERGENCES.md`.

## Building against engine checkouts

`cargo` gets the engine crates (flay-core, flog-core, reek-core) from
crates.io. To build against changes in checkouts next to this one, create
`.cargo/config.toml` (ignored by git):

```toml
[patch.crates-io]
flay-core = { path = "../flay-rs/crates/flay-core" }
flog-core = { path = "../flog-rs/crates/flog-core" }
reek-core = { path = "../reek-rs/crates/reek-core" }
```

`Cargo.lock` then names the checkouts instead of crates.io. Don't commit it
that way: CI and the gem build with `--locked` and no patch. Once the engine
changes are published to crates.io, raise the versions in `Cargo.toml`'s
`[workspace.dependencies]` if needed, remove the file and run
`cargo update -p flay-core -p flog-core -p reek-core`.

## Releasing

Cutting and publishing a release — the version sites, the crates.io and
RubyGems ordering, the `rubycritic.nvim` tag, and what to do when a
release goes wrong — is documented in [`docs/releasing.md`](docs/releasing.md).
The project's version and the plugin's release tag move together.

## Reporting a bug

Search the [issues](https://github.com/gloom-fm/rubycritic-rs/issues)
first. Include the Ruby and rubycritic-rs versions, the command you ran,
and what RubyCritic 5.0.0 does differently, if you know.

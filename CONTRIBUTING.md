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

`cargo` gets the engine crates (flay-core, flog-core, reek-core) from their
GitHub repositories. To build against changes in checkouts next to this one,
create `.cargo/config.toml` (ignored by git):

```toml
[patch."https://github.com/gloom-fm/flay-rs"]
flay-core = { path = "../flay-rs/crates/flay-core" }

[patch."https://github.com/gloom-fm/flog-rs"]
flog-core = { path = "../flog-rs/crates/flog-core" }

[patch."https://github.com/gloom-fm/reek-rs"]
reek-core = { path = "../reek-rs/crates/reek-core" }
```

`Cargo.lock` then names the checkouts instead of the repositories. Don't
commit it that way: CI and the gem build with `--locked` and no patch. Once
the engine changes are pushed, remove the file and run
`cargo update -p flay-core -p flog-core -p reek-core`.

## Reporting a bug

Search the [issues](https://github.com/gloom-fm/rubycritic-rs/issues)
first. Include the Ruby and rubycritic-rs versions, the command you ran,
and what RubyCritic 5.0.0 does differently, if you know.

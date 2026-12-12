# Releasing

Maintainer runbook for cutting and publishing a release of `rubycritic-rs`.
This page is not shipped: the gem packages only `README.md`,
`DIVERGENCES.md`, `LICENSE` and `THIRD_PARTY_NOTICES.md`, so it is invisible
to consumers by design. Keep it in the same commit as any change that alters
the publishing mechanism.

## Picking the number

Before 1.0, a compatible bug fix releases as `X.Y.(Z+1)`; anything that
adds surface — a new CLI option, a new LSP capability or client command, a
new analysis output — or breaks behavior releases as `X.(Y+1).0`. The size
of the change does not decide this; its kind does.

The number is shared with [rubycritic.nvim](https://github.com/gloom-fm/rubycritic.nvim):
its git tags track `rubycritic-lsp`'s version, so cut both together.

## The version lives in five places

Change them all in one commit, or the build breaks (cargo refuses a path
dependency whose version requirement its package no longer satisfies, and
`cargo publish` would name a `rubycritic-core` version that does not
exist):

| File | What to change |
| --- | --- |
| `Cargo.toml` (`[workspace.package]`) | `version = "X.Y.Z"` |
| `crates/rubycritic-cli/Cargo.toml` | `rubycritic-core = { version = "X.Y.Z", path = "../rubycritic-core" }` |
| `crates/rubycritic-lsp/Cargo.toml` | `rubycritic-core = { version = "X.Y.Z", path = "../rubycritic-core" }` |
| `lib/rubycritic/version.rb` | `VERSION = 'X.Y.Z'` (the gemspec derives `spec.version` from it) |
| `Cargo.lock` | regenerate (below) and commit in the same commit |

`[workspace.dependencies]`'s `flay-core`, `flog-core` and `reek-core` are
published engine crates and do not move with this project's releases; bump
them only when adopting a new engine release, and leave their `0.1.0` rows
in `Cargo.lock` alone.

```sh
cargo update -p rubycritic-core -p rubycritic-cli -p rubycritic-lsp
```

## Preflight

CI and the gem's install-time build both use `--locked`
(`ext/rubycritic/extconf.rb` emits
`cargo build --release --locked`), so verify with the same flag — a stale
lock fails here rather than at install time on a user's machine:

```sh
test ! -f .cargo/config.toml          # no local engine checkouts patched in
! grep -q 'path = "\.\./' Cargo.lock  # and none leaked into the lock
cargo fmt --all -- --check
cargo clippy --all-targets --workspace --locked -- -D warnings
cargo test --workspace --locked
parity/check.sh                       # a release never changes this output
cargo package --list -p rubycritic-core -p rubycritic-cli -p rubycritic-lsp
```

Then build and version-check the gem, and make sure the tree is clean —
`cargo publish` refuses a dirty working directory:

```sh
gem build rubycritic-rs.gemspec
gem spec rubycritic-rs-X.Y.Z.gem version
git status --porcelain
```

Commit before publishing.

## crates.io

`rubycritic-cli` and `rubycritic-lsp` both carry
`rubycritic-core = { version = "X.Y.Z" }`, so they cannot be published
until `rubycritic-core` X.Y.Z is on the registry. Their publish commands
fail with "no matching package named `rubycritic-core` found" — this looks
like an auth or network error, but it is an ordering problem. Publish core
first and give the index a beat before retrying a failure:

```sh
cargo login                             # or export CARGO_REGISTRY_TOKEN
cargo publish --dry-run -p rubycritic-core
cargo publish -p rubycritic-core
cargo publish -p rubycritic-cli
cargo publish -p rubycritic-lsp
```

`rubycritic-cli` and `rubycritic-lsp` do not depend on each other, so
their order between themselves is free.

## RubyGems

The gem is after the crates, because installing the gem builds both
binaries from source, resolving `rubycritic-core` from crates.io. Publish
a gem whose dependency is not yet published and every user's install
fails:

```sh
gem signin                              # skip if ~/.gem/credentials is current
gem push rubycritic-rs-X.Y.Z.gem        # prompts for OTP: the gemspec sets rubygems_mfa_required
gem list -r rubycritic-rs
```

## Companion plugin tag

Cut the tag in `rubycritic.nvim` for the commit whose plugin-side changes
match this release:

```sh
git -C ../rubycritic.nvim tag -a "vX.Y.Z" -m "vX.Y.Z"
git -C ../rubycritic.nvim push origin "vX.Y.Z"
```

Optionally tag this repo too: it carries no tags, so a `vX.Y.Z` annotated
tag on main records the release without changing the process.

## Verify the published artifacts

```sh
gem install rubycritic-rs -v X.Y.Z --no-document && rubycritic --help
cargo install rubycritic-lsp --version X.Y.Z --locked
```

Neither install path runs the test suite, so smoke-test the release's
headline feature by hand.

## If it goes wrong

Nothing here un-publishes: crates.io and RubyGems only hide a broken
version, and existing `Cargo.lock`s and `Gemfile.lock`s keep resolving it.
The policy is a patch release, not a yank, whenever the damage is
functional rather than unsafe. Yank when needed (it acts on the crate in
the working directory, and takes no `-p`):

```sh
(cd crates/rubycritic-core && cargo yank --version X.Y.Z)
(cd crates/rubycritic-cli  && cargo yank --version X.Y.Z)
(cd crates/rubycritic-lsp  && cargo yank --version X.Y.Z)
gem yank rubycritic-rs -v X.Y.Z
```

## What never changes

`rubycritic_core::VERSION` and `lib/rubycritic/version.rb`'s
`RUBYCRITIC_COMPAT` stay `5.0.0` — that is the RubyCritic version the port
reproduces, what `rubycritic --version` prints, and the LSP's
`serverInfo.version`. Releasing
therefore changes nothing `parity/check.sh` compares, needs no
`DIVERGENCES.md` row, and is invisible in output. LSP clients
feature-detect capabilities like `codeActionProvider`; they never gate on
`serverInfo.version`.

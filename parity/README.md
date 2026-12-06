# Parity checks

`parity/check.sh` builds the fixtures (`fixtures/build.sh`) and runs
`run.sh` on each case listed in it. `run.sh` runs RubyCritic 5.0.0 (the
gem, with Flay, Flog and Reek, from `parity/Gemfile`) and the `rubycritic`
binary on a copy of a fixture at the same path, and compares the exit
status, stdout, `git status` and every file of the report. stderr is
compared but only reported (see `../DIVERGENCES.md`).

```sh
(cd parity && BUNDLE_PATH=vendor/bundle bundle install)
cargo build --release
parity/check.sh                # every case, under rbenv's Ruby for this checkout
parity/check.sh coverage       # only the cases whose line contains "coverage"
```

A fixture's `.ruby-version` is rewritten to name the oracle's Ruby, since
the binary parses with the syntax of the version it names.

`RBENV_VERSION` picks the oracle's Ruby; run the `bundle install` above
under each Ruby first.

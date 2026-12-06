# Porting RubyCritic to Rust

Progress tracker for this workspace. File paths are relative to the directory
holding the `rubycritic-rs`, `flay-rs`, `flog-rs` and `reek-rs` checkouts
(written before this file moved into `rubycritic-rs/docs/plans/`). Under `rubycritic-rs/`, class and module names are in the
`RubyCritic` namespace unless stated otherwise.

## 1. Analyser engines

- [x] Flog 4.10.0 → `flog-rs`
  - [x] Port the Ruby left in `flog-rs/lib/flog_rs.rb` (merges per-file additions and computes totals with Flog's own code)
  - [x] Get sign-off on each row of `flog-rs/DIVERGENCES.md`
- [x] Flay 2.14.5 → `flay-rs`
  - [x] Port the Ruby left in `flay-rs/lib/flay_rs.rb` (sorts report items, prints the summary and report with Flay's own code)
  - [x] `fuzzy`, `liberal`, `diff` and `filters` options (RubyCritic uses none of them)
  - [x] ERB files (the `flay_erb` plugin; `FlayRs::Flay.load_plugins` turns it on, as `Flay.load_plugins` does; `Flay.new`, as RubyCritic calls it, loads no plugins)
  - [x] Check parity under Ruby versions other than 3.3 (3.2, 3.4 and 4.0)
  - [x] Get sign-off on each row of `flay-rs/DIVERGENCES.md`
- [x] Reek 6.5.0 → `reek-rs`
  - [x] Check parity under Ruby versions other than 3.3 (3.2, 3.4 and 4.0)
  - [x] Get sign-off on each row of `reek-rs/DIVERGENCES.md`

`rubycritic-rs` uses the Rust engines by default. `RUBYCRITIC_FLAY_ENGINE`,
`RUBYCRITIC_FLOG_ENGINE` and `RUBYCRITIC_REEK_ENGINE` (or `flay_engine`,
`flog_engine` and `reek_engine` in `.rubycritic.yml`) select `rust`, `ruby`
or `compare`.

Note: `rubycritic-rs.gemspec` requires Ruby `>= 3.2.0`, and the latest
commit adds Ruby 4.0 support. Flay's and Reek's parity has been checked
under Ruby 3.2, 3.3, 3.4 and 4.0.

## 2. `rubycritic-rs/lib`: still Ruby (about 4,000 lines)

The target is a standalone `rubycritic` binary. It calls `flog-core`,
`flay-core` and `reek-core` directly, and writes the same files under
`tmp/rubycritic`, prints the same stdout and returns the same exit status as
the Ruby `rubycritic-rs` with the `rust` engines. The Ruby code stays
unchanged as the parity oracle (`parity/oracle.rb`).

### Decisions

- Ships as a standalone native binary, not a native extension in the gem.
- Prism's syntax version comes from `.ruby-version` (searched from the
  current directory upward, a leading `ruby-` removed). With no
  `.ruby-version`, the binary uses `latest`.
- `Analyser::Coverage` still reads `.resultset.json`, but `.simplecov` and
  `~/.simplecov` are not loaded. Only SimpleCov's default profiles
  (`bundler_filter`, `hidden_filter`, `root_filter`, `test_frameworks`) apply.
  List this in `rubycritic-rs/DIVERGENCES.md`.
- Snapshots for `RevisionComparator` use a new file format instead of
  Marshal. The binary must never read a snapshot the Ruby version wrote.
- The binary has no `ruby` or `compare` engines. It exits with an error when
  `RUBYCRITIC_{FLAY,FLOG,REEK}_ENGINE` or `{flay,flog,reek}_engine` in
  `.rubycritic.yml` names one of them.

### Engine prerequisites

- [x] Cargo workspace under `rubycritic-rs/` with path dependencies on the three core crates (all pin `ruby-prism = "=2.1.0"`)
- [x] Move `each_by_score` and the syntax-error handling for `continue: true` (`handle_syntax_error`) from `flog-rs/ext/flog_rs/src/flog.rs` into `flog-core`
- [x] Move `process` (parallel parsing, skip messages, `DEFAULT_IGNORE`) from `flay-rs/ext/flay_rs/src/lib.rs` into `flay-core`
- [x] Port `PathExpander#filter_files` with `.flayignore`, as `RubyCritic::Flay.new` calls it
- [x] Move reading and examining a file (`Examiner.new(Pathname(path)).smells`, with an unreadable file reported as `IncomprehensibleSourceError`) from `reek-rs/ext/reek_rs/src/lib.rs` into `reek-core` (`examine_file`). `reek-core` already gave each error's class and message and each `SmellWarning`'s fields; `path_excluded?` is ported with `Analyser::ReekSmells`
- [x] Read `.ruby-version` and pass it as `ruby_version` to the three engines. Flog, Flay and `MethodsCounter` take it; `reek-core` parses with Ruby 3.3's syntax, as ReekRs (the oracle's Reek) does

### Ruby parsing for method counts and module names

These files parse with the `parser` gem on Ruby 3.3 and earlier, and with
`Prism::Translation::ParserCurrent` on later versions. The port uses
`reek-core`'s `translate` (a port of `Prism::Translation::Parser`).

- [x] `Parser` (`analysers/helpers/parser.rb`)
- [x] `Parser::AST::Node` extensions and `AST::EmptyNode` (`analysers/helpers/ast_node.rb`)
- [x] `MethodsCounter` (`analysers/helpers/methods_counter.rb`)
- [x] `ModulesLocator` (`analysers/helpers/modules_locator.rb`)

### Analysers

- [x] `AnalysersRunner` (`analysers_runner.rb`)
- [x] `Analyser::Attributes` (`analysers/attributes.rb`)
- [x] `Analyser::FlaySmells` (`analysers/smells/flay.rb`)
- [x] `Analyser::FlogSmells` (`analysers/smells/flog.rb`)
- [x] `Analyser::ReekSmells` (`analysers/smells/reek.rb`)
- [x] `Analyser::Complexity` (`analysers/complexity.rb`)
- [x] `Analyser::Churn` (`analysers/churn.rb`)
- [x] `Analyser::Coverage` (`analysers/coverage.rb`): reads SimpleCov's `.resultset.json` through `SimpleCov::Result`
- [x] Engine selection: `Flay`/`CompareFlay`, `Flog`/`RustFlog`/`CompareFlog`, `Reek`/`CompareReek`/`CompareConfiguration` (`analysers/helpers/{flay,flog,reek}.rb`)

### Version control

- [x] `SourceControlSystem::Base` (`source_control_systems/base.rb`)
- [x] `SourceControlSystem::Git` (`source_control_systems/git.rb`)
- [x] `SourceControlSystem::Git::Churn` and `Git::Renames`, which parse `git log` output (`source_control_systems/git/churn.rb`)
- [x] `SourceControlSystem::Mercurial` (`source_control_systems/mercurial.rb`)
- [x] `SourceControlSystem::Perforce` (`source_control_systems/perforce.rb`)
- [x] `SourceControlSystem::Double` (`source_control_systems/double.rb`)

### Core model

- [x] `AnalysedModule` (Virtus model) (`core/analysed_module.rb`)
- [x] `Smell` (Virtus model) (`core/smell.rb`)
- [x] `Location` (`core/location.rb`)
- [x] `Rating` (`core/rating.rb`)
- [x] `AnalysedModulesCollection` (`core/analysed_modules_collection.rb`)
- [x] `SmellsStatusSetter` (`smells_status_setter.rb`)
- [x] `Serializer`, which writes Marshal files for compare mode (`serializer.rb`)
- [x] `RevisionComparator` (`revision_comparator.rb`)
- [x] `SourceLocator` (`source_locator.rb`)
- [x] `AnalysisSummary` (`analysis_summary.rb`)

### CLI and configuration

- [x] `Cli::Application` (`cli/application.rb`)
- [x] `Cli::Options` (`cli/options.rb`)
- [x] `Cli::Options::Argv`, built on OptionParser (`cli/options/argv.rb`)
- [x] `Cli::Options::File`, which reads `.rubycritic.yml` (`cli/options/file.rb`)
- [x] `Configuration` and `Config` (`configuration.rb`)
- [x] `CommandFactory` (`command_factory.rb`)
- [x] `Command::Base`, `Default`, `Compare`, `Ci`, `Help`, `Version` (`commands/`)
- [x] `Command::StatusReporter` (`commands/status_reporter.rb`)
- [x] `Command::Utils::BuildNumberFile` (`commands/utils/build_number_file.rb`)
- [x] `Colorize` (`colorize.rb`)

### Reports

- [x] `Reporter`, including custom formatter loading (`reporter.rb`)
- [x] `Generator::HtmlReport` (`generators/html_report.rb`), with asset copying
- [x] `Generator::Html::Base`, `Overview`, `CodeIndex`, `SmellsIndex`, `SimpleCovIndex`, `CodeFile`, `Line` (`generators/html/`)
- [x] `ViewHelpers` and `Turbulence` (`generators/html/`)
- [x] ERB templates (`generators/html/templates/`, `generators/text/templates/`)
- [x] `Generator::JsonReport` and `Generator::Json::Simple` (`generators/json_report.rb`, `generators/json/simple.rb`)
- [x] `Generator::ConsoleReport` and `Generator::Text::List` (`generators/console_report.rb`, `generators/text/list.rb`)
- [x] `Generator::LintReport` and `Generator::Text::Lint` (`generators/lint_report.rb`, `generators/text/lint.rb`)
- [x] `Browser`, built on Launchy (`browser.rb`)

### Parity and cutover

- [x] `rubycritic-rs/parity/` (`oracle.rb`, `run.sh`, `check.sh`, `fixtures/`, `README.md`), comparing every file under the report directory, stdout, `git status` and the exit status
- [x] Fixture git repositories built by a script with fixed `GIT_AUTHOR_DATE` and `GIT_COMMITTER_DATE`, some with `.resultset.json`, `.reek.yml` and syntax errors
- [x] Port `test/lib/rubycritic/**` to Rust tests
- [x] Run the Cucumber features against the binary (`features/command_line_interface`, and `rake_task.feature` through `RakeTask`)
- [x] Check parity under Ruby 3.2, 3.3, 3.4 and 4.0 (3.2 needs a bundle resolved apart from `Gemfile.lock`, with SimpleCov 1.2.0: see `parity/README.md`)
- [x] Get sign-off on each row of `rubycritic-rs/DIVERGENCES.md`
- [x] Switch `bin/rubycritic` to the binary (`RUBYCRITIC_BINARY`, or `target/release/rubycritic`); the Ruby version runs as `parity/oracle.rb`
- [x] Package the binary into the gem. The gem holds the Rust sources (`Cargo.toml`, `Cargo.lock`, `crates/`, and copies of `flay-core`, `flog-core` and `reek-core` with their workspaces' manifests, taken through the links in `vendor/engines/`). `ext/rubycritic/extconf.rb` builds the binary with Cargo at install time and installs it to `bin/` under the gem's extension directory, where `RubyCritic::Binary.path` looks after `RUBYCRITIC_BINARY` and before this checkout's `target/release/rubycritic`. Installing needs Rust 1.85 or later (`README.md`)

## 3. Ruby gem dependencies in `rubycritic-rs.gemspec`

Remove each one when nothing needs it any more.

`bin/rubycritic` and `RakeTask` run the binary (`RubyCritic::Binary.path`),
and `require 'rubycritic'` loads only `rubycritic/version`. The gems the
Ruby implementation needs (`parity/oracle.rb`, `test/`, `features/`) are
development dependencies.

- [x] `parser`: development dependency
- [x] `prism`: development dependency
- [x] `simplecov`: development dependency
- [x] `virtus`: development dependency
- [x] `rainbow`: development dependency
- [x] `launchy`: development dependency
- [x] `tty-which`: development dependency
- [x] `path_expander`: development dependency
- [x] `ostruct`: development dependency (only `test/` uses it)
- [x] `rexml`: removed (nothing requires it; it was already a development dependency too)
- [x] `flay_rs`, `flog_rs`, `reek_rs`: development dependencies (the gem holds the engine crates the binary is built from)
- [x] `ruby_parser`: removed (nothing requires it; `flay` 2.14.5 and `flog` 4.10.0 depend on `prism`)

## 4. Decisions needed: parts that depend on Ruby by design

- [x] `RakeTask` (`rake_task.rb`): only works inside Rake. Decision: keep it as a Ruby wrapper around the native binary. `run_task` runs `RubyCritic::Binary.path` with `options` and `paths`, and aborts when it exits non-zero and `fail_on_error` is set. See the `RakeTask` row in `rubycritic-rs/DIVERGENCES.md`
- [x] Custom formatters: `Reporter` loads them with `require` and `Object.const_get`. Decision: drop them. The binary writes the built-in reports, then exits 1 with `NotImplementedError`. `docs/formatters.md` and `README.md` say so

#!/usr/bin/env bash
# Builds the fixtures and runs parity/run.sh on each case below. Prints
# the cases whose outputs differ and exits 1 when any does.
#
#   parity/check.sh [PATTERN]
#
# PATTERN, when given, keeps only the cases whose line contains it.
# Each case is `FIXTURE|REPORT_DIR|ARGS`; an empty REPORT_DIR means
# tmp/rubycritic. ARGS are split on spaces. The smell_settings fixture is
# not listed: RubyCritic ignores `.rubycritic.yml`'s smell
# keys and `# rubycritic:disable` comments, so its outputs differ on purpose.
# The engine_settings fixture's `.rubycritic.yml` also holds keys RubyCritic
# ignores (`Flay: Mass`, `Flog: Score`), mirrored by the `.reek.yml` it does
# read, so its outputs must match.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
pattern="${1:-}"
fixtures="${PARITY_FIXTURES:-$(mktemp -d "${TMPDIR:-/tmp}/rubycritic-fixtures.XXXXXX")}"
"$here/fixtures/build.sh" "$fixtures"

cases='
history||--no-browser
history||-f console -f json -f lint --no-browser
history||-f console --suppress-ratings
history||-f html -f json --suppress-ratings --no-browser
history||--deduplicate-symlinks -f json
history||-s 99 -f console
history||-s 10 -f lint
history||--minimum-score=abc -f lint
history|tmp/out|-p tmp/out -f json
history|tmp/out|--path=tmp/out --no-browser
history||lib -f console
history||lib/flog/complex.rb app -f json
history||lib/flog/complex_symlink.rb lib/flog/complex.rb --deduplicate-symlinks -f json
history||--churn-after 2024-03-01 -f json
history||nonexistent -f console
syntax_error||-f console
syntax_error||lib/broken.rb -f console
syntax_error||lib/complex.rb -f json
history||-f
history||-f console -f
history||-f con -f lint
history||-f --format=json
history||-fconsole
history||--form=console
history||--format=xml
history||-f xml
history||--coverage-path coverage -f json
history||--custom-format Foo::Bar
history||--bogus
history||-z
history||--
history||-v
history||--version
history||-h
history||--help
history||--he
history||--ver
history||-t
history||-t 3
history||-b
coverage||--no-browser
coverage||-f json
coverage||lib -f console
coverage_invalid||-f json
coverage_null||-f json
coverage_one_character||-f json
coverage_array||-f json
coverage_float_line||-f json
coverage_no_timestamp||-f json
coverage_lock||-f json
coverage_configured_path||-f json
coverage_configured_path||--coverage-path coverage -f json
no_git||--no-browser
no_git||-f console
config||
config||-f json
config||-s 1
config||--no-browser lib other
config_root|report_out|
config_root|report_out|-f console
config_glob||
config_glob||-f console
config_glob_plain||-f console
config_glob_plain||-f json
config_empty||-f console
config_invalid||-f console
branches||-b feature -f console
branches||-b feature -t 0 -f console
branches||-b feature -t 100 -f json
branches||-b feature,main -f console
branches||-b main -f console
branches||-m -f console
branches||-m feature -f lint
branches||--mode-ci=feature --no-browser
engine_settings||-f console
engine_settings||-f json
'

failed=0
while IFS='|' read -r fixture report_dir args; do
  [ -n "$fixture" ] || continue
  case "$fixture|$report_dir|$args" in *"$pattern"*) ;; *) continue ;; esac
  # shellcheck disable=SC2086
  if ! PARITY_REPORT_DIR="${report_dir:-tmp/rubycritic}" "$here/run.sh" "$fixtures/$fixture" $args; then
    failed=1
  fi
done <<<"$cases"
[ -n "${PARITY_FIXTURES:-}" ] || rm -rf "$fixtures"
exit $failed

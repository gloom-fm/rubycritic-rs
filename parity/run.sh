#!/usr/bin/env bash
# Runs RubyCritic 5.0.0 (the gem, from parity/Gemfile) and the rubycritic
# binary on a copy of a fixture, at the same absolute path, and
# compares stdout, the exit status and every file under the report
# directory. stderr is compared too, but only reported.
#
#   parity/run.sh FIXTURE_DIR [RUBYCRITIC_ARGS...]
#
# Environment:
#   RUBYCRITIC_BINARY  the binary (default: target/release/rubycritic)
#   PARITY_WORK        where to run (default: a new temporary directory)
#   PARITY_KEEP        keep the outputs when set
#   PARITY_REPORT_DIR  report directory, relative to the fixture
#                      (default: tmp/rubycritic)
#   RBENV_VERSION      the Ruby the oracle runs under
#   PARITY_GEMFILE     the oracle's Gemfile (default: parity/Gemfile)
set -u
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
fixture="$(cd "$1" && pwd)"; shift
binary="${RUBYCRITIC_BINARY:-$root/target/release/rubycritic}"
work="${PARITY_WORK:-$(mktemp -d "${TMPDIR:-/tmp}/rubycritic-parity.XXXXXX")}"
report_dir="${PARITY_REPORT_DIR:-tmp/rubycritic}"
project="$work/project"
timestamp="$(date +%s)"
# The fixtures carry their own .ruby-version (the binary reads it for
# Prism's syntax version); the oracle runs under the Ruby rbenv picks
# for this checkout, or under RBENV_VERSION when set.
if command -v rbenv >/dev/null; then
  RBENV_VERSION="${RBENV_VERSION:-$(cd "$root" && rbenv version-name)}"
  export RBENV_VERSION
fi
# A fixture's .ruby-version is rewritten to name that Ruby, since the
# binary parses with the syntax of the version it names.
oracle_ruby_version="$(cd "$root" && ruby -e 'print RUBY_VERSION')"
mkdir -p "$work/ruby" "$work/rust"

run() { # side command...
  local side="$1"; shift
  rm -rf "$project" && cp -a "$fixture" "$project"
  if [ -f "$project/.ruby-version" ]; then printf 'ruby-%s\n' "$oracle_ruby_version" >"$project/.ruby-version"; fi
  find "$project" -name .resultset.json -exec sed -i "s|@PROJECT@|$project|g; s|@TIMESTAMP@|$timestamp|g" {} +
  (cd "$project" && "$@" >"$work/$side/stdout" 2>"$work/$side/stderr" </dev/null; echo $? >"$work/$side/status")
  if [ -d "$project/$report_dir" ]; then cp -a "$project/$report_dir" "$work/$side/report"; fi
  (cd "$project" && git status --porcelain --ignored 2>/dev/null | grep -v "^!! tmp/" >"$work/$side/git_status" || true)
}

run ruby env BUNDLE_GEMFILE="${PARITY_GEMFILE:-$here/Gemfile}" BUNDLE_PATH="$here/vendor/bundle" bundle exec rubycritic "$@"
run rust "$binary" "$@"

# The report draws its charts without Highcharts (DIVERGENCES.md): the
# oracle's Highcharts file and <script> tags are dropped before comparing,
# and the files holding the chart code are compared by neither side.
if [ -d "$work/ruby/report" ]; then
  rm -f "$work/ruby/report/assets/vendor/javascripts/highcharts.src-4.0.1.js"
  find "$work/ruby/report" -name '*.html' -exec sed -i '/<script src="[./]*assets\/vendor\/javascripts\/highcharts\.src-4\.0\.1\.js"><\/script>/d' {} +
fi
chart_files="-x application.js -x application.css"

failed=0
for name in status stdout git_status; do
  if ! cmp -s "$work/ruby/$name" "$work/rust/$name"; then
    echo "DIFF $name ($fixture $*)"; diff "$work/ruby/$name" "$work/rust/$name" | head -20; failed=1
  fi
done
if [ -d "$work/ruby/report" ] || [ -d "$work/rust/report" ]; then
  # shellcheck disable=SC2086
  if ! diff -rq $chart_files "$work/ruby/report" "$work/rust/report" >/dev/null 2>&1; then
    echo "DIFF report ($fixture $*)"; diff -rq $chart_files "$work/ruby/report" "$work/rust/report" | head -20; failed=1
  fi
fi
if ! cmp -s "$work/ruby/stderr" "$work/rust/stderr"; then
  echo "note: stderr differs ($fixture $*)"
fi
if [ -n "${PARITY_KEEP:-}" ] || [ "$failed" = 1 ]; then echo "outputs in $work"; else rm -rf "$work"; fi
exit $failed

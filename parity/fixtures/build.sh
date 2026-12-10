#!/usr/bin/env bash
# Builds the parity fixtures into OUT_DIR, one directory per fixture. The
# git repositories get fixed author and committer dates, so churn and the
# dates in the reports are the same on every build.
#
#   parity/fixtures/build.sh OUT_DIR
#
# A `.resultset.json` holds `@PROJECT@` and `@TIMESTAMP@`, which
# parity/run.sh replaces with the project's path and the current time
# after it copies the fixture (SimpleCov keys files by absolute path and
# ignores results older than ten minutes).
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
files="$here/files"
out="$1"
rm -rf "$out"
mkdir -p "$out"
out="$(cd "$out" && pwd)"

export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null

new_repository() { # dir
  mkdir -p "$1"
  git -C "$1" init -q -b main
}

commit() { # dir date message
  git -C "$1" add -A
  GIT_AUTHOR_DATE="$2" GIT_COMMITTER_DATE="$2" \
    git -C "$1" -c user.name=Parity -c user.email=parity@example.com -c commit.gpgsign=false \
    commit -q -m "$3"
}

resultset() { # dir covered_file...
  local dir="$1"; shift
  mkdir -p "$dir/coverage"
  {
    printf '{\n  "RSpec": {\n    "coverage": {\n'
    local first=1 file lines
    for file in "$@"; do
      lines="$(awk 'BEGIN { ORS = "" } { if (NR > 1) print ", "; if ($0 ~ /^ *(end|#.*)?$/) print "null"; else print (NR % 3 == 0 ? 0 : NR % 4) }' "$dir/$file")"
      [ $first = 1 ] || printf ',\n'
      printf '      "@PROJECT@/%s": {\n        "lines": [%s]\n      }' "$file" "$lines"
      first=0
    done
    printf '\n    },\n    "timestamp": @TIMESTAMP@\n  }\n}\n'
  } >"$dir/coverage/.resultset.json"
}

# history: several commits, a rename, subdirectories, a Rake file,
# `.reek.yml` with `exclude_paths`, `.flayignore`, `.ruby-version`, a
# symlink and coverage.
dir="$out/history"
new_repository "$dir"
mkdir -p "$dir/lib/flay" "$dir/lib/flog" "$dir/app/models"
cp "$files/flay/smelly.rb" "$files/flay/smelly2.rb" "$dir/lib/flay/"
cp "$files/flog/complex.rb" "$dir/lib/flog/"
cp -r "$files/reek" "$dir/lib/reek"
cp "$files/module_names.rb" "$dir/app/models/"
commit "$dir" "2024-01-15T10:00:00+0000" "Add samples"
cp "$files/flog/smelly.rb" "$dir/lib/flog/"
cat "$files/methods_count.rb" >>"$dir/app/models/module_names.rb"
cp "$files/no_methods.rb" "$dir/app/models/"
commit "$dir" "2024-02-20T16:30:00+0100" "Add more samples"
git -C "$dir" mv lib/reek/smelly.rb lib/reek/renamed_smelly.rb
printf 'task :default do\n  puts 1\nend\n' >"$dir/lib/tasks.rake"
commit "$dir" "2024-03-05T08:15:00-0500" "Rename a sample"
printf "exclude_paths:\n  - lib/reek/excluded.rb\n" >"$dir/.reek.yml"
printf 'lib/flay/smelly2.rb\n' >"$dir/.flayignore"
printf 'ruby-3.3.0\n' >"$dir/.ruby-version"
ln -s complex.rb "$dir/lib/flog/complex_symlink.rb"
mkdir -p "$dir/tmp" && cp "$files/flog/smelly.rb" "$dir/tmp/ignored.rb"
resultset "$dir" lib/flog/complex.rb lib/flog/smelly.rb lib/reek/renamed_smelly.rb
commit "$dir" "2024-04-01T12:00:00+0000" "Configure"

# syntax_error: a file Prism cannot parse, which Flog and Flay skip and
# Reek raises on, next to one it can.
dir="$out/syntax_error"
new_repository "$dir"
mkdir -p "$dir/lib"
cp "$files/flog/complex.rb" "$dir/lib/"
printf 'class Broken\n  def broken(\nend\n' >"$dir/lib/broken.rb"
commit "$dir" "2024-04-02T12:00:00+0000" "Break"

# coverage: SimpleCov's `.resultset.json` with `# :nocov:` toggles,
# `# simplecov:disable` directives, line arrays shorter and longer than
# their files, negative counts, files SimpleCov's default profiles skip
# (relative, under spec/ or vendor/bundle/), a file not on disk, and a
# second command whose results are not used. The coverage_* fixtures
# below change only `coverage/.resultset.json` (or where it is).
coverage_project() { # dir
  mkdir -p "$1/lib" "$1/spec" "$1/vendor/bundle/gems"
  cp "$files"/coverage/*.rb "$1/lib/"
  printf 'describe 1 do\n  it { 1 }\nend\n' >"$1/spec/counts_spec.rb"
  printf 'module Gem\n  def self.a\n    1\n  end\nend\n' >"$1/vendor/bundle/gems/gem.rb"
}
dir="$out/coverage"
coverage_project "$dir"
resultset "$dir" lib/nocov.rb lib/unpaired_nocov.rb lib/directives.rb spec/counts_spec.rb vendor/bundle/gems/gem.rb
python3 - "$dir/coverage/.resultset.json" <<'PYTHON'
import json, sys
path = sys.argv[1]
text = open(path).read()
# The placeholders are not JSON; swap them out while editing.
data = json.loads(text.replace('@TIMESTAMP@', '0'))
coverage = data['RSpec']['coverage']
coverage['@PROJECT@/lib/counts.rb'] = {'lines': [None, 2, -1, None, None, 0], 'branches': {}}
coverage['lib/relative.rb'] = {'lines': [1]}
coverage['@PROJECT@/lib/missing.rb'] = {'lines': [1]}
data['Minitest'] = {'coverage': {'@PROJECT@/lib/nocov.rb': {'lines': [0] * 20}}, 'timestamp': 0}
open(path, 'w').write(json.dumps(data, indent=2).replace('"timestamp": 0', '"timestamp": @TIMESTAMP@'))
PYTHON

coverage_variant() { # name resultset_text [coverage_dir]
  local dir="$out/$1" coverage_dir="${3:-coverage}"
  coverage_project "$dir"
  mkdir -p "$dir/$coverage_dir"
  printf '%s' "$2" >"$dir/$coverage_dir/.resultset.json"
}
long_lines='{"RSpec": {"coverage": {"@PROJECT@/lib/counts.rb": {"lines": [null, 1, 1, null, null, 0, 0, null, null, 5, 5]}}, "timestamp": @TIMESTAMP@}}'
coverage_variant coverage_invalid '{"RSpec": {"coverage": {"@PROJECT@/lib/counts.rb": {"lines": [1, 2,'
coverage_variant coverage_null 'null'
coverage_variant coverage_one_character '{'
coverage_variant coverage_array '[["RSpec", {"coverage": {"@PROJECT@/lib/counts.rb": {"lines": [null, 1, 0]}}, "timestamp": @TIMESTAMP@}]]'
coverage_variant coverage_float_line '{"RSpec": {"coverage": {"@PROJECT@/lib/counts.rb": {"lines": [null, 1.0]}}, "timestamp": @TIMESTAMP@}}'
coverage_variant coverage_no_timestamp '{"RSpec": {"coverage": {}}}'
coverage_variant coverage_lock "$long_lines"
: >"$out/coverage_lock/coverage/.resultset.json.lock"
coverage_variant coverage_configured_path "$long_lines" cov
printf 'coverage_path: cov\n' >"$out/coverage_configured_path/.rubycritic.yml"

# no_git: no version control.
dir="$out/no_git"
mkdir -p "$dir/lib"
cp "$files/flog/complex.rb" "$files/reek/smelly.rb" "$dir/lib/"

# config: `.rubycritic.yml` with paths, formats (one unknown), a minimum
# score the code is below, and suppressed ratings.
dir="$out/config"
new_repository "$dir"
mkdir -p "$dir/lib" "$dir/other"
cp "$files/flog/complex.rb" "$files/reek/smelly.rb" "$dir/lib/"
cp "$files/flay/smelly.rb" "$dir/other/"
cat >"$dir/.rubycritic.yml" <<'YAML'
paths:
  - lib
formats:
  - console
  - lint
  - bogus
minimum_score: 99.5
suppress_ratings: true
no_browser: true
YAML
commit "$dir" "2024-05-01T09:00:00+0000" "Configured project"

# config_root: the report written to another root, as JSON.
dir="$out/config_root"
new_repository "$dir"
mkdir -p "$dir/lib"
cp "$files/flog/smelly.rb" "$dir/lib/"
cat >"$dir/.rubycritic.yml" <<'YAML'
root: report_out
formats:
  - json
YAML
commit "$dir" "2024-05-02T09:00:00+0000" "Configured root"

# config_glob: a path with `**`.
dir="$out/config_glob"
new_repository "$dir"
mkdir -p "$dir/app/models" "$dir/app/controllers" "$dir/script"
cp "$files/flog/complex.rb" "$dir/app/models/"
cp "$files/reek/smelly.rb" "$dir/app/controllers/"
cp "$files/flay/smelly.rb" "$dir/script/"
cat >"$dir/.rubycritic.yml" <<'YAML'
paths:
  - 'app/**'
no_browser: true
YAML
commit "$dir" "2024-05-03T09:00:00+0000" "Configured glob"

# config_glob_plain: a path with `**/` followed by a plain name.
dir="$out/config_glob_plain"
new_repository "$dir"
mkdir -p "$dir/src/admin/app" "$dir/src/app" "$dir/src/lib"
cp "$files/flog/complex.rb" "$dir/src/admin/app/"
cp "$files/reek/smelly.rb" "$dir/src/app/"
cp "$files/flay/smelly.rb" "$dir/src/lib/"
cat >"$dir/.rubycritic.yml" <<'YAML'
paths:
  - 'src/**/app'
YAML
commit "$dir" "2024-05-03T10:00:00+0000" "Configured glob with a plain name"

# config_empty: an empty `.rubycritic.yml`.
dir="$out/config_empty"
mkdir -p "$dir/lib"
cp "$files/flog/smelly.rb" "$dir/lib/"
: >"$dir/.rubycritic.yml"

# config_invalid: `.rubycritic.yml` that is not YAML.
dir="$out/config_invalid"
mkdir -p "$dir/lib"
cp "$files/flog/smelly.rb" "$dir/lib/"
printf 'paths: [lib\n' >"$dir/.rubycritic.yml"

# branches: `main` and `feature`, for comparing branches.
dir="$out/branches"
new_repository "$dir"
mkdir -p "$dir/lib"
cp "$files/base_branch_file.rb" "$dir/lib/signup.rb"
cp "$files/flog/complex.rb" "$dir/lib/"
commit "$dir" "2024-06-01T10:00:00+0000" "Base"
git -C "$dir" checkout -q -b feature
cp "$files/feature_branch_file.rb" "$dir/lib/signup.rb"
cp "$files/reek/smelly.rb" "$dir/lib/"
commit "$dir" "2024-06-02T10:00:00+0000" "Feature"
git -C "$dir" checkout -q main

# smell_settings: `.rubycritic.yml` turning smells off by name, by
# analyser and by file, and `# rubycritic:disable` comments: on their own
# line until `enable`, and after code, disabling a Flay smell in one of
# its files. RubyCritic reads neither, so parity/check.sh
# does not run this fixture; rubycritic-lsp/tests/parity.rs does.
dir="$out/smell_settings"
new_repository "$dir"
mkdir -p "$dir/db" "$dir/lib/flay" "$dir/lib/flog" "$dir/lib/reek"
cp "$files/flay/smelly.rb" "$dir/db/schema.rb"
sed 's/^  def flay(parts)$/& # rubycritic:disable Flay\/DuplicateCode/' "$files/flay/smelly.rb" >"$dir/lib/flay/smelly.rb"
cp "$files/flay/smelly2.rb" "$dir/lib/flay/"
sed -e 's/^  def method_missing/  # rubycritic:disable Flog\n&/' -e 's/^  end$/&\n  # rubycritic:enable Flog/' \
  "$files/flog/complex.rb" >"$dir/lib/flog/complex.rb"
cp "$files/flog/smelly.rb" "$dir/lib/flog/"
cp "$files/reek/smelly.rb" "$dir/lib/reek/"
cat >"$dir/.rubycritic.yml" <<'YAML'
AllSmells:
  Exclude:
    - "db/**/*"
Reek/BooleanParameter:
  Enabled: false
Reek/IrresponsibleModule:
  Exclude:
    - "lib/{flay,reek}/*.rb"
Flog:
  Exclude:
    - "lib/flog/smelly.rb"
YAML
commit "$dir" "2024-07-01T10:00:00+0000" "Turn smells off"

# engine_settings: `.rubycritic.yml` setting what the engines do, which
# RubyCritic ignores: `Reek/TooManyStatements: MaxStatements` and the Flog
# and Flay entries, at defaults. The oracle gets the same Reek setting
# through the `.reek.yml` the fixture also carries, so the Reek smells
# must match, and they are only there because of it: `long.rb`'s method
# holds fewer statements than the default `max_statements` (5), so a
# setting left out of either side does not smell. The Flog and Flay keys
# are present but inert on both sides. parity/check.sh runs this fixture.
dir="$out/engine_settings"
new_repository "$dir"
mkdir -p "$dir/lib/flog" "$dir/lib/reek"
cp "$files/flog/complex.rb" "$dir/lib/flog/"
cp "$files/reek/smelly.rb" "$dir/lib/reek/"
printf 'class Long\n  def long(a)\n    b = a\n    c = b\n    d = c\n    e = d\n  end\nend\n' >"$dir/lib/reek/long.rb"
cat >"$dir/.rubycritic.yml" <<'YAML'
Flay:
  Mass: 16
Flog/HighComplexity:
  Score: 25
Flog/VeryHighComplexity:
  Score: 60
Reek/TooManyStatements:
  MaxStatements: 2
YAML
printf 'detectors:\n  TooManyStatements:\n    max_statements: 2\n' >"$dir/.reek.yml"
commit "$dir" "2024-07-02T10:00:00+0000" "Set engine settings"

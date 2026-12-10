# Turning smells off

Smells can be turned off by name in `.rubycritic.yml`, by file with
`Exclude` globs, and on some lines with `# rubycritic:disable` comments, as
RuboCop turns cops off. Both `rubycritic` and `rubycritic-lsp` honor them.

A smell's name is `<Analyser>/<smell type>`:

- `Flay/DuplicateCode`
- `Flog/HighComplexity` and `Flog/VeryHighComplexity`
- `Reek/<detector>`, for each of Reek's detectors, e.g. `Reek/FeatureEnvy`

The analyser's name alone (`Flay`, `Flog` or `Reek`) covers all of its smells.

## In `.rubycritic.yml`

```yml
AllSmells:
  Exclude:           # these files are not analysed at all
    - "db/schema.rb"
    - "vendor/**/*"

Flog/HighComplexity:
  Enabled: false     # turned off in every file

Reek/FeatureEnvy:
  Exclude:           # turned off in the files matching these globs
    - "app/{serializers,presenters}/**/*.rb"

Flay:
  Exclude:           # every Flay smell turned off in these files
    - "spec/**/*"
```

- `Enabled: false` turns the smell off in every file.
- `Exclude` under a smell's or analyser's name turns it off in the files
  matching one of the globs.
- `AllSmells: Exclude` takes the matching files out of the analysis: they
  get no module in the report and are not given to Flay. `AllSmells` takes
  only `Exclude`.
- When both an analyser's name and a smell's name set `Enabled`, the smell's
  name wins. The `Exclude` globs of both apply.
- Globs are matched against the path relative to the project root, as
  RuboCop matches them (`File.fnmatch?` with `FNM_PATHNAME` and
  `FNM_EXTGLOB`, so `{a,b}` is expanded).
- Only the `.rubycritic.yml` in the project root is read. When comparing
  branches (`-b`, `--mode-ci`) its settings apply to both branches.

## Inline comments

```ruby
# rubycritic:disable Flog/HighComplexity, Reek/FeatureEnvy
def long_method
  # ...
end
# rubycritic:enable Flog/HighComplexity, Reek/FeatureEnvy

def other_method(a) # rubycritic:disable Reek/UtilityFunction
  a.to_s
end
```

- `# rubycritic:disable <names>` on a line of its own turns the named smells
  off from that line until a `# rubycritic:enable` naming them, or the end of
  the file.
- The same comment after code turns them off for that line only.
- `<names>` is a comma-separated list of the names above, or `all`.
  `# rubycritic:enable all` ends every `disable` before it. An `enable`
  ends only the names it lists as written: `enable Flog/HighComplexity`
  does not end `disable Flog`.
- A smell is dropped when every one of its lines in the file is turned off.
  A Flog smell's line is its method's `def` line; a Reek smell has the lines
  Reek reports.
- A Flay smell is turned off in each file separately: turning it off in
  `a.rb` keeps the same duplication in `b.rb`.

## Effect on the ratings

A smell turned off is dropped before the module's cost is computed, so a
Flay smell turned off adds nothing to the cost or the rating. The module's
duplication still counts it.

## Errors

An unknown smell name, an unknown key under a name, a value of the wrong
type, or a comment starting `# rubycritic:` that is not a `disable` or
`enable` comment naming at least one smell stops the run with exit status 1:

```
rubycritic: Unknown smell "Flog/HighComplexit" in ./.rubycritic.yml (ArgumentError)
Did you mean?  Flog/HighComplexity
               Flog/VeryHighComplexity
```

## Reek's own configuration

`.reek.yml` (`exclude_paths`, `detectors.<Name>.enabled`,
`detectors.<Name>.exclude`, `directories`) and `# :reek:<Name>` comments
still work as before, alongside these settings. A name also takes the
settings of the smells it covers, `Flay: Mass`, `Flog: Score` and the
`Reek/<Detector>` options:
[engine settings](engine-settings.md).

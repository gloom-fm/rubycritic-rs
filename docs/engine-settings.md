# Engine settings

Alongside `Enabled` and `Exclude`
(see [turning smells off](turning-smells-off.md)), a smell's or analyser's
name in `.rubycritic.yml` takes settings the engines themselves apply,
written with the same capitalized keys:

```yaml
Flay:
  Mass: 20            # the mass under which code is not a duplication (16)

Flog/HighComplexity:
  Score: 30           # the flog score at which a method is a smell (25)
Flog/VeryHighComplexity:
  Score: 70           # the score above which it is very high (60)

Reek/TooManyStatements:
  MaxStatements: 10   # Reek's detectors, by smell, capitalized
Reek/DuplicateMethodCall:
  MaxCalls: 2
  AllowCalls: [current_user]
Reek/NestedIterators:
  MaxAllowedNesting: 3
  IgnoreIterators: [tap, each_with_object]
Reek/UncommunicativeVariableName:
  Reject: ["^.$", "[0-9]$", "[A-Z]"]
  Accept: ["^_$"]
```

- `Enabled` and `Exclude` work as [turning smells off](turning-smells-off.md)
  describes; every other key under a name is an engine setting of the
  smells that name covers.
- A key holds an engine setting only where one exists: `Flay` takes `Mass`
  and `Fuzzy`; `Flog/HighComplexity` and `Flog/VeryHighComplexity` take
  `Score`; a `Reek/<Detector>` name takes the options Reek gives that
  detector, each option's name capitalized (`max_statements` as
  `MaxStatements`), with `Enabled` and `Exclude` for the two keys reek
  spells the same way. A detector with no other options, such as
  `Reek/FeatureEnvy`, takes only `Enabled` and `Exclude`. An unknown key
  stops the run, as an unknown smell name does.
- The values: `Mass`, `Fuzzy` and `Score` are whole numbers; a Reek
  detector's Integer option is a whole number (`5.0` is 5), `Accept` and
  `Reject` take the Array of names or `/.../` patterns `.reek.yml` does,
  and any other value stops the run, as the keys of
  [turning smells off](turning-smells-off.md) do.
- `Flog/VeryHighComplexity: Score` may not be below
  `Flog/HighComplexity: Score`.
- The settings apply to `rubycritic` and `rubycritic-lsp` alike, and reach
  the buffer analyses between saves: a `# rubycritic:disable` comment takes
  effect before a save, and so do these.

## Reek's own configuration

The `Reek/<Detector>` settings and `.reek.yml` both apply, `.rubycritic.yml`
winning per option:

```yaml
# .reek.yml
detectors:
  TooManyStatements:
    max_statements: 8
```

`.rubycritic.yml` with `Reek/TooManyStatements: MaxStatements: 5` runs the
detector at 5, and one without it at 8. `.reek.yml` keeps everything
`.rubycritic.yml` does not take: `exclude_paths`, the `directories`
sections and `/.../` patterns, and per-detector options written in snake
case.

## RubyCritic 5.0.0

The Ruby RubyCritic has none of these keys: it skips them in
`.rubycritic.yml` and reads `.reek.yml` alone, so a project that sets the
same values in both files runs the same in each
(see [the divergences](DIVERGENCES.md)).

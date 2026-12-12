An Uncommunicative Module Name is a class or module whose name says too little
about what it groups. This code smell is a case of
[Uncommunicative Name](https://github.com/troessner/reek/blob/v6.5.0/docs/Uncommunicative-Name.md): a name
that is one letter long, or distinguished only by a number, forces every reader
to open the file.

## Example

Given this configuration

```yaml
UncommunicativeModuleName:
  accept:
    - lassy
    - Util
  reject:
    - Helper
```

and a source file like this

```ruby
class Classy1; end # Should not be reported
class Util; end # Should not be reported
class BaseHelper; end # Should be reported
```

Reek reports `BaseHelper has the name 'BaseHelper'
(UncommunicativeModuleName)` at line 3, and stays quiet about `Classy1`, which
`lassy` in `accept` writes off, and about `Util`, which `accept` names outright.

## Semantics

Both classes and modules are checked, against the name of the constant without
its namespace. By default the detector reports:

* single-character names, matching `^.$`
* any name ending with a number, matching `[0-9]$`

Note that camelCase is not in the default set here, which is why `BaseHelper` is
caught only because `Helper` was added to `reject`. A name is reported when it
matches a `reject` pattern and no `accept` pattern. `reject` is matched against
the name on its own, `accept` against the fully qualified name, and both as
unanchored regexes, which is why `lassy` keeps `Classy1` off the list even
though it ends with a number.

## Configuration

Uncommunicative Module Name supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md),
plus:

| Option | Effect |
| --- | --- |
| `reject` | The name patterns to report. Defaults to single-letter names and names ending with a number. |
| `accept` | The name patterns to allow even when they match `reject`. Empty by default. |

Write an entry between slashes to match it as a regular expression, so
`reject: ["/^Klassy$/"]` reports `Klassy` but not `KlassyModule`.

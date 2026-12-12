# Fixing Too Many Methods

A class with methods `one` through `four` is usually two or three classes
pretending to be one. Split it along the seams its methods already show.

## 1. Extract Class

Group `Smelly`'s methods by the state and subject they work on and move each
group into a class of its own: `Reporter` for the ones that build output,
`Validator` for the ones that check input. `Smelly` keeps a small façade and
delegates, or disappears and callers use the new objects directly.

## 2. Move Method

When a group of methods is really about a collaborator `Smelly` already holds —
they all take it as an argument, or reach into its accessors — move them onto
that class and call them there. The count drops where the knowledge actually
lives, and `Smelly` stops being a place where other objects' business is
conducted.

## 3. Shrink the interface

Some of the methods are helpers that leaked out, or variants that differ only
by a flag. Make the helpers `private` in the class you moved them to, collapse
`report_json` and `report_csv` into one `report(format)` that dispatches to a
Strategy object, and delete what no caller uses. A narrower surface is the fix
as often as a new class is.

## Suppression

- Class-level: this is a class-level smell, so put
  `# rubycritic:disable Reek/TooManyMethods` on the line above `class Smelly`
  and `# rubycritic:enable Reek/TooManyMethods` on the line after the class's
  `end`. The warning reports only the class line, so that covers it.
- Context-level: exclude the class by name in `.reek.yml` (`detectors` keys
  are the detector's Pascal-case name; each entry is a regex against the
  context's full name, matched literally when not one):

```yaml
detectors:
  TooManyMethods:
    exclude:
      - Smelly
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/TooManyMethods:
  Exclude:
    - "app/models/concerns/**/*.rb"
```

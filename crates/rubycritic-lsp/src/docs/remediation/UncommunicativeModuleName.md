# Fixing Uncommunicative Module Name

`BaseHelper` groups code without saying what the code is for. Name the
namespace after the concept it collects.

## 1. Rename Class or Module

Give `BaseHelper` the name of what it helps with — `SidebarRenderer`,
`InvoiceTotals` — and rename `Classy1` to whatever distinguishes it from its
siblings. If the module exists only to hold shared methods, name it for the
ability it lends (`Renderable`, `Persistable`) rather than for the mechanism
(`Helper`, `Common`, `Base`).

## 2. Split the grab bag instead of naming it

Names like `Util` survive because the module collects unrelated methods. Sort
them: `Classy1` and its numbered neighbour usually want to be two classes, or
one class plus a subclass, each with the methods its own state needs. Where the
split is real, the awkward name disappears with it, and any `max`-style
grouping (`first`, `second`) is replaced by meaning.

## 3. Write off the exceptions in the configuration

Short and numbered names are legitimate in some places — a geometry namespace,
generated code, `V1` and `V2` API versions. Say so once, in the shared
`.reek.yml`, rather than suppressing each warning by hand:

```yaml
UncommunicativeModuleName:
  accept:
    - V1
    - V2
```

Entries match as substring regexes, so anchor with slashes
(`reject: ["/^Klassy$/"]`) when a plain string would catch names you meant to
keep.

## Suppression

- Class-level: this smell is reported on the class or module's own line, so put
  `# rubycritic:disable Reek/UncommunicativeModuleName` on the line above
  `class BaseHelper; end` and `# rubycritic:enable
  Reek/UncommunicativeModuleName` on the line after it. The warning is dropped
  only when every line it reports is covered.
- Context-level: exclude the class by name in `.reek.yml` (`detectors` keys
  are the detector's Pascal-case name; each entry is a regex against the
  context's full name, matched literally when not one):

```yaml
detectors:
  UncommunicativeModuleName:
    exclude:
      - BaseHelper
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/UncommunicativeModuleName:
  Exclude:
    - "app/helpers/**/*.rb"
```

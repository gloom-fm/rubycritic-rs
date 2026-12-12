# Fixing Uncommunicative Variable Name

A variable named `helper`, `var1`, or `tmp` makes every reader hold its
meaning in memory until the uses appear. Techniques, in preference order:

## 1. Rename Variable

Give the variable the name of what it holds. In the Example, `helper = 42`
becomes `retry_limit = 42` and `foobar = false` becomes `invoice_paid =
false`. Rename every read and write of the variable together; keep it
snake_case with no trailing digits or capitals, since those are exactly the
shapes the detector rejects.

## 2. Remove the Variable

Short-lived aliases are often what bad names hide. If `var1` is assigned
once and read once, inline the expression; if it is a block parameter the
body never reads, name it `_`, which the detector accepts by default. A
variable that only exists because the line grew too long is a hint to
Extract Method instead.

## 3. Accept Names That Are the Domain Language

Single letters are bad in general, but `x` in a coordinate helper or `i` in
a formula is the clearest name available. Rather than renaming every such
method, whitelist the names once with `accept` in the detector's
configuration (as the Example's `x` and `var1`), using `"/^foo$/"` syntax
when a plain string would match too much.

## Suppression

- Method-level: put `# rubycritic:disable Reek/UncommunicativeVariableName`
  on the line above the method and
  `# rubycritic:enable Reek/UncommunicativeVariableName` on the line after
  it ends (the warnings sit on the offending variables' lines, so a pair
  straddling the whole method is needed).
- Context-level: exclude the method by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex against
  the context's full name, matched literally when not one):

```yaml
detectors:
  UncommunicativeVariableName:
    exclude:
      - omg
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/UncommunicativeVariableName:
  Exclude:
    - "spec/**/*.rb"
```

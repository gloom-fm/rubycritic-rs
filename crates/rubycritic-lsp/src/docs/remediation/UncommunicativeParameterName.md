# Fixing Uncommunicative Parameter Name

A parameter named `x`, `arg1`, or `foobar` makes every reader inspect the
body to learn what the argument means. Techniques, in preference order:

## 1. Rename Parameter

Give the parameter the name of the concept it carries. In the Example,
`omg(foobar)` reads better as `omg(customer_note)`, and `omg(arg1)` as
`omg(invoice)`. Rename the declaration and every use in the body together;
snake_case, no trailing digits, no camelCase, because those are exactly the
shapes the detector rejects.

## 2. Mark an Unused Parameter with an Underscore

When the parameter must stay for the signature — an override, an interface,
a callback's arity — but the method never reads it, name it `_note`. The
detector treats a leading underscore as the deliberate "unused" convention
and stays quiet as long as the body really does not use it.

## 3. Accept Names That Are the Domain Language

Single letters are bad in general, but `x` in a coordinate helper or `i` in
a math formula can be the clearest name available. Rather than renaming
every such method, whitelist the names once with `accept` in the detector's
configuration (as the Example's `x` and `arg1`), using `"/^foo$/"` syntax
when a plain string would match too much.

## Suppression

- Method-level: put `# rubycritic:disable Reek/UncommunicativeParameterName`
  on the line above the method and
  `# rubycritic:enable Reek/UncommunicativeParameterName` on the line after
  it ends.
- Context-level: exclude the method by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex against
  the context's full name, matched literally when not one):

```yaml
detectors:
  UncommunicativeParameterName:
    exclude:
      - omg
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/UncommunicativeParameterName:
  Exclude:
    - "spec/**/*.rb"
```

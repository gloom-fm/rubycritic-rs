# Fixing Unused Parameters

A parameter the method never reads is dead weight in the signature.
Techniques, in preference order:

## 1. Remove Unused Parameter

Drop `z` from `Klass#unused_parameters(x, y, z)` and update every call
site to pass just two arguments. Check the method's callers first — if they
are inside your codebase, the compiler of your tests will confirm the
change; a parameter that arrived here by accretion usually has callers that
can drop the value too.

## 2. Use the Parameter

An unused parameter is often a bug wearing a disguise. In the Example,
`puts x,y # but not z` may have meant to print `z`; decide what the method
owes the argument (`value.zero? ? handle(z) : ...`) and make good on it. If
the need disappeared but the method's two jobs now look unrelated,
Extract Method is the better repair.

## 3. Mark It Unused with an Underscore

When the signature must stay — an override, an interface, a callback's
arity — rename `z` to `_z`. The detector treats a leading underscore as
the deliberate "unused" convention and reports nothing further.

## Suppression

- Method-level: put `# rubycritic:disable Reek/UnusedParameters` on the line
  above the method and `# rubycritic:enable Reek/UnusedParameters` on the
  line after it ends. A `# rubycritic:disable Reek/UnusedParameters` on the
  `def` line itself is enough: the warnings are reported on that line, so
  the side comment silences the whole method.
- Context-level: exclude the method by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex against
  the context's full name, matched literally when not one):

```yaml
detectors:
  UnusedParameters:
    exclude:
      - Klass#unused_parameters
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/UnusedParameters:
  Exclude:
    - "app/controllers/**/*.rb"
```

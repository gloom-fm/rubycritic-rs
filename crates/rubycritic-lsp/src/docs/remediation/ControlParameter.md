# Fixing Control Parameter

A parameter that only steers a branch means the caller knows too much
about the callee's internals. The fixes below remove the steering wheel.

## 1. Split the Method and Move the Decision to the Caller

For `write(quoted)`, delete the dispatcher and expose the two real
operations — `write_quoted` and `write_unquoted` — as separate methods.
The callers of `write` already know which one they want, so the branch
moves to where the knowledge lives, and the coupling disappears.

## 2. Replace Conditional with Polymorphism

When the "which branch" decision comes from the kind of thing being
written, encode it in the object: give each writer a `write_to(output)`
method — `QuotedWriter` and `UnquotedWriter` — and let the caller hold
whichever writer fits the situation. Adding a third style then means
adding a class, not editing a conditional.

## 3. Replace Parameter with Method

When the branch condition is derivable from state both sides can see,
drop the parameter and compute the decision inside the callee:
`write` checks `@value.needs_quoting?` itself. The caller passes data
only, and cannot contradict the callee about how to handle it.

## Suppression

- Method-level: put `# rubycritic:disable Reek/ControlParameter` on the
  line above the method and `# rubycritic:enable Reek/ControlParameter`
  on the line after it ends.
- Context-level: exclude the method by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex
  against the context's full name, matched literally when not one):

```yaml
detectors:
  ControlParameter:
    exclude:
      - Object#write
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/ControlParameter:
  Exclude:
    - "lib/adapters/**/*.rb"
```

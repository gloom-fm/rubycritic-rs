# Fixing Manual Dispatch

A `respond_to?` guard means the code does not trust its collaborator to
understand the message. Make the contract real and the guard becomes
dead weight.

## 1. Null Object

When "does not respond to `bar`" really means "has no behavior here",
give the absent case an implementation instead of a branch: `MyManualDispatcher`
holds a `foo` that always responds to `bar` — a `NullFoo` whose `bar`
does nothing. `call` reduces to `foo.bar`, and the check disappears.

## 2. Decide at Construction (Dependency Injection)

If the choice of behavior depends on the kind of `foo`, make that
choice once where the object is built: pass a `BarCapable` or a
`Barless` adapter that translates to `foo`'s real interface. Dispatch
happens through the constructor, not inside `call`.

## 3. Widen the Interface

When every plausible `foo` should respond to `bar`, the guard is
stale documentation: add `bar` to the collaborators that lack it (or
raise loudly in one shared base), and delete the `respond_to?`
conditional so violating the contract fails as a normal `NoMethodError`.

## Suppression

- Method-level: put `# rubycritic:disable Reek/ManualDispatch` on the
  line above the method and `# rubycritic:enable Reek/ManualDispatch`
  on the line after it ends.
- Context-level: exclude the method by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex
  against the context's full name, matched literally when not one):

```yaml
detectors:
  ManualDispatch:
    exclude:
      - MyManualDispatcher#call
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/ManualDispatch:
  Exclude:
    - "lib/compat/**/*.rb"
```

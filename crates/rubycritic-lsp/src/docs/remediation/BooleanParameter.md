# Fixing Boolean Parameter

A flag parameter makes the caller choose the callee's behavior. The
fixes below move that decision to a place where it costs less coupling.

## 1. Split the Method

For `Dummy#hit_the_switch(switch = true)`, move the `if` branch into one
method and the `else` branch into another — `hit_switch` and
`leave_switch_alone` — then delete `hit_the_switch` and make the original
caller decide which of the two to invoke. Each method now has a name
that describes what it does, and no flag.

## 2. Replace Parameter with Method

When the flag is derivable from state the callee already has, drop it
and ask the object itself: instead of `hit_the_switch(true)`, let
`hit_the_switch` consult its own `@armed?` (or a predicate parameter
object). The caller stops dictating an internal branch.

## 3. Replace Conditional with Polymorphism

When many callers pass the flag and the branches grow, give the two
behaviors their own classes behind one interface: a `Switch` object
with `SwitchHit` and `SwitchIdle` implementations, selected once at
construction. Calls become `switch.perform` with no argument, and new
behaviors arrive without touching the callers.

## Suppression

- Method-level: put `# rubycritic:disable Reek/BooleanParameter` on the
  line above the method and `# rubycritic:enable Reek/BooleanParameter`
  on the line after it ends.
- Context-level: exclude the method by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex
  against the context's full name, matched literally when not one):

```yaml
detectors:
  BooleanParameter:
    exclude:
      - Dummy#hit_the_switch
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/BooleanParameter:
  Exclude:
    - "spec/**/*.rb"
```

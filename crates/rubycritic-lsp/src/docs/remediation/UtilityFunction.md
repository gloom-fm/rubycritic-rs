# Fixing Utility Function

A method that never touches its object's state does not belong in that
object's instance interface. Techniques, in preference order:

## 1. Move Method

Move `UtilityFunction#showcase` to the class of the object it actually
works on — `argument`'s class gains a `showcase` (or, when that class is
not yours, to a helper class or module built around it) — and callers send
the message there. This is also the cure when the method envies its
parameter: the behavior lands next to the data it uses.

## 2. Make the Standalone Nature Explicit

When the operation is genuinely general — formatting, conversion, a pure
calculation — promote it instead of pretending it needs an instance: turn
it into a class method (`def self.showcase(argument)`), which the detector
ignores, or gather such functions into a module of their own so the host
class sheds the un-cohesive code. If several methods of the class are
utility functions sharing a theme, Extract Class into that helper module.

## 3. Give the Method a Reason to Use the Instance

If `showcase` really belongs on the class, let it use what the class knows:
read an instance variable (`@locale`, `@precision`), delegate a step to a
collaborator the object holds, or call another method of the class. Then it
depends on instance state and is no longer swappable.

## Suppression

- Method-level: a `# rubycritic:disable Reek/UtilityFunction` on the `def`
  line is enough — the warning is reported on that line, so the side comment
  silences the smell for the whole method. Otherwise put
  `# rubycritic:disable Reek/UtilityFunction` on the line above the method
  and `# rubycritic:enable Reek/UtilityFunction` on the line after it ends.
- Context-level: exclude the method by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex against
  the context's full name, matched literally when not one):

```yaml
detectors:
  UtilityFunction:
    exclude:
      - UtilityFunction#showcase
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/UtilityFunction:
  Exclude:
    - "app/helpers/**/*.rb"
```

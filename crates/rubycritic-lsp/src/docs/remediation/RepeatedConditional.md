# Fixing Repeated Conditional

When one class asks the same question three times, the question is really a
seam in the design. Move the decision to where it is made once.

## 1. Replace Conditional with Polymorphism

`switch` says `RepeatedConditionals` has two kinds of behaviour. Express them
as two classes — `LoudRepeater` and `SilentRepeater` — each with its own
`repeat_1`, `repeat_2`, and `repeat_3`, and let a factory or the caller pick
one. The tests disappear because the class that is instantiated already made
the choice.

## 2. Move the check to the boundary

If the flag genuinely stays a flag, test it once instead of in every method.
Have `switch` decide which collaborator to hand out (`@on_repeat`), or gate
the entry point: one `def repeat_all; return unless switch; repeat_1; repeat_2;
repeat_3; end` leaves the individual methods unconditional.

## 3. Push the decision onto the value

When the condition is a question about another object — `if switch`, `if
status == :active` — give that object a message that carries the behavior
instead. A `Switch` Value Object can answer `#on?` and take a block, or expose
`when_on { ... }`, so callers stop branching and the class stops repeating the
test.

## Suppression

- Method-level: put `# rubycritic:disable Reek/RepeatedConditional` on the
  line above the method and `# rubycritic:enable Reek/RepeatedConditional` on
  the line after it ends. This warning reports the line of every test, so
  each of them (lines 5, 9, and 13 above) has to fall inside a disabled range
  for the smell to drop; covering the whole class body is the usual way.
- Context-level: exclude the class by name in `.reek.yml` (`detectors` keys
  are the detector's Pascal-case name; each entry is a regex against the
  context's full name, matched literally when not one):

```yaml
detectors:
  RepeatedConditional:
    exclude:
      - RepeatedConditionals
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/RepeatedConditional:
  Exclude:
    - "lib/legacy/**/*.rb"
```

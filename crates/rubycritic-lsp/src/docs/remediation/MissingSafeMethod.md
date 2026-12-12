# Fixing Missing Safe Method

The `!` tells a caller "there is a tamer way to do this". Either give them
that tamer way, or stop advertising it.

## 1. Write the safe counterpart

Add the bang-less method next to the dangerous one, so `C#bar!` is accompanied
by `C#bar`. Follow the standard library's split: the safe version reports
failure by returning `nil` or `false` (or gives back a new object instead of
mutating), and the bang version raises the same failure or mutates in place.
The pair is what makes each half readable.

## 2. Drop the bang

When the class genuinely offers one behaviour and there is no safer variant
worth having, the mark is decoration. Rename `bar!` to `bar` and put the
danger where a reader can see it: document the raised error, or return a
result object rather than raising, so the name no longer has to shout.

## 3. Move the danger to a module

If `bar!` is dangerous only because of state another object owns, the method
may belong elsewhere. A mixin module is the sanctioned home for a dangerous
version of an inherited method — Reek checks bang methods in class contexts
only, so `module Dangerous; def foo!; end; end` included into `Son` says
"this is the risky override of `Parent#foo`" without a warning.

## Suppression

- Method-level: put `# rubycritic:disable Reek/MissingSafeMethod` on the line
  above the method and `# rubycritic:enable Reek/MissingSafeMethod` on the
  line after it ends.
- Context-level: exclude the class by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex against
  the context's full name, matched literally when not one):

```yaml
detectors:
  MissingSafeMethod:
    exclude:
      - C
```

  The same detector reads that list a second way: an entry equal to a bang
  method's own name (`bar!`) silences that method alone and leaves its
  siblings reported.

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/MissingSafeMethod:
  Exclude:
    - "lib/deprecated/**/*.rb"
```

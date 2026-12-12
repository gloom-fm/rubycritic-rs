# Fixing Too Many Statements

A long method hides several ideas in one place. Break it at the points where
the reader already has to pause.

## 1. Extract Method

Take each step of `parse` that the reader has to interpret on its own and give
it a name: `first_option(arg, argv)`, `coerced_value(val)`,
`shift_consumed_argument(argv, opt, arg)`. The parent method keeps the shape of
the algorithm and loses its statements, and each extracted method can be read —
and tested — without the others.

## 2. Replace the flags with guard clauses and early returns

Much of `parse`'s length comes from `if opt and !arg` and its `else`. Handle the
special cases at the top and return — `return [nil, block, nil] if ...` — so the
rest of the method runs at one level of indentation with a single exit. Fewer
branches means fewer counted statements, and the normal path becomes the visible
one.

## 3. Extract Class when the pieces have a subject

If the statements fall into groups that share data — reading arguments, then
normalising them, then building the result — the method is a process asking to
be an object. Introduce a `CommandLine` or `OptionParser` Value Object that
holds `arg` and `argv` and answers one question per method; `parse` shrinks to a
call into it, and the class can be exercised in isolation.

## Suppression

- Method-level: put `# rubycritic:disable Reek/TooManyStatements` on the line
  above the method and `# rubycritic:enable Reek/TooManyStatements` on the
  line after it ends.
- Context-level: exclude the method by name in `.reek.yml` (`detectors` keys
  are the detector's Pascal-case name; each entry is a regex against the
  context's full name, matched literally when not one). The Example above is a
  top-level method, so its context is simply `parse`; the same method in a
  class would be excluded as `Klass#parse`:

```yaml
detectors:
  TooManyStatements:
    exclude:
      - parse
```

  Note that `initialize` is already excluded by the detector's default
  configuration.

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/TooManyStatements:
  Exclude:
    - "lib/cli/**/*.rb"
```

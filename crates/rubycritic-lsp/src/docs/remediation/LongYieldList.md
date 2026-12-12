# Fixing Long Yield List

Yielding five positional values forces every block to memorize an
argument order. The fixes below shrink that contract.

## 1. Yield a Single Object

Package the yielded values — a `YieldContext` struct, or a hash with
keywords — and yield one thing: `yield Result.new(foo, bar, baz, fling,
flung)`. Blocks destructure what they need (`|result| result.fling`),
and adding a value later breaks no caller.

## 2. Yield self

When the yielded data are really the host object's interface, yield the
object itself: `yield self`. The block sends messages (`report.foo`)
instead of receiving a tuple, which keeps the API discoverable and
extendable.

## 3. Split the Method

Many yield arguments often mean the block is asked to do several jobs at
once. Give each concern its own method with its own focused yield (or
its own collection of smaller yields), so no single block signature has
to carry everything.

## Suppression

- Method-level: put `# rubycritic:disable Reek/LongYieldList` on the
  line above the method and `# rubycritic:enable Reek/LongYieldList` on
  the line after it ends.
- Context-level: exclude the method by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex
  against the context's full name, matched literally when not one):

```yaml
detectors:
  LongYieldList:
    exclude:
      - Dummy#yields_a_lot
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/LongYieldList:
  Exclude:
    - "lib/dsl/**/*.rb"
```

# Fixing Long Parameter List

Five positional arguments like `foo, bar, baz, fling, flung` are a
structure pretending to be a list. The fixes below give it a shape.

## 1. Introduce a Parameter Object

Collect the arguments that travel together into one class — a `Report`
or `SearchCriteria` with the five as attributes — and change
`Dummy#long_list` to take it. Callers build the object once, order can
no longer be mixed up, and the object is the natural home for defaults
and validation.

## 2. Use Keyword Arguments with Defaults

For optional configuration, switch the signature to keywords:
`def long_list(foo:, bar:, baz: nil, ...)`. Call sites become
self-documenting, arguments can be omitted, and new ones can be added
without breaking existing callers.

## 3. Remove Redundant Parameters

Long lists often contain values derivable from the others: if `flung`
follows from `fling`, compute it inside the method (Replace Parameter
with Method). If the method needs everything only because it does
several jobs, split it — or move groups of parameters to the
collaborators that actually use them.

## Suppression

- Method-level: put `# rubycritic:disable Reek/LongParameterList` on the
  line above the method and `# rubycritic:enable Reek/LongParameterList`
  on the line after it ends.
- Context-level: exclude the method by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex
  against the context's full name, matched literally when not one):

```yaml
detectors:
  LongParameterList:
    exclude:
      - Dummy#long_list
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/LongParameterList:
  Exclude:
    - "app/services/**/*.rb"
```

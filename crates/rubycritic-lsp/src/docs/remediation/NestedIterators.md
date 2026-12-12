# Fixing Nested Iterators

Nesting a block inside a block hides how much the method is doing. Pull the
inner loop out until each block has one job.

## 1. Extract Method

Take the body of the inner block into a named method and call it from the outer
loop: `Duck#duck_names` keeps `%i!tick trick track!.each` and delegates to
`Duck#print_full_name(surname, last_name)`. The nesting is gone and the inner
loop, which is where the real work is, gets a name that says what it does.

## 2. Collapse the loops with Enumerable

When the inner loop only transforms or accumulates, fold the two iterations
into one pipeline: `full_names = %i!tick trick track!.flat_map { |surname| %i!duck!.map { |last_name| "#{surname} #{last_name}" } }`
becomes one level of nesting at the point of use, or `product` gives
`%i!tick trick track!.product(%i!duck!)` — a single `each` over pairs, with no
inner block to count.

## 3. Move the iteration onto the objects that own the data

If the outer loop walks one collection and the inner loop another because the
method needs the combination, that knowledge probably belongs to a class. Give
`Duck` a `FullName.new(surname: surname, last_name: last_name)` (a Value
Object) or a `DuckNames#each_full_name` that yields the pairs, and the caller
is left with one flat loop over a real concept.

## Suppression

- Method-level: put `# rubycritic:disable Reek/NestedIterators` on the line
  above the method and `# rubycritic:enable Reek/NestedIterators` on the line
  after it ends.
- Context-level: exclude the method by name in `.reek.yml` (`detectors` keys
  are the detector's Pascal-case name; each entry is a regex against the
  context's full name, matched literally when not one):

```yaml
detectors:
  NestedIterators:
    exclude:
      - Duck#duck_names
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/NestedIterators:
  Exclude:
    - "spec/**/*.rb"
```

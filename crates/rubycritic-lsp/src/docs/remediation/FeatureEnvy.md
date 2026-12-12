# Fixing Feature Envy

A method that works with its `item` far more than with `self` should live on
the class of its primary receiver. Techniques, in preference order:

## 1. Move Method

Move the whole method onto the receiver's class and let the caller send the
message there. `Warehouse#sale_price(item)` becomes `Item#sale_price` with a
`@vat` argument, and `Warehouse` calls `item.sale_price(@vat)`.

Move a fragment when only part of the method is envious: extract the
commands that work on the receiver into a new method, then move that method
onto its class.

## 2. Extract Class

When several methods of the host all envy the same receiver — or keep
reaching into its structure — collect that code into a new class whose
interface the receiver already understands.

## 3. Reduce the chatter

If moving the code would break the design (the knowledge genuinely belongs
to the host), pass the result instead of asking for its parts: give
`Warehouse#sale_price` a `Sale` (price minus rebate) rather than an `Item`,
so the method stops dissecting its argument.

## Suppression

- Method-level: put `# rubycritic:disable Reek/FeatureEnvy` on the line
  above the method and `# rubycritic:enable Reek/FeatureEnvy` on the line
  after it ends.
- Context-level: exclude the method by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex against
  the context's full name, matched literally when not one):

```yaml
detectors:
  FeatureEnvy:
    exclude:
      - Warehouse#sale_price
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/FeatureEnvy:
  Exclude:
    - "app/serializers/**/*.rb"
```

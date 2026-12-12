Feature Envy describes a method that references another object — usually a
single parameter or local variable — more often than it references itself.
The method "belongs" to that other class: it is hard to find there, and it
couples the host class to the object it manipulates, which lessens the
cohesion of the host.

## Example

Running Reek on:

```ruby
class Warehouse
  def sale_price(item)
    (item.price - item.rebate) * @vat
  end
end
```

reports `Warehouse#sale_price refers to item more than self (FeatureEnvy)`,
because the fragment `(item.price - item.rebate)` belongs to `Item`, not to
`Warehouse`.

## Semantics

A method is envious when it sends more messages to some other object than
to `self`. A method with no references to `self` at all is reported as
[Utility Function](https://github.com/troessner/reek/blob/v6.5.0/docs/Utility-Function.md)
instead, not as Feature Envy.

Reek cannot always tell a method's real receiver apart (for example, calls
made inside a hash of lambdas), so check the report against the code before
refactoring.

## Configuration

Feature Envy supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md).

A Utility Function is an instance method that has no dependency on the
state of the instance: it never touches an instance variable, never
references `self`, and never calls another method of its class. It is a
plain function parked inside a class, which makes the class less cohesive
and hides where the behavior really belongs.

## Example

Given

```ruby
class UtilityFunction
  def showcase(argument)
    argument.to_s + argument.to_i
  end
end
```

Reek reports `UtilityFunction#showcase doesn't depend on instance state
(UtilityFunction)` — `showcase` only sends messages to `argument`, never to
its own object.

## Semantics

A method is reported when all of the following hold:

* it is a non-empty instance method (singleton methods like `def self.x`
  and module functions are never reported)
* it has no reference to `self` — no instance variables, no explicit
  `self`, and no calls to the class's own methods
* it sends at least one message (a body that calls nothing at all is not
  reported)

Utility Function is the zero-reference-to-self case of
[Feature Envy](https://github.com/troessner/reek/blob/v6.5.0/docs/Feature-Envy.md):
Feature Envy fires only when there are some references to `self` and another
object gets more; Utility Function fires when there are none at all. The
warning is reported on the method's `def` line.

## Configuration

Utility Function supports the
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md),
plus:

| Option                | Value   | Effect                                                              |
| --------------------- | ------- | ------------------------------------------------------------------- |
| `public_methods_only` | Boolean | Ignore non-public (private and protected) methods, report only public ones |

A sample configuration:

```yaml
---
detectors:
  UtilityFunction:
    public_methods_only: true
```

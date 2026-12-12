Class variables (`@@count`) are shared mutable state attached to a class
and its descendants. They form part of the global runtime state, so one
part of the system can accidentally depend on another: changing
something over here breaks something over there, and tests must set up
(and tear down) all of that global context.

## Example

Given

```ruby
class Dummy
  @@class_variable = :whatever
end
```

Reek emits `Dummy declares the class variable @@class_variable (ClassVariable)`.

## Semantics

Any class or module that declares or references a `@@variable` is
reported. The check is purely syntactic — it does not try to judge
whether the sharing is benign — because even a well-behaved class
variable can be reopened by a subclass, which is where most of the
surprise comes from.

## Configuration

Class Variable supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md).

A method that reads an instance variable the class never initializes
assumes that somebody else — a superclass, a Rails callback, an outside
object — has set it. That assumption breaks encapsulation: the reader
silently depends on code far away, and gets `nil` when that code doesn't
run.

## Example

Given

```ruby
class Dummy
  def test
    @ivar
  end
end
```

Reek reports `Dummy assumes too much for instance variable @ivar (InstanceVariableAssumption)`.

## Semantics

Every instance variable a class reads must either be set in the
constructor, or be accessed through a method with lazy initialization /
memoization (`@ivar ||= ...`). Anything else is reported — including
variables set in a superclass's `initialize` but read directly in a
subclass, because the detector cannot see across the hierarchy.

Rails-style initialization in callbacks is also reported: an `ivar` set
in `after_initialize` rather than in `initialize` triggers this smell,
since Reek cannot reliably detect the Rails context. For
ActiveRecord-heavy code, turning the detector off for the models
directory is the pragmatic option.

## Configuration

Instance Variable Assumption supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md).

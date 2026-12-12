Manual Dispatch is code that asks an object whether it responds to a
method before calling it — a manual `respond_to?` check standing in for
polymorphism. It is a type of
[Simulated Polymorphism](https://github.com/troessner/reek/blob/v6.5.0/docs/Simulated-Polymorphism.md):
the type test replaces dispatch, and the resulting code is harder to
reason about, debug, and refactor.

## Example

Given

```ruby
class MyManualDispatcher
  attr_reader :foo

  def initialize(foo)
    @foo = foo
  end

  def call
    foo.bar if foo.respond_to?(:bar)
  end
end
```

Reek emits `MyManualDispatcher manually dispatches method call (ManualDispatch)`
on the line containing the guarded send.

## Semantics

The detector reports a method that calls `respond_to?` on a receiver
and then sends the probed message to it. Nothing about duck typing in
general is wrong — sending `bar` without asking is fine; what Reek
flags is the guard, because it means the collaborator's contract is
unclear and the caller compensates with a conditional.

## Configuration

Manual Dispatch offers the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md).

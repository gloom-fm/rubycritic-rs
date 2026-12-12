A module is normally a mixin, so its `initialize` runs — or does not run — in
an order the host class decides, with arguments the includer cannot know.
Module Initialize reports any module that defines an `initialize` method,
because that method's meaning depends on who includes the module.

## Example

Given

```ruby
class A
  def initialize(a)
    @a = a
  end
end

module Foo
  def initialize(foo)
    @foo = foo
  end
end

class B < A
  include Foo

  def initialize(b)
    super('bar')
    @b = b
  end
end
```

Reek emits `Foo has initialize method (ModuleInitialize)` for the module. The
code is also broken on purpose: `B`'s `super('bar')` reaches `Foo#initialize`,
not `A#initialize`, so `@a` is never set.

## Semantics

The smell is a module-level one: it is reported once, on the module's own
line, when the module defines an instance method named `initialize`. Classes
are never reported — a class's `initialize` is the constructor it is supposed
to be — and neither is a module's `class << self` body, whose methods are
singleton methods rather than the state a host picks up by including it.

## Configuration

Module Initialize supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md).

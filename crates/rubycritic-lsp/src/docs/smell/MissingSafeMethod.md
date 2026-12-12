A bang method — one whose name ends with `!` — is Ruby's convention for the
dangerous twin of a method that differs only by that mark: `gsub!` is the
dangerous `gsub`, `flatten!` the dangerous `flatten`. The `!` carries no
meaning of its own, only a promise that a safer sibling exists. Missing Safe
Method reports a bang method whose safe counterpart is missing.

## Example

Given

```ruby
class C
  def foo; end
  def foo!; end
  def bar!; end
end
```

Reek reports `C has missing safe method 'bar!' (MissingSafeMethod)` for
`bar!`, and says nothing about `foo!`, which has `foo` as its safe twin.

## Semantics

Only methods whose names end with `!` are candidates, and one is reported
when the class defines no method under the same name minus the bang. The
smell was formerly known as Prima Donna Method.

Reek reports this smell in a class context and never in a module context, so
that a mixin may legitimately supply the dangerous version of a method its
hosts inherit:

```ruby
class Parent
  def foo; end
end

module Dangerous
  def foo!; end
end

class Son < Parent
  include Dangerous
end

class Daughter < Parent
end
```

Here `Dangerous#foo!` is not reported: the safe `foo` does exist, in `Parent`,
and in any case a module is never checked.

## Configuration

Missing Safe Method supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md).
`exclude` does double duty here: an entry naming the class writes the whole
class off, and an entry naming a bang method — `bar!` — skips that method
alone.

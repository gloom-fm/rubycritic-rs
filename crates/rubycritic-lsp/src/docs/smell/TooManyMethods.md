Too Many Methods is a class that defines a large number of them. It is a case
of
[Large Class](https://github.com/troessner/reek/blob/v6.5.0/docs/Large-Class.md): a wide published surface is a
sign the class answers for more than one job, and callers cannot tell which
parts of it belong together.

## Example

Given this configuration

```yaml
TooManyMethods:
  max_methods: 3
```

and this code

```ruby
class Smelly
  def one; end
  def two; end
  def three; end
  def four; end
end
```

Reek emits `Smelly has at least 4 methods (TooManyMethods)` against line 1.

## Semantics

Everything the class defines counts: instance methods and class methods alike,
however they are written. The class below reaches the same warning as the one
above, because its two singleton methods are no different to the detector:

```ruby
class Smelly
  class << self
    def one; end
    def two; end
  end

  def three; end
  def four; end
end
```

Private methods are included in the count. The warning is a class-level one:
reported once, on the class's line.

## Configuration

Too Many Methods supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md),
plus:

| Option | Effect |
| --- | --- |
| `max_methods` | The number of methods a class may define. Defaults to 15. |

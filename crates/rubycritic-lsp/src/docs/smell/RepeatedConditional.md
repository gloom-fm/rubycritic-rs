A Repeated Conditional is the same test made over and over in one class, each
time taking a different branch. The class is simulating polymorphism by hand:
it asks the same question in method after method instead of letting the value
answer for itself. This is a case of
[Simulated Polymorphism](https://github.com/troessner/reek/blob/v6.5.0/docs/Simulated-Polymorphism.md).

## Example

Given

```ruby
class RepeatedConditionals
  attr_accessor :switch

  def repeat_1
    puts "Repeat 1!" if switch
  end

  def repeat_2
    puts "Repeat 2!" if switch
  end

  def repeat_3
    puts "Repeat 3!" if switch
  end
end
```

Reek emits `RepeatedConditionals tests switch at least 3 times
(RepeatedConditional)`, pointing at lines 5, 9, and 13. The warning names
every line the condition is tested on, so the smell is only silenced when all
of them are covered.

## Semantics

The detector walks a class and counts, per class, the conditions of its `if`
and `case` statements. Conditions that are the same expression count together;
a group larger than `max_ifs` produces one warning for the class listing all
of their lines. Tests of `block_given?` are always ignored.

Getting this warning usually means an abstraction is missing: the class holds
two behaviours where the design wants two objects.

## Configuration

Repeated Conditional supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md),
plus:

| Option | Effect |
| --- | --- |
| `max_ifs` | How many times the same condition may be tested in one class before a warning is raised. Defaults to 2. |

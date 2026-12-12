A Nil Check is a type check. Failures of Nil Check violate the
["tell, don't ask"](https://robots.thoughtbot.com/tell-dont-ask) principle.
Type checks like this often mask bigger problems in the source code, such
as not using OOP and polymorphism when you should.

The Nil Check code smell is a case of
[Simulated Polymorphism](https://github.com/troessner/reek/blob/v6.5.0/docs/Simulated-Polymorphism.md).

## Example

Given

```ruby
class Klass
  def nil_checker(argument)
    if argument.nil?
      puts "argument is nil!"
    end
  end
end
```

Reek emits `Klass#nil_checker performs a nil-check (NilCheck)`.

## Semantics

Nil Check reports use of:

* the `.nil?` method
* the `==` and `===` operators when checking against `nil`
* case statements that use syntax like `when nil`

It allows use of the safe navigation operator, like `foo&.bar`.

## Configuration

Nil Check offers the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md).

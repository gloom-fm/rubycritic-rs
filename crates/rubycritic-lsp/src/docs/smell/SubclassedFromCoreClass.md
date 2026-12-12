Subclassing From a Core Class means inheriting a class's behaviour from `Array`,
`Hash`, or `String`. Those classes are wired up to return instances of
themselves, so the subclass leaks: methods you never wrote hand back plain
`Array` or `String` objects, and Ruby sometimes ignores your overrides
altogether. That makes the code surprising and painful to debug.

## Example

Given

```ruby
class Ary < Array
end

class Str < String
end
```

Reek reports `Ary inherits from core class 'Array' (SubclassedFromCoreClass)`
and `Str inherits from core class 'String' (SubclassedFromCoreClass)`.

The leak is easy to see once you try to use such a class:

```ruby
List = Class.new(Array)

l = List.new
l << 1
l << 2
puts l.reverse.class # => Array, not List
```

and, worse for strings, Ruby interpolates the value directly rather than
calling `to_s`, so `MyString#to_s` is skipped inside `"#{s}"`.

## Semantics

A class is reported when its superclass is named exactly one of `Array`,
`Hash`, or `String`. The check also covers classes built with `Class.new`, as
in `List = Class.new(Array)`, whose warning is reported against the constant
assignment. Naming another ancestor — your own base class, `Object`, a
`Struct` — is not reported, and neither is a class that merely holds an array
in an instance variable.

## Configuration

Subclassed From Core Class supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md).

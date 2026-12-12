A Nested Iterator is an iterator inside an iterator: a block that itself
contains a block. Each level of nesting adds a dimension of state the reader
has to hold, so the method's intent gets harder to see. The smell reports a
method whose blocks are nested deeper than the configured maximum.

## Example

Given

```ruby
class Duck
  class << self
    def duck_names
      %i!tick trick track!.each do |surname|
        %i!duck!.each do |last_name|
          puts "full name is #{surname} #{last_name}"
        end
      end
    end
  end
end
```

Reek reports `Duck#duck_names contains iterators nested 2 deep
(NestedIterators)`.

## Semantics

A method is reported once per offending depth, and every line where an
iterator reaches that depth is attached to the single warning.

Not every block counts as a level:

* A block that takes no arguments is not an iterator. So `before do ... end`
  around an `item.each do |part| ... end` nests only one deep, and does not
  smell at the default maximum.
* Calls matching the `ignore_iterators` patterns do not add a level either;
  `Object#tap` is ignored out of the box, and `Tempfile.create` is as well.

The count runs over the whole body of each method, singleton methods included:
`duck_names` above is checked even though it is defined inside `class << self`,
and reported under the name `Duck#duck_names`.

## Configuration

Nested Iterators supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md),
plus:

| Option | Effect |
| --- | --- |
| `max_allowed_nesting` | The deepest nesting still accepted. Defaults to 1. |
| `ignore_iterators` | Iterator names (patterns) excluded from the count, as `tap` and `Tempfile.create` are by default. |

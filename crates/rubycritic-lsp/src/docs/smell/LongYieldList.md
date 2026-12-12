A Long Yield List is a method that yields many arguments to the block it
is given. It is a special case of
[Long Parameter List](https://github.com/troessner/reek/blob/v6.5.0/docs/Long-Parameter-List.md):
every block attached to the method must remember the same positional
contract, which is even harder to change than a normal argument list.

## Example

Given

```ruby
class Dummy
  def yields_a_lot(foo,bar,baz,fling,flung)
    yield foo,bar,baz,fling,flung
  end
end
```

Reek reports `Dummy#yields_a_lot yields 5 parameters (LongYieldList)`.

## Semantics

The detector counts the values a method yields to its block and reports
more than `max_params` of them (3 by default). A common solution, as
with a long parameter list, is the introduction of parameter objects —
yielding one well-named value instead of a positional tuple.

## Configuration

Long Yield List supports the basic smell options (see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md)), plus:

- `max_params` — the maximum number of parameters a method may yield to
  its block before a warning is issued. Defaults to 3.

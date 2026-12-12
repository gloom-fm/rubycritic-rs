A Long Parameter List is a method (or block) that takes many arguments.
Each extra parameter makes the method harder to call correctly — order
mistakes pass silently, every caller must know the whole list, and
adding one more argument touches every call site.

## Example

Given

```ruby
class Dummy
  def long_list(foo,bar,baz,fling,flung)
    puts foo,bar,baz,fling,flung
  end
end
```

Reek reports `Dummy#long_list has 5 parameters (LongParameterList)`.

## Semantics

Long Parameter List reports any method or block with more parameters
than `max_params` (3 by default). A common solution is the introduction
of parameter objects — see also
[Data Clump](https://github.com/troessner/reek/blob/v6.5.0/docs/Data-Clump.md),
which flags the same missing abstraction from the class's point of view.

## Configuration

Long Parameter List supports the basic smell options (see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md)), plus:

- `max_params` — the maximum number of parameters allowed in a method or
  block before a warning is issued. Defaults to 3.
- `overrides` — per-method limits; this port allows `initialize` up to 5
  parameters by default, since constructors often wire up collaborators.

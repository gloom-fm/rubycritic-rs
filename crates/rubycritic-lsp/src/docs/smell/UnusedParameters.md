An Unused Parameter is a method parameter that the method never uses. Dead
weight in the signature: callers must pass a value nobody reads, and every
reader wonders whether the omission is a bug.

## Example

Given

```ruby
class Klass
  def unused_parameters(x,y,z)
    puts x,y # but not z
  end
end
```

Reek emits `Klass#unused_parameters has unused parameter 'z'` for line 2 —
`x` and `y` are used by `puts`, `z` never is.

## Semantics

The detector compares each method's declared parameters with its body. A
parameter counts as used when the body reads it (a variable reference of
that name, such as passing it to another method) or assigns to it.

It stays quiet about:

* parameters whose name starts with `_`, the convention for "required by
  the signature, deliberately unused"
* anonymous splats (`*`, `**`, argument forwarding) — they cannot be
  unused, since they have no name
* `&block` parameters, which are not checked at all
* every parameter of a method that calls bare `super`: the arguments are
  passed on implicitly, so the detector does not report them

Each unused parameter gets its own warning, reported on the method's
definition line.

## Configuration

Unused Parameters offers the
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md);
it has no options of its own.

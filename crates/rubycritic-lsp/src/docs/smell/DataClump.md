A Data Clump occurs when the same small group of parameters keeps
appearing together in a class's method signatures. The repetition means
those parameters really describe one concept that has no name of its
own, so duplicate handling code spreads around it and an abstraction
goes missing.

## Example

Given

```ruby
class Dummy
  def x(y1,y2); end
  def y(y1,y2); end
  def z(y1,y2); end
end
```

Reek emits `Dummy takes parameters [y1, y2] to 3 methods (DataClump)`.

## Semantics

Reek looks for a group of two or more parameters with the same names
that are expected by three or more methods of a class or module. The
check is by parameter name, so a rename can hide a clump; related
smells like
[Long Parameter List](https://github.com/troessner/reek/blob/v6.5.0/docs/Long-Parameter-List.md)
point at the same missing abstraction.

## Configuration

Data Clump supports the basic smell options (see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md)), plus:

- `max_copies` — the number of methods permitted to take the same group
  of parameters before it is reported. Defaults to 2.
- `min_clump_size` — the smallest group of parameters that can be
  reported as a clump. Defaults to 2.

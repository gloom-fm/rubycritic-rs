A Control Parameter is a method parameter (or block parameter) whose
value decides which branch the method executes. It is a case of Control
Couple: the caller reaches into the callee's flow of control, so the two
methods are tied together by a dependency that has nothing to do with
the data they actually exchange.

## Example

The `quoted` parameter below is a control parameter — it exists only to
steer the conditional:

```ruby
def write(quoted)
  if quoted
    write_quoted @value
  else
    write_unquoted @value
  end
end
```

Reek reports `Object#write is controlled by argument quoted (ControlParameter)`.

## Semantics

Reek warns when a method parameter or block parameter is the tested
value in a conditional statement (`if`, `unless`, `case`, or a
comparison) inside the method. Parameters that are merely passed along
or used as data are not reported; the smell is about control flow that
the caller dictates.

A boolean flag that defaults to `true` or `false` is reported twice —
here, and as
[Boolean Parameter](https://github.com/troessner/reek/blob/v6.5.0/docs/Boolean-Parameter.md).

## Configuration

Control Parameter supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md).

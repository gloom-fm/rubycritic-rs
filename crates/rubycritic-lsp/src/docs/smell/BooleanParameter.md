A Boolean Parameter is a method parameter defaulted to `true` or `false`
that lets the caller decide which execution path the method takes. It is
a case of Control Couple: the caller and callee share a dependency that
is not really necessary, which lowers the cohesion of both.

## Example

Given

```ruby
class Dummy
  def hit_the_switch(switch = true)
    if switch
      puts 'Hitting the switch'
      # do other things...
    else
      puts 'Not hitting the switch'
      # do other things...
    end
  end
end
```

Reek emits two warnings for the same method:
`Dummy#hit_the_switch has boolean parameter 'switch' (BooleanParameter)`
and `Dummy#hit_the_switch is controlled by argument switch (ControlParameter)`.

## Semantics

Reek can only detect a Boolean Parameter when the parameter has a
default initializer of `true` or `false`, as in the example above; a
required parameter that happens to receive booleans is not reported.
The smell is usually reported together with
[Control Parameter](https://github.com/troessner/reek/blob/v6.5.0/docs/Control-Parameter.md),
since the flag is what the method branches on.

## Configuration

Boolean Parameter supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md).

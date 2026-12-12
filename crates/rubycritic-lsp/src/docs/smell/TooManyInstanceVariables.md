Too Many Instance Variables is a class that carries a large number of them.
It is a case of
[Large Class](https://github.com/troessner/reek/blob/v6.5.0/docs/Large-Class.md): the variables are state that no
single method uses in full, which is the signature of several responsibilities
crowded into one object.

## Example

Given this configuration

```yaml
TooManyInstanceVariables:
  max_instance_variables: 3
```

and this code

```ruby
class Smelly
  def initialize
    @arg_1 = :dummy
    @arg_2 = :dummy
    @arg_3 = :dummy
    @arg_4 = :dummy
  end
end
```

Reek emits `Smelly has at least 4 instance variables
(TooManyInstanceVariables)` against line 1.

## Semantics

Only classes are checked, and only the instance variables the code assigns
explicitly. `attr_accessor :name` and similar class macros create no visible
assignment, so they are disregarded; likewise a variable that is only read, or
one assigned through `||=`, is not counted. Repeated assignment to the same
variable counts once. The warning is reported on the class line, so a disable
comment covering that one line is enough to drop it.

## Configuration

Too Many Instance Variables supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md),
plus:

| Option | Effect |
| --- | --- |
| `max_instance_variables` | The number of instance variables a class may assign. Defaults to 4. |

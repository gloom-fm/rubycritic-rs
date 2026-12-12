Too Many Statements reports a method whose body is long. Length here is not
lines of source but statements to read: each one is a step the caller of the
method has to keep in mind, and a method with many of them is doing several
things at once.

## Example

```ruby
def parse(arg, argv, &error)
  if !(val = arg) and (argv.empty? or /\A-/ =~ (val = argv[0]))
    return nil, block, nil                                         # +1
  end
  opt = (val = parse_arg(val, &error))[1]                          # +2
  val = conv_arg(*val)                                             # +3
  if opt and !arg
    argv.shift                                                     # +4
  else
    val[0] = nil                                                   # +5
  end
  val                                                              # +6
end
```

The body counts six statements, one more than the default maximum, so Reek
reports `parse has approx 6 statements (TooManyStatements)` against it.

## Semantics

Reek counts +1 for every simple statement in the method, and +1 for every
statement inside a control structure (`if`, `else`, `case`, `when`, `for`,
`while`, `until`, `begin`, `rescue`) — the control structure itself is free.
The structure is therefore measured by what happens inside it, not by how many
lines the source occupies, and a method written in one long expression counts
fewer statements than the same logic broken into steps.

Methods named `initialize` are excluded from the check by default: a
constructor may be as long as its dependencies require.

## Configuration

Too Many Statements supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md),
plus:

| Option | Effect |
| --- | --- |
| `max_statements` | The number of statements a method may hold. Defaults to 5. |

Its default configuration, which is where the `initialize` exemption comes
from:

```yaml
TooManyStatements:
  enabled: true
  exclude:
    - initialize
  max_statements: 5
```

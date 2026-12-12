An Uncommunicative Variable Name is a variable name that does not
communicate its intent well enough: a single character, a name ending in a
number, or a camelCase name. Like its sibling
[Uncommunicative Parameter Name](https://github.com/troessner/reek/blob/v6.5.0/docs/Uncommunicative-Parameter-Name.md),
this smell is a case of an uncommunicative name.

## Example

Given this configuration:

```yaml
---
UncommunicativeVariableName:
  accept:
    - x
    - var1
  reject:
    - helper
    - foobar
```

and a source file like this:

```ruby
def omg
  x = 5 # Should not be reported
  var1 = true # Should not be reported
  helper = 42 # Should be reported
  foobar = false # Should be reported
end
```

Reek reports two warnings: `omg has the variable name 'helper'` on line 4
and `omg has the variable name 'foobar'` on line 5. Without the `accept`
list, `x` and `var1` would be reported too — `x` is a single character and
`var1` ends with a number; the configuration merely whitelists them and
adds `helper` and `foobar` to the rejected names.

## Semantics

The detector collects the variables introduced in a class, module, or
method: local variables assigned in that scope (without descending into
nested classes, modules, or methods), the parameters of any blocks it
contains, and — in a class or module — the instance variables assigned
anywhere inside it. Before matching, leading `@`, `*`, and `&` are stripped
from the name.

A name is rejected when it matches one of the `reject` patterns and none of
the `accept` patterns. Out of the box the `reject` patterns are
single-character names (`/^.$/`), names ending with a number (`/[0-9]$/`),
and names containing an uppercase letter (`/[A-Z]/`, i.e. camelCase names).
The default `accept` list contains `_`, so the throwaway name `_` is
allowed even though it is a single character, and underscore-prefixed
names like `_foo` pass unmatched. Each offending name produces one
warning, reported on the lines where the name appears.

## Configuration

Uncommunicative Variable Name supports the
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md),
plus two options of its own:

* `reject` — the patterns used to spot bad names (defaults as above)
* `accept` — names to never report, even when they match `reject`

Both take strings, and each string is converted to a regex, so `foobar`
becomes `/foobar/` — it matches any name *containing* that text. To match
exactly, wrap a regex in forward slashes: `"/^foo$/"` rejects `foo` but not
`foobar`.

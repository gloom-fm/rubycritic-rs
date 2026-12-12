An Uncommunicative Parameter Name is a parameter name that does not
communicate its intent well enough: a single character, a name ending in a
number, or a camelCase name. Like its sibling
[Uncommunicative Variable Name](https://github.com/troessner/reek/blob/v6.5.0/docs/Uncommunicative-Variable-Name.md),
this smell is a case of an uncommunicative name.

## Example

Given this configuration:

```yaml
---
UncommunicativeParameterName:
  accept:
    - x
    - arg1
  reject:
    - foobar
```

and a source file like this:

```ruby
def omg(x); x; end # Should not be reported
def omg(arg1); arg1; end # Should not be reported
def omg(foobar); foobar; end # Should be reported
```

Reek reports one warning, on line 3: `omg has the parameter name 'foobar'`.
Without the `accept` list, `x` and `arg1` would be reported too — `x` is a
single character and `arg1` ends with a number; the configuration merely
whitelists them and adds `foobar` to the rejected names.

## Semantics

The detector checks the declared parameters of instance and class methods.
A name is rejected when it matches one of the `reject` patterns and none of
the `accept` patterns. Out of the box the `reject` patterns are:

* single-character names (`/^.$/`, which also catches a lone `_`)
* names ending with a number (`/[0-9]$/`)
* names containing an uppercase letter (`/[A-Z]/`, i.e. camelCase names)
* names starting with an underscore (`/^_/`)

An underscore-prefixed name is the Ruby convention for "this parameter is
deliberately unused", so the detector lets it go when the method really
never uses it — `_foo` that is used in the body is still reported. A
parameter counts as used when the method reads it or assigns to it. Each
offending parameter gets its own warning, reported on the method's line.

## Configuration

Uncommunicative Parameter Name supports the
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md),
plus two options of its own:

* `reject` — the patterns used to spot bad names (defaults as above)
* `accept` — names to never report, even when they match `reject`

Both take strings, and each string is converted to a regex, so `foobar`
becomes `/foobar/` — it matches any name *containing* that text. To match
exactly, wrap a regex in forward slashes: `"/^foo$/"` rejects `foo` but not
`foobar`.

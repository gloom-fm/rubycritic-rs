Too Many Constants is a class or module that defines a large number of
constants. It is a case of
[Large Class](https://github.com/troessner/reek/blob/v6.5.0/docs/Large-Class.md): the constants are usually
scores, states, or configuration lists that have outgrown the class they sit
in and want a namespace of their own.

## Example

Given this configuration

```yaml
TooManyConstants:
  max_constants: 3
```

and this code

```ruby
class Smelly
  CONST_1 = :dummy
  CONST_2 = :dummy
  CONST_3 = :dummy
  CONST_4 = :dummy
end
```

Reek emits `Smelly has 4 constants (TooManyConstants)` against line 1.

## Semantics

Both classes and modules are checked. The count is of constant assignments
directly in the body, so `CONST_1 = :dummy` counts and a nested `class
Nested` or `module Nested` does not — defining child classes and modules is
not, by itself, a smell. The warning is reported once, on the line of the
class or module, and its single reported line is what a disable comment has to
cover.

## Configuration

Too Many Constants supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md),
plus:

| Option | Effect |
| --- | --- |
| `max_constants` | The number of constants a class or module may define. Defaults to 5. |

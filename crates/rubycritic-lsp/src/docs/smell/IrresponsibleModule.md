Classes and modules are the units of reuse and release, so each one
should carry a brief comment outlining its responsibilities. A class or
module without such a comment is irresponsible: readers cannot tell what
it is for without reading its body, and the codebase loses its map.

## Example

Given

```ruby
class Dummy
  # Do things...
end
```

Reek emits `Dummy has no descriptive comment (IrresponsibleModule)`.

Adding an explaining comment fixes it:

```ruby
# The Dummy class is responsible for ...
class Dummy
  # Do things...
end
```

## Semantics

The detector checks every class and module, including those created
through `Struct.new` and `Class.new` and assigned directly to a
constant. A comment above the `class`/`module` keyword satisfies it.
Inline comments inside the body do not count as a description of the
container itself.

## Configuration

Irresponsible Module supports only the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md).

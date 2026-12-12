A class that publishes a public setter for an instance variable invites
its clients to become intimate with its inner workings — in particular
with its representation of state. Clients then depend on how the value is
stored rather than on what the class does.

## Example

Given

```ruby
class Klass
  attr_accessor :dummy
end
```

Reek emits `Klass#dummy is a writable attribute (Attribute)`.

## Semantics

The detector reports every public `attr_writer`, `attr_accessor`, and
`attr` whose writable flag is `true`. Read-only attributes are not
flagged — getters expose state to a lesser degree, and Reek does not
warn about them — and neither are writers defined with `private` or
`protected` visibility.

## Configuration

Attribute supports only the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md).

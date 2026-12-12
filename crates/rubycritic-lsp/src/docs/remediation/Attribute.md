# Fixing Attribute

A public writer hands ownership of the object's state to its callers.
The fixes below return that state to the class that owns it.

## 1. Initialize at Construction

If the value is set once, drop the writer entirely and pass it through
the constructor: `Klass.new(dummy)` with `attr_reader :dummy`. Clients
read the state but never mutate it from outside.

## 2. Replace the Setter with an Intent-Revealing Method

When clients really do change the state, a bare `dummy=` says nothing
about what the change means. Give the transition a name — `activate!`,
`mark_as_paid`, `assign_reviewer(user)` — and let the method update
`@dummy` (and anything else that must change with it) internally.

## 3. Reduce Visibility

If only the class itself or its subclasses need to write, make the
writer non-public: `protected attr_accessor :dummy` or a private
`attr_writer`. Reek only reports public writable attributes.

## Suppression

- Declaration level: put `# rubycritic:disable Reek/Attribute` on the
  line above the `attr_accessor` (or other attribute declaration) and
  `# rubycritic:enable Reek/Attribute` on the line after it.
- Context-level: exclude the attribute by name in `.reek.yml`
  (`detectors` keys are the detector's Pascal-case name; each entry is a
  regex against the context's full name, matched literally when not one):

```yaml
detectors:
  Attribute:
    exclude:
      - Klass#dummy
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/Attribute:
  Exclude:
    - "app/models/concerns/**/*.rb"
```

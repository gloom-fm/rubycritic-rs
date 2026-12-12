# Fixing Subclassed From Core Class

You wanted extra behaviour, not `Array`'s whole contract. Wrap the core object
instead of inheriting it, and expose only what you mean to.

## 1. Use the core class internally and delegate

Replace `class Ary < Array` with a class that owns an array and forwards the
messages it actually supports. `Forwardable` makes the forwarding explicit:
`extend Forwardable` and `def_delegators :@list, :<<, :length` plus anything
else callers send. `List#reverse` then returns `List.new(@list.reverse)`, so
the object keeps its own class, which is exactly the guarantee
`Class.new(Array).new.reverse` cannot give.

## 2. Introduce a Value Object

If the subclass was standing in for a domain concept — a `MyString` that is
really an email address or a slug — model it as a Value Object holding the
string: `Email#to_s`, `Email#eql?`, `Email#hash`, and the validations the
concept needs. Callers get a name that says what the data means, and the
built-in class becomes an implementation detail behind it.

## 3. Keep the collection private and hand back what you built

When the wrapper still needs to be enumerable, make its own methods return the
wrapper's type and never leak the raw `Array` or `Hash`: have `Ary#each` walk
`@list`, add `include Enumerable`, and build new instances from results
(`Ary.new(@list.select(&block))`). The core class stops being part of the
public shape, so its self-returning methods stop surprising anyone.

## Suppression

- Class-level: this is a class-level smell, so put
  `# rubycritic:disable Reek/SubclassedFromCoreClass` on the line above
  `class Ary < Array` and `# rubycritic:enable Reek/SubclassedFromCoreClass`
  on the line after the class's `end`. The smell drops only when every line
  it reports is covered this way.
- Context-level: exclude the class by name in `.reek.yml` (`detectors` keys
  are the detector's Pascal-case name; each entry is a regex against the
  context's full name, matched literally when not one):

```yaml
detectors:
  SubclassedFromCoreClass:
    exclude:
      - Ary
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/SubclassedFromCoreClass:
  Exclude:
    - "lib/compat/**/*.rb"
```

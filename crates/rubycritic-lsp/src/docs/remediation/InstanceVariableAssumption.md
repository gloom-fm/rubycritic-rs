# Fixing Instance Variable Assumption

Reading `@ivar` without owning its initialization couples the class to
invisible setup elsewhere. The fixes below make the variable's origin
explicit.

## 1. Initialize in the Constructor

The straightforward fix for `Dummy#test`: give the class an
`initialize` that sets `@ivar`, so every instance starts in a known
state:

```ruby
class Dummy
  def initialize(ivar)
    @ivar = ivar
  end

  def test
    @ivar
  end
end
```

## 2. Self-Encapsulate with a Memoizing Reader

When the value is computed or optional, access it through a method that
initializes lazily — `bar ||= :foo` — and read via the method, not the
variable (`foo?` calls `bar`, `bar` memoizes `@bar`). The detector
allows this form, and callers no longer care where the value comes from.

## 3. Expose an Attribute Across the Hierarchy

A subclass reading an instance variable set by its parent's
`initialize` (using `@omg` in `Child#foo`) is a smell because it reaches
into the parent's storage. Add `attr_reader :omg` on `Parent` — public,
or under `private` if it should stay internal — and have `Child#foo`
call `omg`. The parent now controls its own representation.

## Suppression

- Class-level: put `# rubycritic:disable Reek/InstanceVariableAssumption`
  on the line above the class and
  `# rubycritic:enable Reek/InstanceVariableAssumption` on the line
  after it ends.
- Context-level: exclude the class by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex
  against the context's full name, matched literally when not one):

```yaml
detectors:
  InstanceVariableAssumption:
    exclude:
      - Dummy
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts) — the
  recommended escape hatch for callback-initialized models:

```yml
Reek/InstanceVariableAssumption:
  Exclude:
    - "app/models/**/*.rb"
```

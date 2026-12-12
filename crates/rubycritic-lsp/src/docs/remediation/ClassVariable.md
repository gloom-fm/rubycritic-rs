# Fixing Class Variable

Class variables leak state into the global runtime and into every
subclass. The fixes below narrow that scope.

## 1. Replace with a Class-Instance Variable

The direct mitigation, suggested in most write-ups on the topic, is to
use a class-level instance variable instead, which each class in the
hierarchy owns separately:

```ruby
class Dummy
  @class_variable = :whatever
end
```

Expose it through `class << self` accessors so subclasses get their own
copy rather than sharing `Dummy`'s.

## 2. Move State to Instances

If the value really describes objects rather than the class itself, keep
it in instance variables and pass the objects around. When a class-level
counter or registry is needed, put it in one obvious owner — an explicit
`Registry` singleton injected where used — so the dependency is visible
in constructors instead of hidden in global state.

## 3. Use a Constant or Configuration

When the "variable" never changes (thresholds, fixed paths, lookup
tables), make it a constant: `DEFAULT_LIMIT = 100`. If it varies per
deployment, move it into a configuration object passed in, which tests
can replace without touching global state.

## Suppression

- Class-level: put `# rubycritic:disable Reek/ClassVariable` on the line
  above the class (or module) and `# rubycritic:enable Reek/ClassVariable`
  on the line after it ends.
- Context-level: exclude the class by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex
  against the context's full name, matched literally when not one):

```yaml
detectors:
  ClassVariable:
    exclude:
      - Dummy
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/ClassVariable:
  Exclude:
    - "lib/legacy/**/*.rb"
```

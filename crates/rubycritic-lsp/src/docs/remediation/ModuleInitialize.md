# Fixing Module Initialize

A module cannot know where it will be inserted in the ancestor chain, so it
cannot own construction. Give the setup work a name and let the class call it.

## 1. Rename the method and call it by name

The straightforward fix Reek's own documentation recommends: turn
`Foo#initialize` into a plain setup method, such as `Foo#setup_foo_module`,
and have the host class call it from its constructor. `B#initialize` then runs
`super('bar')` for `A`, then `setup_foo_module('foo')`, in the order the class
chooses, and both `@a` and `@foo` end up set.

## 2. Make the setup method idempotent and lazy

When the host cannot be trusted to call the setup method — a plugin API, or
many includers — let the module set its own state on first use instead: define
`attr_writer :foo` plus a reader that falls back to a default, or hook
`Module#included` to require the host to configure the module explicitly. The
state still arrives through a message, never through a constructor the module
imposes.

## 3. Turn the module into a class

If `Foo` really needs constructor arguments and invariants, it is an object,
not a mixin. Make it a class, give it `Foo#initialize(foo)` legitimately, and
let `B` hold one — `@foo = Foo.new('foo')` — reaching it through messages
instead of through inherited state.

## Suppression

- Module-level: this is a module-level smell, so put
  `# rubycritic:disable Reek/ModuleInitialize` on the line above `module Foo`
  and `# rubycritic:enable Reek/ModuleInitialize` on the line after the
  module's `end`. The warning is dropped only when every line it reports is
  covered this way.
- Context-level: exclude the module by name in `.reek.yml` (`detectors` keys
  are the detector's Pascal-case name; each entry is a regex against the
  context's full name, matched literally when not one):

```yaml
detectors:
  ModuleInitialize:
    exclude:
      - Foo
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/ModuleInitialize:
  Exclude:
    - "lib/**/*.rb"
```

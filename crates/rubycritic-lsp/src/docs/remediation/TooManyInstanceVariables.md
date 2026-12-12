# Fixing Too Many Instance Variables

`@arg_1` through `@arg_4` are almost never one concept. Find the groups the
methods actually use together and give each group a class.

## 1. Extract Class

Look at which of `Smelly`'s methods touch which variables. The set
`@arg_1`, `@arg_2` that always travel together becomes a `Context` or
`Settings` object that `Smelly` holds in one variable; `Smelly` delegates to
it. Four variables become one, and the extracted class is testable on its own.

## 2. Introduce a Value Object

When the group is a bundle of primitives that describes a thing — an address,
a money amount, a date range — model it as a Value Object with `initialize`
taking those four arguments, equality by value, and the derived questions
(`#empty?`, `#total`) implemented where the data lives. `Smelly#initialize`
then takes one collaborator instead of four arguments and four assignments.

## 3. Pass the dependency instead of storing it

Some of the variables are really arguments to one operation that got stored so
several methods could reach them. Undo that: hand the value to the method that
needs it (`Smelly#call(context)`) or move the operation into a command object
that receives what it needs at call time. State the object does not outlive the
call should not be state at all.

## Suppression

- Class-level: this is a class-level smell, so put
  `# rubycritic:disable Reek/TooManyInstanceVariables` on the line above
  `class Smelly` and `# rubycritic:enable Reek/TooManyInstanceVariables` on
  the line after the class's `end`. The warning reports only the class line,
  so that range covers it.
- Context-level: exclude the class by name in `.reek.yml` (`detectors` keys
  are the detector's Pascal-case name; each entry is a regex against the
  context's full name, matched literally when not one):

```yaml
detectors:
  TooManyInstanceVariables:
    exclude:
      - Smelly
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/TooManyInstanceVariables:
  Exclude:
    - "lib/legacy/**/*.rb"
```

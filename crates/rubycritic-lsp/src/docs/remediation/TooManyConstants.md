# Fixing Too Many Constants

A pile of constants in one class is a vocabulary that belongs to several
concepts. Group them by concept and give each group a home.

## 1. Extract Class

Pull the constants out of `Smelly` into the class they describe: `CONST_1` to
`CONST_4` become `Smelly::Limits::MAX_RETRIES`, `Smelly::Limits::TIMEOUT`, and
so on, under a small `Limits` class (or module) of their own. Callers reach
them through the new name, and `Smelly` keeps only what it actually defines.

## 2. Turn the list into a Value Object

When the constants are variations of one thing — states, roles, kinds — replace
them with instances: `State::PENDING`, or a `State.new(:pending, label:
'Pending')` set held in one frozen collection. The class then has one constant
to hold the concept rather than one per value, and the behaviour of each value
can live with it.

## 3. Move the configuration out of the code

If the constants are tunables — sizes, thresholds, endpoints — they are
configuration, not code. Read them from the environment, a YAML file, or an
initializer object handed to `Smelly`, so the class carries behaviour and the
numbers live where they can be changed per deployment.

## Suppression

- Class-level: this is a class-level smell, so put
  `# rubycritic:disable Reek/TooManyConstants` on the line above `class Smelly`
  and `# rubycritic:enable Reek/TooManyConstants` on the line after the
  class's `end`. The warning is dropped only when every line it reports —
  here the class line — is covered.
- Context-level: exclude the class by name in `.reek.yml` (`detectors` keys
  are the detector's Pascal-case name; each entry is a regex against the
  context's full name, matched literally when not one):

```yaml
detectors:
  TooManyConstants:
    exclude:
      - Smelly
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/TooManyConstants:
  Exclude:
    - "lib/constants.rb"
```

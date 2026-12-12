# Fixing Uncommunicative Method Name

A name like `foobar` or `helper` makes every caller decode it. Say what the
method does, in the words the rest of the system uses.

## 1. Rename Method

Replace `foobar` with the operation it performs — `foobar` becomes
`normalize_currency`, `awesome_helper` becomes `render_sidebar`. Name the
method after the question it answers or the change it makes: predicates as
`#empty?`, mutations as `#shift_consumed_argument`, values as
`#coerced_value`. A reader of the call site should not have to open the
definition.

## 2. Retire the numbered and single-letter names

`meth1` and `meth2` name themselves by position, which means the names are
interchangeable and the code is not. Split them by meaning instead — `sum` and
`sum_weighted`, or `report_json` and `report_csv` — and give the loop variables
and one-letter arguments of a mathematical method real names where the domain
has them, leaving the shorthand only where it is a genuine convention.

## 3. Write off the exceptions in the configuration

Some short names are the right names: `x` in geometry, `id` in a finder. Rather
than suppressing warnings one method at a time, list them under `accept` so the
rule states the convention for the whole project:

```yaml
UncommunicativeMethodName:
  accept:
    - x
    - y
```

Use `reject` the same way to ban a word the team has outgrown, remembering that
a plain string matches as a substring — write it as `/^foo$/` to match the whole
name only.

## Suppression

- Method-level: put `# rubycritic:disable Reek/UncommunicativeMethodName` on
  the line above the method and `# rubycritic:enable
  Reek/UncommunicativeMethodName` on the line after it ends.
- Context-level: exclude the method by name in `.reek.yml` (`detectors` keys
  are the detector's Pascal-case name; each entry is a regex against the
  context's full name, matched literally when not one):

```yaml
detectors:
  UncommunicativeMethodName:
    exclude:
      - foobar
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/UncommunicativeMethodName:
  Exclude:
    - "spec/**/*.rb"
```

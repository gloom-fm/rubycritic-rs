# Fixing Nil Check

A nil check asks about a type instead of dispatching. The check usually
disappears once the code works through messages, not type questions.

## 1. Safe navigation and defaults

Replace `if argument.nil?` guards with messages that handle the empty case
themselves, which the detector allows:

- `argument&.method` instead of branching on `.nil?`
- a default at the boundary: `options.fetch(:key, default)` or
  `value ||= default`, instead of an `if value; else; default` block

## 2. Null Object

When the `nil` case means "nothing is there yet" and the branches repeat the
same messages with blank behavior, introduce a Null Object. `User.new`
returns a `NullUser` when no user exists, the branches disappear, and the
callers stop checking.

## 3. Tell, don't ask

When the check exists to peek at another object's internals, move the
decision onto that object: instead of `if payment.nil?` on a `SubmitOrder`
command, give `SubmitOrder#execute` a payment dependency whose `nil` value
is a `NullPayment` — or ask `order.paid?` and let the command stay dumb.

## Suppression

- Method-level: put `# rubycritic:disable Reek/NilCheck` on the line above
  the method and `# rubycritic:enable Reek/NilCheck` on the line after it
  ends.
- Context-level: exclude the method by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex against
  the context's full name, matched literally when not one):

```yaml
detectors:
  NilCheck:
    exclude:
      - Klass#nil_checker
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/NilCheck:
  Exclude:
    - "spec/**/*.rb"
```

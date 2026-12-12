# Fixing Duplicate Method Call

Calling the same method twice in one body usually means the result is
worth a name. The fixes below remove the repeat call and, with it, the
repeat computation.

## 1. Extract a Local Variable

The quickest honest fix for `@other.thing + @other.thing`:

```ruby
def double_thing
  thing = @other.thing
  thing + thing
end
```

One cheap assignment, one message send, and the name documents what the
value is. This is also the idiomatic fix for `Rails.env.development? ||
Rails.env.test?` — bind `env = Rails.env` first.

## 2. Extract a Method

When the duplicated call is itself meaningful, give it a home: define a
`thing` method on the class that wraps `@other.thing`, and let
`double_thing` use `thing + thing`. The delegation earns its keep if
other methods send the same message, and it makes the object's
dependency on `@other` explicit in one place.

## 3. Whitelist the Call

Some repeats are deliberate and cheap — a pure getter, or an idempotent
lookup you want to keep inline. Rather than distorting the code, allow
the call via `allow_calls` for that context, or raise `max_calls` if the
pattern is common across the codebase.

## Suppression

- Method-level: put `# rubycritic:disable Reek/DuplicateMethodCall` on
  the line above the method and
  `# rubycritic:enable Reek/DuplicateMethodCall` on the line after it
  ends.
- Context-level: exclude the method by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex
  against the context's full name, matched literally when not one) —
  this is the recommended fix for the false positive where Reek cannot
  see that each repeated call has a different receiver:

```yaml
detectors:
  DuplicateMethodCall:
    exclude:
      - Foo#bar
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/DuplicateMethodCall:
  Exclude:
    - "app/views/**/*.rb"
```

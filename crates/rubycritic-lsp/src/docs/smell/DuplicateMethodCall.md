A Duplicate Method Call is the same method call performed more than once
inside one method. Beyond the wasted computation (paying twice for a
result you should pay for once), the repetition makes the code read
worse: `env = Rails.env; env.development? || env.test?` states the
intent — get the environment, then check it — while repeating
`Rails.env` forces the reader to re-derive that the two chains are the
same thing.

## Example

Given

```ruby
def double_thing
  @other.thing + @other.thing
end
```

Reek emits `Object#double_thing calls '@other.thing' 2 times (DuplicateMethodCall)`.

## Semantics

The detector checks for repeated identical method calls within any one
method definition, complementing duplication tools such as Flay and
Simian. Be aware of an edge case: Reek cannot always tell that
textually identical calls have different receivers — a call repeated in
different lambda parameters (`arg.call_me(:maybe)` in separate branches)
is reported as a duplicate even though each `arg` is a different object.

## Configuration

Duplicate Method Call supports the basic smell options (see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md)), plus:

- `max_calls` — the number of times the same call is permitted within a
  method before it is reported. Defaults to 1.
- `allow_calls` — an array of strings or regular expressions; calls
  whose context matches are ignored.

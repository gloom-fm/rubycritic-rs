An Unused Private Method is a private instance method that the class's own
methods never call. Classes should use their private methods; otherwise the
code is dead — confusing to readers and a maintenance burden.

## Example

Given

```ruby
class Car
  private
  def drive; end
  def start; end
end
```

Reek emits two warnings, on lines 3 and 4: `Car has the unused private
instance method 'drive'` and `Car has the unused private instance method
'start'`.

## Semantics

The detector works on a class as a whole and reports only private instance
methods — class (singleton) methods are ignored. A private method counts as
used when some instance method of the class calls it directly or takes it
as a callable (for example `method(:drive)`); each unused one gets its own
warning, reported on the method's `def` line.

Because Reek only sees what is written, calls it cannot resolve look like
dead code:

* dynamic dispatch, e.g. `send(:drive)`
* framework callbacks, e.g. a Rails `before_action :audit` naming a private
  `audit` method
* template-pattern methods that a superclass invokes — Reek works per
  file, so it cannot see across it

## Configuration

Unused Private Method offers the
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md),
and two things about them matter for this detector:

* it is disabled by default (it is experimental upstream); it must be
  enabled in the configuration before it reports anything
* its `exclude` entries name the private method as `Car#drive`, not just
  the class — a `/.../` entry is used as a regex, and a plain string matches
  when the method's full name contains it. This is the way to silence false
  alarms from dynamic dispatch:

```yaml
detectors:
  UnusedPrivateMethod:
    exclude:
      - Car#start
```

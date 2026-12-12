# Fixing Unused Private Method

A private method nothing in the class calls is dead code — unless the call
is one the analyzer cannot see. Techniques, in preference order:

## 1. Delete the Method

If no caller exists, remove it: `Car#drive` and `Car#start` in the Example
have none. Version control remembers the code; nothing else does. This is
also the moment to notice a half-written feature — a method nobody calls
often marks work that was abandoned.

## 2. Wire Up the Caller That Was Meant to Be There

Sometimes the smell reports a genuine bug: a feature was left unfinished,
and a public method should have called `start` before `drive`. If the
private method captures real behavior the class needs, find where it
belongs in the flow and call it from there.

## 3. Reconsider Where the Method Lives

A private method no in-class caller uses may want to be public API for a
collaborator, or it may belong on the object it works with — Move Method
onto that class, where it will find callers or plainly not be needed. If it
is a shared helper, Extract Class into a service keeps it without the dead
weight on `Car`.

## Suppression

- Method-level: put `# rubycritic:disable Reek/UnusedPrivateMethod` on the
  line above the private method and `# rubycritic:enable
  Reek/UnusedPrivateMethod` on the line after it ends. This is the right
  tool for the detector's known false alarms — dynamic dispatch
  (`send(:drive)`), framework callbacks (`before_action :audit`), and
  template-pattern methods invoked from a superclass in another file.
- Context-level: exclude the method by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name). Unlike most detectors, this
  one matches `exclude` entries against the private method's full name —
  `Car#drive`, plain strings matching as substrings, `/.../` as regexes:

```yaml
detectors:
  UnusedPrivateMethod:
    exclude:
      - Car#drive
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/UnusedPrivateMethod:
  Exclude:
    - "app/controllers/**/*.rb"
```

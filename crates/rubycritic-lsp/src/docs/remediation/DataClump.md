# Fixing Data Clump

When `y1` and `y2` travel together into `Dummy#x`, `Dummy#y`, and
`Dummy#z`, they are one concept split into separate arguments. The
fixes below give that concept a name.

## 1. Introduce a Parameter Object

Replace the clump with a single object: a `Coordinate` (or whatever the
pair means in your domain) holding `y1` and `y2`, so the signatures
become `x(point)`, `y(point)`, `z(point)`. Parameter lists shrink
immediately, and validation or defaults for the pair now live in one
place.

## 2. Move Behavior onto the New Object

The more interesting step, as Martin Fowler puts it, is to look for
behavior to move into the new object. If `Dummy#x`, `Dummy#y`, and
`Dummy#z` mostly compute on `y1`/`y2` together, those computations
probably belong on `Coordinate` itself — and the remaining `Dummy`
methods shrink to delegations.

## 3. Reduce the Coupling

Sometimes the clump is a symptom of `Dummy` doing too much. If different
methods use the pair for different jobs, extract a collaborator per job
and hand each only the values it needs, dissolving the clump rather than
packaging it.

## Suppression

- Class-level: put `# rubycritic:disable Reek/DataClump` on the line
  above the class (or module) and `# rubycritic:enable Reek/DataClump`
  on the line after it ends.
- Context-level: exclude the class by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex
  against the context's full name, matched literally when not one):

```yaml
detectors:
  DataClump:
    exclude:
      - Dummy
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/DataClump:
  Exclude:
    - "lib/geometry/**/*.rb"
```

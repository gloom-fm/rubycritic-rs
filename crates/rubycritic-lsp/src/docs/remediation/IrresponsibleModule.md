# Fixing Irresponsible Module

A missing class or module comment means the code never states what it is
for. The fixes are short, but they should add intent, not filler.

## 1. Write a Responsibility Comment

The direct fix: a comment above the constant naming what the class is
accountable for. `# The Dummy class is responsible for ...` — one or two
lines describing the role, following
[Rails API documentation guidelines](https://guides.rubyonrails.org/api_documentation_guidelines.html)
and the principle from
[Comments tell you why](https://blog.codinghorror.com/code-tells-you-how-comments-tell-you-why/):
state the why, not a restatement of the how.

## 2. Don't Comment Pure Namespaces

Deeply nested wrappers like `module Api; module V1; module Internal;`
often exist only to organize other constants, and there is no
responsibility to describe beyond that. Either document what lives
inside the namespace, or fold the layer away if it holds nothing worth
naming.

## 3. Name It Out of the Suppression List

Constants generated at load time (`Struct.new(...)` assignments, DSL
builders) get reported like any other class. If the generated structure
is self-describing and noise-free, prefer excluding the definition file
over sprinkling boilerplate comments that will rot.

## Suppression

- Class-level: put `# rubycritic:disable Reek/IrresponsibleModule` on
  the line above the class (or module) and
  `# rubycritic:enable Reek/IrresponsibleModule` on the line after it
  ends.
- Context-level: exclude the class by name in `.reek.yml` (`detectors`
  keys are the detector's Pascal-case name; each entry is a regex
  against the context's full name, matched literally when not one):

```yaml
detectors:
  IrresponsibleModule:
    exclude:
      - Dummy
```

- File-level: turn the smell off in the files matching globs in
  `.rubycritic.yml` (its `Exclude` matches paths, not contexts):

```yml
Reek/IrresponsibleModule:
  Exclude:
    - "spec/**/*.rb"
```

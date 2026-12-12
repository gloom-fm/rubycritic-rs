An Uncommunicative Method Name is a method name that says too little about
what the method does. This code smell is a case of
[Uncommunicative Name](https://github.com/troessner/reek/blob/v6.5.0/docs/Uncommunicative-Name.md), and it
targets the names Ruby makes easy to get lazy with: `x`, `meth1`,
`camelCaseMethod`.

## Example

Given this configuration

```yaml
UncommunicativeMethodName:
  accept:
    - x
    - meth1
  reject:
    - helper
    - foobar
```

and a source file like this

```ruby
def x; end # Should not be reported
def meth1; end # Should not be reported
def foobar; end # Should be reported
def awesome_helper; end # Should be reported
```

Reek reports `foobar has the name 'foobar'
(UncommunicativeMethodName)` at line 3 and `awesome_helper has the name
'awesome_helper' (UncommunicativeMethodName)` at line 4, and stays quiet about
`x` and `meth1`, which `accept` writes off.

## Semantics

The detector checks the method's name against three patterns by default:

* single-character names, matching `^[a-z]$`
* any name ending with a number, matching `[0-9]$`
* camelCase method names, matching `[A-Z]`

A name is reported when it matches an entry of `reject` and no entry of
`accept`, so `accept` always wins. Strings given for either option are
converted into unanchored regular expressions, which is why the `helper` entry
above catches `awesome_helper` and not merely a method called `helper`.

## Configuration

Uncommunicative Method Name supports the basic smell options; see
[Basic Smell Options](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md),
plus:

| Option | Effect |
| --- | --- |
| `reject` | The name patterns to report. Defaults to single-letter names, names ending with a number, and names containing upper case letters. |
| `accept` | The name patterns to allow even when they match `reject`. Empty by default. |

To match exactly rather than by substring, write the entry as a regex between
slashes: `reject: ["/^foo$/"]` rejects `foo` but allows `foobar`.

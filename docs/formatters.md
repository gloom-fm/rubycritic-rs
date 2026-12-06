# Custom formatters

The `rubycritic` binary does not support custom formatters.

Custom formatters were Ruby classes that took an array of `analysed_modules` when initialized and responded to `#generate_report`.
RubyCritic loaded them with `--custom-format [requirepath:]classname` or `formatters` in `.rubycritic.yml`.
The binary has no Ruby to load them into.

When `--custom-format` or `formatters` is given, the binary writes the reports named by `--format` (or `formats`), then prints a `NotImplementedError` and exits with status 1.

To build your own report, use the `json` format and read `report.json` from the report directory (`tmp/rubycritic` by default).

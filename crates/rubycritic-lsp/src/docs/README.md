# Authored documentation

`rubycritic-lsp` serves a hover page and a remediation page for each Reek
smell from this directory. Both are written by hand (not runtime-processed
copies of upstream): one page per smell, named `<SmellType>.md` after
`reek_core::detectors::DETECTORS`' `smell_type`.

- `smell/<SmellType>.md` is the hover page: what the smell means, its
  semantics in Reek, and its configuration. It must be plain GitHub-Flavored
  Markdown with no HTML: no `<code>` tags (use backticks), no trailing
  whitespace, no whitespace-only lines, and every link an absolute URL
  (hover popups have no base URL), so neovim renders it cleanly.
- `remediation/<SmellType>.md` is the remediation page: refactoring
  techniques for the smell, in preference order, plus how to suppress it.
  Code actions (and the planned MCP server) link to it; the same rules
  for Markdown apply.

The registry in `src/docs.rs` wires smell type to pages and its tests
enforce the rules above for every page it serves. Until a smell's pages are
written, `smell_page` returns `None` and hover falls back to a link, so
write the next pair in this directory and add its `include_str!` entries to
`REGISTRY`.

The unmodified copies of Reek 6.5.0's `docs/` stay in `src/reek_docs/` as
the upstream reference these pages restate; see that directory's README.

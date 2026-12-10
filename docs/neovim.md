# RubyCritic in Neovim

`rubycritic-lsp` is a language server that shows RubyCritic's results while
a Ruby file is being edited:

- each smell as a diagnostic (severity `Warning`, source `rubycritic`, the
  smell type as its code, with a link to the smell's documentation), with the
  smell's other locations as related information
- the module's rating as a code lens on the first line, e.g.
  `Rating: C  (cost 5.84, complexity 96.0, duplication 50)`. The lens's
  `data` is the rating's letter (`{"rating": "C"}`), so an editor can color
  it (see [Coloring the rating](#coloring-the-rating))
- on hover (`K`) over a line with a diagnostic, each smell's message and
  its documentation: Reek's page for the smell (copied from Reek 6.5.0 into
  the server), or a link to Flog's or Flay's documentation, which has no
  page for each smell

Flog and Reek run on the buffer each time it changes. Flay runs across the
workspace when a file is saved, so between saves the duplication part of the
rating comes from the last save. After a save, the diagnostics and the
rating match what `rubycritic` reports for the file.

The server reads `.rubycritic.yml`, `.reek.yml` and `.flayignore` from the
workspace root, and analyses the paths `.rubycritic.yml` configures.

The server drops the smells `.rubycritic.yml` and `# rubycritic:disable`
comments turn off (see [Turning smells off](turning-smells-off.md)),
as `rubycritic` does, so they show no diagnostic and add nothing to the
rating. Comments are read from the buffer each time it changes, so a
`# rubycritic:disable` takes effect before the file is saved. A file
`AllSmells: Exclude` lists gets no diagnostics or rating.

The engine settings `.rubycritic.yml` sets ([Engine
settings](engine-settings.md)) reach the server's analyses as they reach
`rubycritic`'s: a `Flay: Mass`, `Flog: Score` or `Reek/<Detector>` setting
changes the diagnostics and the rating from the next analysis on.

An unknown smell name, unknown key or value of the wrong type in
`.rubycritic.yml` fails `initialize`, so the server does not start; restart it
after fixing the file. An unknown name in a buffer's comment is shown as an
error message, and the buffer's diagnostics stay as they were until the
comment is fixed.

## rubycritic.nvim

[rubycritic.nvim](https://github.com/gloom-fm/rubycritic.nvim) configures
the server and draws the rating in a color for its letter (see
[Coloring the rating](#coloring-the-rating)). It needs Neovim 0.12 or later
and `rubycritic-lsp` on the `PATH`:

```lua
vim.pack.add({ "https://github.com/gloom-fm/rubycritic.nvim" })
vim.lsp.enable("rubycritic")
```

See `:help rubycritic` in Neovim. The rest of this page configures Neovim
without the plugin.

## Installing

Installing the gem builds `rubycritic-lsp` alongside `rubycritic` and puts it
on the `PATH`. Set `RUBYCRITIC_LSP_BINARY` to run a binary other than the one
the gem built. From a checkout, `cargo build --release --package
rubycritic-lsp` builds `target/release/rubycritic-lsp`.

## Configuring Neovim without the plugin

This needs Neovim 0.12 or later; nvim-lspconfig is not needed. Create
`~/.config/nvim/lsp/rubycritic.lua`:

```lua
return {
  cmd = { "rubycritic-lsp" },
  filetypes = { "ruby" },
  root_markers = { ".rubycritic.yml", ".reek.yml", "Gemfile", ".git" },
}
```

Then enable the server and code lenses in your config:

```lua
vim.lsp.enable("rubycritic")
vim.lsp.codelens.enable(true)
```

When the project uses Bundler, use `cmd = { "bundle", "exec",
"rubycritic-lsp" }` to run the version in its `Gemfile.lock`.

## Coloring the rating

Neovim draws every server's code lenses in one highlight group,
`LspCodeLens`. rubycritic.nvim turns off Neovim's code lens for
`rubycritic-lsp` only (other servers' lenses are unchanged), asks the server
for the lens itself, and draws it with the highlight group for its letter:
`RubycriticRatingA`, `B`, `C`, `D` or `F`. Other editors can do the same
from the lens's `data`, which is the rating's letter (`{"rating": "C"}`).

The colors come from the colorscheme, and change when it does: `A` uses
`DiagnosticOk`'s color, `C` `DiagnosticWarn`'s and `F` `DiagnosticError`'s.
`B` and `D` have no group of their own, so `B` is the average of `A`'s and
`C`'s colors and `D` the average of `C`'s and `F`'s. Set the
`RubycriticRating` groups to use other colors. The HTML report uses
`#00aa00`, `#80cc00`, `#ffed00`, `#f77700` and `#b32028` for `A` to `F`.

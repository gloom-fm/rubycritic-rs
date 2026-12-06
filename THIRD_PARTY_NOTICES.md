# Third-party notices

`rubycritic-rs` ports code from the projects below. Their copyright notices
and licenses apply to the parts ported from them. The HTML report's assets
are copied unchanged from RubyCritic, which took them from the projects
listed under [HTML report assets](#html-report-assets).

## RubyCritic 5.0.0

Everything `crates/rubycritic-core` and `crates/rubycritic-cli` port from
it; `lib/rubycritic/rake_task.rb`, which keeps RubyCritic's interface; the
HTML report's assets (`crates/rubycritic-core/assets`) and `test/samples`,
copied from it.

Copyright (c) 2013 Guilherme Simoes

License: MIT (text below).

## Reek 6.5.0

The smell documentation pages in `crates/rubycritic-lsp/src/reek_docs`.

Copyright (c) 2008,2009 Kevin Rutherford

License: MIT (text below).

## SimpleCov 1.3.2

Reading `.resultset.json` (`crates/rubycritic-core/src/analysers/simple_cov.rs`).

Copyright (c) 2010-2026 Erik Berlin, Benjamin Fleischer, Akira Matsuda, Christoph Olszowka, Tobias Pfeiffer, David Rodríguez, and Xavier Shay

License: MIT (text below).

## path_expander 2.0.1

`PathExpander#filter_files` (`crates/rubycritic-core/src/path_expander.rs`).

Copyright (c) Ryan Davis, seattle.rb

License: MIT (text below).

## did_you_mean 1.6.3

`DidYouMean::SpellChecker` (`crates/rubycritic-core/src/cli/did_you_mean.rs`).

Author: Yuki Nishijima

License: MIT (text below).

## json 3.2.0

`JSON.dump` and `JSON.parse` (`crates/rubycritic-core/src/ruby_json.rs`,
`crates/rubycritic-core/src/ruby_json_parse.rs`).

Author: Florian Frank

License: Ruby License (https://www.ruby-lang.org/en/about/license.txt).

## Ruby 3.3

OptionParser 0.4.0 (`crates/rubycritic-core/src/cli/option_parser.rs`),
and Ruby's Float and String conversions
(`crates/rubycritic-core/src/ruby_float.rs`,
`crates/rubycritic-core/src/ruby_string.rs`).

Ruby is copyrighted free software by Yukihiro Matsumoto. OptionParser's
author is Nobu Nakada.

License: Ruby License or 2-clause BSD License
(https://www.ruby-lang.org/en/about/license.txt).

## HTML report assets

`crates/rubycritic-core/assets/vendor`, each under its own license as
stated in its file:

| Files | Project | Copyright | License |
| --- | --- | --- | --- |
| `bootstrap.min.js`, `bootstrap.min.css`, `glyphicons-halflings-regular.*` | Bootstrap 3.3.7 | 2011-2016 Twitter, Inc. | MIT |
| `font-awesome.min.css`, `FontAwesome.otf`, `fontawesome-webfont.*` | Font Awesome 4.7.0 | Dave Gandy | Font: SIL OFL 1.1, CSS: MIT |
| `jquery.min.js` | jQuery 3.1.1 | jQuery Foundation | MIT (jquery.org/license) |
| `jquery.filtertable.min.js` | jquery.filterTable 1.5.6 | Sunny Walker | MIT |
| `jquery.scrollTo.min.js` | jQuery.scrollTo 2.1.2 | 2007-2015 Ariel Flesler | MIT |
| `jquery.tablesorter.js`, `jquery.tablesorter.min.js` | TableSorter 2.0.5b | 2007 Christian Bach | MIT or GPL |
| `jquery.timeago.js` | Timeago 1.5.3 | Ryan McGeary | MIT |
| `prettify.js`, `prettify.css` | google-code-prettify | 2006 Google Inc. | Apache License 2.0 |

`crates/rubycritic-core/assets/fonts/Roboto-*.ttf` are the Roboto
font, Copyright 2011 Google Inc., under the Apache License 2.0.

## License texts

### MIT

```
Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

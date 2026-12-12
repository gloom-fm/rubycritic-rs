//! `Html::CodeFile` (`templates/code_file.html.erb`) and `Html::Line`
//! (`templates/line.html.erb`, `templates/smelly_line.html.erb`).

use super::{layout, HeaderLinks, Output, Page};
use crate::configuration::Configuration;
use crate::core::{AnalysedModule, Location, Smell};
use crate::error::{Error, Result};
use crate::ruby_file::{basename, dirname, join, sub_ext};
use crate::ruby_float::float_to_s;

/// `LINE_NUMBER_OFFSET`.
const LINE_NUMBER_OFFSET: i64 = 1;

pub struct CodeFile<'a> {
    pub page: Page,
    header_links: Option<HeaderLinks>,
    analysed_module: &'a AnalysedModule,
}

impl<'a> CodeFile<'a> {
    /// The page goes in the report directory under the file's own
    /// directory (`root_directory + pathname.dirname`).
    pub fn new(analysed_module: &'a AnalysedModule, configuration: &Configuration) -> Self {
        let pathname = &analysed_module.pathname;
        let page = Page {
            root_directory: configuration.root.clone(),
            file_directory: join(&configuration.root, &dirname(pathname)),
            file_name: sub_ext(basename(pathname), ".html"),
        };
        let file_location = sub_ext(pathname, ".html");
        let header_links = page.header_links(&file_location, configuration);
        CodeFile {
            page,
            header_links,
            analysed_module,
        }
    }

    /// Each line of the file, with the smells at that line.
    pub fn render(&self, configuration: &Configuration) -> Result<Vec<u8>> {
        let pathname = &self.analysed_module.pathname;
        let source =
            std::fs::read(pathname).map_err(|error| Error::io(&error, "rb_sysopen", pathname))?;
        let mut file_code: Vec<u8> = Vec::with_capacity(source.len() * 2);
        for (index, line_text) in source.split_inclusive(|byte| *byte == b'\n').enumerate() {
            let location = Location::new(pathname.as_str(), index as i64 + LINE_NUMBER_OFFSET);
            let line_smells = self.analysed_module.smells_at_location(&location);
            render_line(
                &mut file_code,
                &self.page,
                line_text,
                &line_smells,
                configuration,
            );
        }
        let file_body = self.render_body(&file_code)?;
        Ok(layout::render(
            &self.page,
            self.header_links.as_ref(),
            configuration,
            &file_body,
        ))
    }

    fn render_body(&self, file_code: &[u8]) -> Result<Vec<u8>> {
        let analysed_module = self.analysed_module;
        let rating = analysed_module.rating().letter();
        let line_count = analysed_module
            .line_count()
            .map_err(|error| Error::io(&error, "rb_sysopen", analysed_module.path()))?;
        let mut out: Vec<u8> = Vec::new();
        out.text("<div class=\"row\">\n  <!--Page Title -->\n  <div class=\"Page_Title\">\n    <div class=\"file-time\">\n      <span class=\"committed-at\">\n        ");
        match &analysed_module.committed_at {
            Some(committed_at) => {
                out.text("\n          Updated ");
                out.text(&timeago_tag(committed_at));
                out.text("\n        ");
            }
            None => out.text("\n          Never committed\n        "),
        }
        out.text("\n      </span>\n    </div>\n    <div>\n      <h3><small>");
        out.text(&analysed_module.file_location());
        out.text(" /</small> ");
        out.text(analysed_module.file_name());
        out.text("</h3>\n    </div>\n  </div>\n  <!--End Page Title -->\n  <div class=\"Content_Wrapper\">\n    <!-- code detail -->\n    <div class=\"code-top-detail clearfix row\">\n      <div class=\"col-md-8\">\n        <div class=\"row\">\n          <div class=\"col-md-1\">\n            <div class=\"rating ");
        out.text(&rating.to_lowercase());
        out.text(" big\">\n              ");
        out.text(rating);
        out.text("\n            </div>\n          </div>\n          <div class=\"code-statistics col-md-11\">\n            <div class=\"col-md-3\">\n              <div><span class=\"metric\">");
        out.text(&line_count.to_string());
        out.text("</span><small> lines of codes</small></div>\n              <div><span class=\"metric\">");
        out.text(&analysed_module.methods_count.to_string());
        out.text("</span><small> methods</small></div>\n            </div>\n            <div class=\"col-md-3\">\n              <div><span class=\"metric\">");
        out.text(&analysed_module.complexity_per_method().to_s());
        out.text("</span><small> complexity/method</small></div>\n              <div><span class=\"metric\">");
        out.text(&analysed_module.churn.to_string());
        out.text("</span><small> churn</small></div>\n            </div>\n            <div class=\"col-md-3\">\n              <div><span class=\"metric\">");
        out.text(&float_to_s(analysed_module.complexity));
        out.text(
            "</span><small> complexity</small></div>\n              <div><span class=\"metric\">",
        );
        out.text(&analysed_module.duplication.to_string());
        out.text("</span><small> duplications</small></div>\n            </div>\n          </div>\n        </div>\n      </div>\n      <div class=\"col-md-4\">\n        <div class=\"code-tabs\">\n          <ul class=\"nav nav-pills right-to-left\">\n            <li><a href=\"#\" id=\"toggle-code\" class=\"toggle-button button\">code</a></li>\n            <li class=\"active\">\n              <a href=\"#\" id=\"toggle-smells\" class=\"toggle-button button\">\n                ");
        let smells_count = analysed_module.smells_count();
        out.text(&smells_count.to_string());
        out.text("\n                ");
        out.text(if smells_count <= 1 { "smell" } else { "smells" });
        out.text("\n              </a>\n            </li>\n          </ul>\n        </div>\n      </div>\n    </div>\n\n    <code class=\"prettyprint linenums lang-ruby file-code js-file-code\">");
        out.extend_from_slice(file_code);
        out.text("</code>\n  </div>\n</div>\n");
        Ok(out)
    }
}

/// `ViewHelpers#timeago_tag(time)`.
fn timeago_tag(time: &str) -> String {
    format!("<time class='js-timeago' datetime='{time}'>{time}</time>")
}

/// `Line.new(file_directory, text, smells).render`: the line without its
/// line ending, HTML-escaped, then the smells at it; every newline the
/// template gives is removed and one is added at the end.
fn render_line(
    out: &mut Vec<u8>,
    page: &Page,
    line_text: &[u8],
    smells: &[&Smell],
    configuration: &Configuration,
) {
    let text = escape_html(chomp(line_text));
    let mut rendered: Vec<u8> = Vec::with_capacity(text.len() + 1);
    rendered.extend_from_slice(&text);
    rendered.text("\n");
    if !smells.is_empty() {
        render_smells(&mut rendered, page, smells, configuration);
    }
    out.extend(rendered.into_iter().filter(|byte| *byte != b'\n'));
    out.push(b'\n');
}

/// The rest of `templates/smelly_line.html.erb`, after `@text`.
fn render_smells(out: &mut Vec<u8>, page: &Page, smells: &[&Smell], configuration: &Configuration) {
    out.text("\n<ol class=\"nocode errors smells\">\n");
    for smell in smells {
        out.text("\n  <li>\n    <div class=\"description\">\n      <div class=\"heading\">\n        <span>\n          <i class=\"fa fa-warning\" aria-hidden=\"true\"></i>\n          <a href=\"");
        out.text(&smell.doc_url());
        out.text("\" target=\"_blank\"><b>");
        out.text(&smell.smell_type);
        out.text("</b></a>\n        </span>\n      </div>\n      <span>");
        out.text(&format!("{} {}", smell.context, smell.message));
        out.text("</span>\n      ");
        if smell.multiple_locations() {
            out.text("\n        <span>Locations:</span>\n        ");
            for (index, location) in smell.locations.iter().enumerate() {
                out.text("\n          <a href=\"");
                out.text(&page.smell_location_path(location, configuration));
                out.text("\" class=\"js-smell-location\">");
                out.text(&index.to_string());
                out.text("</a>\n        ");
            }
            out.text("\n      ");
        }
        out.text("\n    </div>\n  </li>\n");
    }
    out.text("\n</ol>\n");
}

/// `String#chomp`: one trailing `\n`, `\r\n` or `\r` removed.
fn chomp(line: &[u8]) -> &[u8] {
    line.strip_suffix(b"\r\n")
        .or_else(|| line.strip_suffix(b"\n"))
        .or_else(|| line.strip_suffix(b"\r"))
        .unwrap_or(line)
}

/// `CGI.escapeHTML`.
fn escape_html(text: &[u8]) -> Vec<u8> {
    let mut escaped = Vec::with_capacity(text.len());
    for &byte in text {
        match byte {
            b'\'' => escaped.extend_from_slice(b"&#39;"),
            b'&' => escaped.extend_from_slice(b"&amp;"),
            b'"' => escaped.extend_from_slice(b"&quot;"),
            b'<' => escaped.extend_from_slice(b"&lt;"),
            b'>' => escaped.extend_from_slice(b"&gt;"),
            other => escaped.push(other),
        }
    }
    escaped
}

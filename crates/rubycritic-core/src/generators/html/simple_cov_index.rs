//! `Html::SimpleCovIndex` (`templates/simple_cov_index.html.erb`).

use flog_core::ruby_sort::sort_by_numeric_keys;

use super::{layout, HeaderLinks, Output, Page};
use crate::configuration::Configuration;
use crate::core::{AnalysedModule, AnalysedModulesCollection};
use crate::ruby_file::sub_ext;
use crate::ruby_float::format_fixed;

pub const FILE_NAME: &str = "simple_cov_index.html";

pub struct SimpleCovIndex<'a> {
    pub page: Page,
    header_links: Option<HeaderLinks>,
    /// The modules outside `spec` and `test`, by coverage.
    analysed_modules: Vec<&'a AnalysedModule>,
}

impl<'a> SimpleCovIndex<'a> {
    pub fn new(
        analysed_modules: &'a AnalysedModulesCollection,
        configuration: &Configuration,
    ) -> Self {
        let filtered: Vec<&AnalysedModule> = analysed_modules
            .iter()
            .filter(|analysed_module| {
                !analysed_module.pathname.starts_with("spec")
                    && !analysed_module.pathname.starts_with("test")
            })
            .collect();
        let keys: Vec<f64> = filtered
            .iter()
            .map(|analysed_module| analysed_module.coverage)
            .collect();
        let sorted = sort_by_numeric_keys(&keys)
            .into_iter()
            .map(|index| filtered[index])
            .collect();
        let page = Page::in_root(FILE_NAME, configuration);
        let header_links = page.header_links(FILE_NAME, configuration);
        SimpleCovIndex {
            page,
            header_links,
            analysed_modules: sorted,
        }
    }

    pub fn render(&self, configuration: &Configuration) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        out.text("<!-- Page Content -->\n<div id=\"page-content-wrapper\">\n  <div class=\"container-fluid\">\n    <div class=\"row\">\n      <!--Page Title -->\n      <div class=\"Page_Title\">\n        <h3>Coverage</h3>\n      </div>\n      <!--End Page Title -->\n      <div class=\"Content_Wrapper\">\n        <table id=\"coverageTable\" class=\"table index-table sortable-table tablesorter\">\n          <thead>\n            <tr>\n              ");
        if !configuration.suppress_ratings {
            out.text("\n                <th width=\"10%\" class=\"table-header\">Rating<span class=\"sort-type\"></span></th>\n              ");
        }
        out.text("\n              <th width=\"80%\" class=\"table-header\">Name<span class=\"sort-type\"></span></th>\n              <th width=\"10%\" class=\"table-header\">Coverage<span class=\"sort-type\"></span></th>\n            </tr>\n          </thead>\n          ");
        for analysed_module in &self.analysed_modules {
            out.text("\n            <tr>\n              ");
            if !configuration.suppress_ratings {
                let coverage_rating = analysed_module.coverage_rating().letter();
                out.text("\n                <td>\n                  <div class=\"rating ");
                out.text(&coverage_rating.to_lowercase());
                out.text("\">\n                    ");
                out.text(coverage_rating);
                out.text("\n                  </div>\n                </td>\n              ");
            }
            out.text("\n              <td>\n                <ul class=\"nav nav-pills\">\n                  <li role=\"presentation\" >\n                    <a href=\"");
            out.text(
                &self
                    .page
                    .file_path(&sub_ext(&analysed_module.pathname, ".html")),
            );
            out.text("\">\n                      ");
            out.text(&analysed_module.name);
            out.text("\n                    </a>\n                  </li>\n                </ul>\n              </td>\n              <td>");
            out.text(&format_fixed(analysed_module.coverage, 2));
            out.text("%</td>\n            </tr>\n          ");
        }
        out.text("\n        </table>\n      </div>\n    </div>\n  </div>\n</div>\n<!-- /#page-content-wrapper -->\n");
        layout::render(&self.page, self.header_links.as_ref(), configuration, &out)
    }
}

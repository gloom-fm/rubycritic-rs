//! `Html::CodeIndex` (`templates/code_index.html.erb`).

use super::{layout, HeaderLinks, Output, Page};
use crate::configuration::Configuration;
use crate::core::AnalysedModulesCollection;
use crate::ruby_file::sub_ext;
use crate::ruby_float::float_to_s;

pub const FILE_NAME: &str = "code_index.html";

pub struct CodeIndex<'a> {
    pub page: Page,
    header_links: Option<HeaderLinks>,
    analysed_modules: &'a AnalysedModulesCollection,
}

impl<'a> CodeIndex<'a> {
    pub fn new(
        analysed_modules: &'a AnalysedModulesCollection,
        configuration: &Configuration,
    ) -> Self {
        let page = Page::in_root(FILE_NAME, configuration);
        let header_links = page.header_links(FILE_NAME, configuration);
        CodeIndex {
            page,
            header_links,
            analysed_modules,
        }
    }

    pub fn render(&self, configuration: &Configuration) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        out.text("<div class=\"row\">\n    <!--Page Title -->\n    <div class=\"Page_Title\">\n      <h3>Code</h3>\n    </div>\n    <!--End Page Title -->\n    <div class=\"Content_Wrapper\">\n      <table id=\"codeTable\" class=\"table code sortable-table tablesorter\">\n        <thead>\n          <tr>\n            ");
        if !configuration.suppress_ratings {
            out.text("\n              <th width=\"10%\" class=\"table-header center\">Rating<span class=\"sort-type\"></span></th>\n            ");
        }
        out.text("\n            <th width=\"50%\" class=\"table-header left\">Name<span class=\"sort-type\"></span></th>\n            <th width=\"10%\" class=\"table-header\">Churn<span class=\"sort-type\"></span></th>\n            <th width=\"10%\" class=\"table-header\">Complexity<span class=\"sort-type\"></span></th>\n            <th width=\"10%\" class=\"table-header\">Duplication<span class=\"sort-type\"></span></th>\n            <th width=\"10%\" class=\"table-header\">Smells<span class=\"sort-type\"></span></th>\n          </tr>\n        </thead>\n        <tbody>\n          ");
        for analysed_module in self.analysed_modules.iter() {
            out.text("\n            <tr>\n              ");
            if !configuration.suppress_ratings {
                out.text("\n                <td class=\"center\">\n                  ");
                if configuration.build_mode() {
                    out.text("\n                    ");
                    let master_analysed_module = configuration
                        .base_branch_collection
                        .as_ref()
                        .expect("set when comparing branches")
                        .find(&analysed_module.pathname);
                    out.text("\n                    ");
                    match master_analysed_module {
                        None => out.text("\n                      <span class=\"empty-span glyphicon\"></span>\n                    "),
                        Some(master) if master.cost() > analysed_module.cost() => out.text("\n                      <span class=\"glyphicon glyphicon-arrow-up green-color\"></span>\n                    "),
                        Some(master) if master.cost() < analysed_module.cost() => out.text("\n                      <span class=\"glyphicon glyphicon-arrow-down red-color\"></span>\n                    "),
                        Some(_) => out.text("\n                      <span class=\"empty-span glyphicon\"></span>\n                    "),
                    }
                    out.text("\n                  ");
                }
                let rating = analysed_module.rating().letter();
                out.text("\n                  <div class=\"rating ");
                out.text(&rating.to_lowercase());
                out.text("\">");
                out.text(rating);
                out.text("</div>\n                </td>\n              ");
            }
            out.text("\n              <td class=\"left\">\n                <ul class=\"nav nav-pills\">\n                  <li role=\"presentation\" >\n                    <a href=\"");
            out.text(
                &self
                    .page
                    .file_path(&sub_ext(&analysed_module.pathname, ".html")),
            );
            out.text("\">");
            out.text(&analysed_module.name);
            out.text("</a>\n                  </li>\n                </ul>\n              </td>\n              <td>");
            out.text(&analysed_module.churn.to_string());
            out.text("</td>\n              <td>");
            out.text(&float_to_s(analysed_module.complexity));
            out.text("</td>\n              <td>");
            out.text(&analysed_module.duplication.to_string());
            out.text("</td>\n              <td>");
            out.text(&analysed_module.smells_count().to_string());
            out.text("</td>\n            </tr>\n          ");
        }
        out.text("\n        </tbody>\n      </table>\n  </div>\n</div>\n");
        layout::render(&self.page, self.header_links.as_ref(), configuration, &out)
    }
}

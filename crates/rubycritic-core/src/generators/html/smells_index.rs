//! `Html::SmellsIndex` (`templates/smells_index.html.erb`).

use std::collections::{HashMap, HashSet};

use super::{layout, HeaderLinks, Output, Page};
use crate::configuration::{Configuration, Mode};
use crate::core::{AnalysedModulesCollection, Smell};

pub const FILE_NAME: &str = "smells_index.html";

pub struct SmellsIndex<'a> {
    pub page: Page,
    header_links: Option<HeaderLinks>,
    /// The modules' smells without repeats (`uniq`, by `Smell#==`).
    smells: Vec<&'a Smell>,
    /// Each pathname's module name (the last module's, for a pathname
    /// analysed twice).
    analysed_module_names: HashMap<&'a str, &'a str>,
    /// Statuses are shown only in the default mode.
    show_status: bool,
}

impl<'a> SmellsIndex<'a> {
    pub fn new(
        analysed_modules: &'a AnalysedModulesCollection,
        configuration: &Configuration,
    ) -> Self {
        let mut seen: HashSet<&Smell> = HashSet::new();
        let smells = analysed_modules
            .iter()
            .flat_map(|analysed_module| analysed_module.smells.iter())
            .filter(|smell| seen.insert(smell))
            .collect();
        let analysed_module_names = analysed_modules
            .iter()
            .map(|analysed_module| {
                (
                    analysed_module.pathname.as_str(),
                    analysed_module.name.as_str(),
                )
            })
            .collect();
        let page = Page::in_root(FILE_NAME, configuration);
        let header_links = page.header_links(FILE_NAME, configuration);
        SmellsIndex {
            page,
            header_links,
            smells,
            analysed_module_names,
            show_status: configuration.mode == Mode::Default,
        }
    }

    pub fn render(&self, configuration: &Configuration) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        out.text("<!-- Page Content -->\n<div id=\"page-content-wrapper\">\n  <div class=\"container-fluid\">\n    <div class=\"row\">\n      <!--Page Title -->\n      <div class=\"Page_Title\">\n        <h3>Smells</h3>\n      </div>\n      <!--End Page Title -->\n      <div class=\"Content_Wrapper\">\n        <table id=\"smellsTable\" class=\"table smells-index-table index-table sortable-table\">\n          <thead>\n            <tr>\n              <th width=\"30%\" class=\"table-header\">Smell<span class=\"sort-type\"></span></th>\n              <th width=\"65%\" class=\"table-header\">Locations<span class=\"sort-type\"></span></th>\n              <th width=\"5%\" class=\"table-header\">Status<span class=\"sort-type\"></span></th>\n            </tr>\n          </thead>\n          ");
        for smell in &self.smells {
            out.text("\n            <tr>\n              <td>");
            out.text(&smell.smell_type);
            out.text("</td>\n              <td>\n                <ul class=\"nav nav-pills\">\n                  ");
            for location in &smell.locations {
                out.text("\n                    <li role=\"presentation\">\n                      <a href=\"");
                out.text(&self.page.smell_location_path(location, configuration));
                out.text("\">");
                out.text(
                    self.analysed_module_names
                        .get(location.pathname.as_str())
                        .copied()
                        .unwrap_or_default(),
                );
                out.text("</a>\n                    </li>\n                  ");
            }
            out.text("\n                </ul>\n              </td>\n              <td>\n                ");
            if self.show_status {
                out.text("\n                  <ul class=\"nav nav-pills\">\n                    <li role=\"presentation\">\n                      <span class=\"status-");
                out.text(smell.status.name());
                out.text(" circled-text circle\">");
                out.text(smell.status.name());
                out.text(
                    "</span>\n                    </li>\n                  </ul>\n                ",
                );
            }
            out.text("\n              </td>\n            </tr>\n          ");
        }
        out.text("\n        </table>\n      </div>\n    </div>\n  </div>\n</div>\n<!-- /#page-content-wrapper -->\n");
        layout::render(&self.page, self.header_links.as_ref(), configuration, &out)
    }
}

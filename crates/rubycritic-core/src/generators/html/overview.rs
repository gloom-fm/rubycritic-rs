//! `Html::Overview` (`templates/overview.html.erb`) and `Turbulence`.

use super::{layout, HeaderLinks, Output, Page};
use crate::analysis_summary::{self, RatingSummary};
use crate::configuration::Configuration;
use crate::core::{AnalysedModulesCollection, Rating};
use crate::ruby_float::float_to_s;
use crate::ruby_json::Json;

pub const FILE_NAME: &str = "overview.html";

/// The summary's CSS class for each rating.
const RATING_COLORS: [(Rating, &str); 5] = [
    (Rating::A, "Green_DR"),
    (Rating::B, "Green_Light"),
    (Rating::C, "Yellow_Color"),
    (Rating::D, "Orange_Color"),
    (Rating::F, "Red_Color"),
];

pub struct Overview {
    pub page: Page,
    header_links: Option<HeaderLinks>,
    turbulence_data: String,
    score: f64,
    summary: Vec<(Rating, RatingSummary)>,
}

impl Overview {
    pub fn new(
        analysed_modules: &AnalysedModulesCollection,
        configuration: &Configuration,
    ) -> Self {
        let page = Page::in_root(FILE_NAME, configuration);
        let header_links = page.header_links(FILE_NAME, configuration);
        Overview {
            page,
            header_links,
            turbulence_data: turbulence_data(analysed_modules),
            score: analysed_modules.score(),
            summary: analysis_summary::generate(analysed_modules),
        }
    }

    pub fn render(&self, configuration: &Configuration) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        out.text("<!-- Page Content -->\n<div id=\"page-content-wrapper\">\n  <div class=\"container-fluid\">\n    <div class=\"row\">\n      <!--Page Title -->\n      <div class=\"Page_Title\">\n       <h3>Overview</h3>\n      </div>\n      <!--End Page Title -->\n      <div class=\"Content_Wrapper\">\n        <!--Grade Wrapper-->\n        <div class=\"col-xs-12 col-sm-4 col-md-6 col-lg-4\">\n          <div class=\"Graph_Cards fadeIn\">\n          <div id=\"gpa-chart\" class=\"chart-container\"></div>\n          <div id=\"addText\" ></div>\n          </div>\n        </div>\n        <!--End Grade Wrapper-->\n\n        <!--Churn vs Complexity graph-->\n        <div class=\"col-xs-12 col-sm-7 col-md-6 col-lg-8\">\n          <div class=\"Graph_Cards fadeIn\">\n            ");
        if configuration.source_control_present() {
            out.text("\n              <div id=\"churn-vs-complexity-graph-container\" class=\"chart-container\"></div>\n            ");
        } else {
            out.text("\n              <div id=\"churn-error\">We can't show you Churn-vs-Complexity graph because this project does not seem to be under a source code management system like git or perforce at the moment. This doesn't mean that anything is wrong, it just means certain features like this one are not available.</div>\n            ");
        }
        out.text("\n\n            <script>\n             var turbulenceData = ");
        out.text(&self.turbulence_data);
        out.text(";\n             var score = ");
        out.text(&float_to_s(self.score));
        out.text(";\n            </script>\n          </div>\n        </div>\n        <!--End Churn vs Complexity graph-->\n\n        <!--Summary Wrapper-->\n        <div class=\"col-xs-12 col-sm-12 col-md-12 col-lg-12\">\n          <div class=\"Graph_Cards Summary_Wrapper_Main fadeIn-3\">\n            <h4>Summary</h4>\n            ");
        out.text("\n            <div class=\"Summary_Wrapper\">\n              ");
        for (rating, color) in RATING_COLORS {
            let summary = self
                .summary
                .iter()
                .find(|(summary_rating, _)| *summary_rating == rating)
                .map(|(_, summary)| summary);
            let summary = summary.expect("AnalysisSummary has every rating");
            out.text("\n                <div class=\"col-xs-12 col-sm-6 col-md-6 col-lg-4\">\n                  <div class=\"summary_wrap ");
            out.text(color);
            out.text("\">\n                    <div class=\"pull-left Summary_Title col-xs-3 col-sm-3 col-md-3 col-lg-3\">\n                      <h3>");
            out.text(rating.letter());
            out.text("</h3>\n                    </div>\n                    <div class=\"pull-right Summary_Content col-xs-9 col-sm-9 col-md-9 col-lg-9\">\n                      <ul class=\"list-inline\">\n                        <li><h4 id=\"ratingAfileCount\">");
            out.text(&summary.files.to_string());
            out.text("</h4><span>files</span></li>\n                        <li><h4 id=\"ratingAfileCount\">");
            out.text(&summary.churns.to_string());
            out.text("</h4><span>churns</span></li>\n                        <li><h4 id=\"ratingAfileCount\">");
            out.text(&summary.smells.to_string());
            out.text("</h4><span>smells</span></li>\n                      </ul>\n                    </div>\n                  </div>\n                </div>\n              ");
        }
        out.text("\n            </div>\n          </div>\n        </div>\n        <!--End Summary Wrapper-->\n      </div>\n    </div>\n  </div>\n</div>\n<!-- /#page-content-wrapper -->\n");
        layout::render(&self.page, self.header_links.as_ref(), configuration, &out)
    }
}

/// `Turbulence.data(analysed_modules)`: each module's name, churn,
/// complexity and rating, as JSON.
fn turbulence_data(analysed_modules: &AnalysedModulesCollection) -> String {
    let data = analysed_modules
        .iter()
        .map(|analysed_module| {
            Json::Object(vec![
                (
                    "name".to_string(),
                    Json::from(analysed_module.name.as_str()),
                ),
                ("x".to_string(), Json::Integer(analysed_module.churn)),
                ("y".to_string(), Json::Float(analysed_module.complexity)),
                (
                    "rating".to_string(),
                    Json::from(analysed_module.rating().letter()),
                ),
            ])
        })
        .collect();
    Json::Array(data).dump()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::AnalysedModule;

    #[test]
    fn turbulence_data_maps_name_churn_and_complexity_to_name_x_and_y() {
        let analysed_module = AnalysedModule {
            name: "Foo".to_string(),
            churn: 1,
            complexity: 2.0,
            ..AnalysedModule::new("foo.rb")
        };
        let analysed_modules = AnalysedModulesCollection {
            modules: vec![analysed_module],
        };

        let data: serde_json::Value =
            serde_json::from_str(&turbulence_data(&analysed_modules)).unwrap();

        assert_eq!(data[0]["name"], "Foo");
        assert_eq!(data[0]["x"], 1);
        assert_eq!(data[0]["y"], 2.0);
    }
}

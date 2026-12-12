//! `templates/layouts/application.html.erb` (`LAYOUT_TEMPLATE`).

use super::{HeaderLinks, Output, Page};
use crate::configuration::Configuration;

/// The layout around a page's body (`yield`).
pub fn render(
    page: &Page,
    header_links: Option<&HeaderLinks>,
    configuration: &Configuration,
    body: &[u8],
) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(body.len() + 4096);
    out.text("<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\">\n  <head>\n    <meta charset=\"utf-8\">\n    <meta http-equiv=\"X-UA-Compatible\" content=\"IE=edge\">\n    <title>Ruby Critic - Home</title>\n    <meta name=\"description\" content=\"\">\n    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\n    <!-- StyleSheets -->\n    <link href=\"");
    out.text(&page.asset_path("vendor/stylesheets/bootstrap.min.css"));
    out.text("\" media=\"screen, projection, print\" rel=\"stylesheet\" type=\"text/css\">\n    <link href=\"");
    out.text(&page.asset_path("vendor/stylesheets/font-awesome.min.css"));
    out.text("\" media=\"screen, projection, print\" rel=\"stylesheet\" type=\"text/css\">\n    <link href=\"");
    out.text(&page.asset_path("vendor/stylesheets/prettify.custom_theme.css"));
    out.text("\" media=\"screen, projection, print\" rel=\"stylesheet\" type=\"text/css\">\n    <link href=\"");
    out.text(&page.asset_path("stylesheets/application.css"));
    out.text("\" media=\"screen, projection, print\" rel=\"stylesheet\" type=\"text/css\">\n  </head>\n\n  <body>\n    <header class=\"navbar navbar-default navbar-fixed-top\">\n      <a href=\"#menu-toggle\" class=\"btn btn-default hidden-lg visible-sm-* hidden-md visible-xs-* pull-left\" id=\"menu-toggle\"><i class=\"fa fa-bars\" aria-hidden=\"true\"></i></a>\n      <a href=\"");
    out.text(&page.file_path("overview.html"));
    out.text("\"><img src=\"");
    out.text(&page.asset_path("images/logo.png"));
    out.text("\" alt=\"Ruby Critic Logo\" title=\"Ruby Critic Logo\" width=\"55\"><span class=\"logo\">RUBYCRITIC</span></a>\n      ");
    if configuration.compare_branches_mode() {
        let links = header_links.expect("set when comparing branches");
        out.text("\n        <ul class=\"nav navbar-nav navbar-right\">\n          <a href=\"");
        out.text(&links.base_path);
        out.text("\"><span class=\"branch\">");
        out.text(configuration.base_branch.as_deref().unwrap_or_default());
        out.text("</span></a>\n          <a href=\"");
        out.text(&links.feature_path);
        out.text("\"><span class=\"branch\">");
        out.text(configuration.feature_branch.as_deref().unwrap_or_default());
        out.text("</span></a>\n          <a href=\"");
        out.text(&links.build_path);
        out.text("\"><span class=\"branch\">Build</span></a>\n        </ul>\n      ");
    }
    out.text("\n    </header>\n    <div id=\"wrapper\">\n      <!-- Sidebar -->\n      <aside id=\"sidebar-wrapper\">\n        <ul class=\"sidebar-nav\">\n          <li class=\"sidebar-item\">\n            <a href=\"");
    out.text(&page.file_path("overview.html"));
    out.text("\" class=\"project-nav-item overview-nav\"><i class=\"fa fa-dashboard\"></i>Overview</a>\n          </li>\n          <li class=\"sidebar-item\">\n            <a href=\"");
    out.text(&page.file_path("code_index.html"));
    out.text("\" class=\"project-nav-item code-index-nav\"><i class=\"fa fa-code\"></i>Code</a>\n          </li>\n          <li class=\"sidebar-item\">\n            <a href=\"");
    out.text(&page.file_path("smells_index.html"));
    out.text("\" class=\"project-nav-item smells-index-nav\"><i class=\"fa fa-warning\"></i>Smells</a>\n          </li>\n          <li class=\"sidebar-item\">\n            <a href=\"");
    out.text(&page.file_path("simple_cov_index.html"));
    out.text("\" class=\"project-nav-item coverage-index-nav\"><i class=\"fa fa-umbrella\"></i>Coverage</a>\n          </li>\n        </ul>\n      </aside>\n      <!-- /#sidebar-wrapper -->\n      <div id=\"page-content-wrapper\">\n        <div class=\"container-fluid\">\n          ");
    out.extend_from_slice(body);
    out.text("\n        </div>\n      </div>\n    </div>\n\n    <!-- JavaScripts -->\n    <script src=\"");
    for (index, script) in [
        "vendor/javascripts/jquery.min.js",
        "vendor/javascripts/jquery.tablesorter.min.js",
        "vendor/javascripts/jquery.scrollTo.min.js",
        "vendor/javascripts/jquery.timeago.js",
        "vendor/javascripts/prettify.js",
        "vendor/javascripts/bootstrap.min.js",
        "javascripts/application.js",
        "vendor/javascripts/jquery.filtertable.min.js",
    ]
    .iter()
    .enumerate()
    {
        if index > 0 {
            out.text("\"></script>\n    <script src=\"");
        }
        out.text(&page.asset_path(script));
    }
    out.text("\"></script>\n  </body>\n</html>\n");
    out
}

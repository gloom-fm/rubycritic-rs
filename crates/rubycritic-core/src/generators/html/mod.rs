//! `Generator::HtmlReport`, `Generator::Html::Base` and `ViewHelpers`.
//!
//! The templates are rendered as ERB renders them without a trim mode:
//! the text around each `<% %>` tag, its indentation and newline included,
//! is kept.

mod assets;
mod code_file;
mod code_index;
mod layout;
mod overview;
mod simple_cov_index;
mod smells_index;

use std::path::Path;

use super::write_file;
use crate::browser;
use crate::configuration::Configuration;
use crate::core::{AnalysedModulesCollection, Location};
use crate::error::{Error, Result};
use crate::ruby_file::{expand_path, file_join, join, relative_path_from, sub_ext};

/// `HtmlReport.new(analysed_modules).generate_report`.
pub fn generate_report(
    analysed_modules: &AnalysedModulesCollection,
    configuration: &Configuration,
) -> Result<()> {
    // `generators`: every page is set up (and its header links checked
    // against the files that exist) before any is written.
    let overview = overview::Overview::new(analysed_modules, configuration);
    let code_index = code_index::CodeIndex::new(analysed_modules, configuration);
    let smells_index = smells_index::SmellsIndex::new(analysed_modules, configuration);
    let simple_cov_index = simple_cov_index::SimpleCovIndex::new(analysed_modules, configuration);
    let code_files: Vec<code_file::CodeFile> = analysed_modules
        .iter()
        .map(|analysed_module| code_file::CodeFile::new(analysed_module, configuration))
        .collect();

    write_page(&overview.page, &overview.render(configuration))?;
    write_page(&code_index.page, &code_index.render(configuration))?;
    write_page(&smells_index.page, &smells_index.render(configuration))?;
    write_page(
        &simple_cov_index.page,
        &simple_cov_index.render(configuration),
    )?;
    for code_file in &code_files {
        write_page(&code_file.page, &code_file.render(configuration)?)?;
    }
    copy_assets_to_report_directory(&configuration.root)?;

    let report_location = overview.page.file_href();
    println!("New critique at {report_location}");
    if !configuration.no_browser {
        browser::open(&report_location);
    }
    Ok(())
}

fn write_page(page: &Page, contents: &[u8]) -> Result<()> {
    write_file(&page.file_directory, &page.file_pathname(), contents)
}

/// `FileUtils.cp_r(ASSETS_DIR, Config.root)`: the assets under
/// `root/assets`.
fn copy_assets_to_report_directory(root: &str) -> Result<()> {
    for (path, contents) in assets::ASSETS {
        let target = Path::new(root).join("assets").join(path);
        let display = target.to_string_lossy().into_owned();
        if let Some(directory) = target.parent() {
            std::fs::create_dir_all(directory)
                .map_err(|error| Error::io(&error, "rb_dir_s_mkdir", &display))?;
        }
        std::fs::write(&target, contents)
            .map_err(|error| Error::io(&error, "rb_sysopen", &display))?;
    }
    Ok(())
}

/// Where a page is written, and what `ViewHelpers` makes its links
/// relative to (`Html::Base`).
#[derive(Clone, Debug)]
pub struct Page {
    /// `root_directory`: `Pathname.new(Config.root)`.
    root_directory: String,
    /// `file_directory`.
    file_directory: String,
    /// `file_name`.
    file_name: String,
}

impl Page {
    /// A page in the report's root directory.
    fn in_root(file_name: &str, configuration: &Configuration) -> Self {
        Page {
            root_directory: configuration.root.clone(),
            file_directory: configuration.root.clone(),
            file_name: file_name.to_string(),
        }
    }

    /// `file_pathname`: `File.join(file_directory, file_name)`.
    fn file_pathname(&self) -> String {
        file_join(&self.file_directory, &self.file_name)
    }

    /// `file_href`.
    fn file_href(&self) -> String {
        format!("file:///{}", self.file_pathname())
    }

    /// `relative_path(file)`: `(root_directory + file)` relative to
    /// `file_directory`.
    fn relative_path(&self, file: &str) -> String {
        relative_path_from(&join(&self.root_directory, file), &self.file_directory)
    }

    /// `asset_path(file)`.
    fn asset_path(&self, file: &str) -> String {
        self.relative_path(&format!("assets/{file}"))
    }

    /// `file_path(file)`.
    fn file_path(&self, file: &str) -> String {
        self.relative_path(file)
    }

    /// `smell_location_path(location)`: the line in the location's page;
    /// when comparing branches, the page in the feature branch's report.
    fn smell_location_path(&self, location: &Location, configuration: &Configuration) -> String {
        let smell_location = format!(
            "{}#L{}",
            sub_ext(&location.pathname, ".html"),
            location.line
        );
        if configuration.compare_branches_mode() {
            let feature_root_directory = configuration
                .feature_root_directory
                .as_deref()
                .expect("set when comparing branches");
            self.file_path(&format!(
                "{}/{smell_location}",
                expand_path(feature_root_directory)
            ))
        } else {
            self.file_path(&smell_location)
        }
    }

    /// `code_index_path(root_directory, file_name)`: the page in another
    /// report, or that report's overview when it has no such page.
    fn code_index_path(&self, root_directory: &str, file_name: &str) -> String {
        let root_directory_path = expand_path(root_directory);
        let mut index_path = format!("{root_directory_path}/{file_name}");
        if !Path::new(&index_path).exists() {
            index_path = format!("{root_directory_path}/overview.html");
        }
        self.file_path(&index_path)
    }

    /// `set_header_links`: the same page in the base branch's, the feature
    /// branch's and the comparison's reports.
    fn header_links(&self, file_name: &str, configuration: &Configuration) -> Option<HeaderLinks> {
        if !configuration.compare_branches_mode() {
            return None;
        }
        let directory =
            |directory: &Option<String>| directory.clone().expect("set when comparing branches");
        Some(HeaderLinks {
            base_path: self
                .code_index_path(&directory(&configuration.base_root_directory), file_name),
            feature_path: self
                .code_index_path(&directory(&configuration.feature_root_directory), file_name),
            build_path: self
                .code_index_path(&directory(&configuration.compare_root_directory), file_name),
        })
    }
}

/// `@base_path`, `@feature_path` and `@build_path`.
#[derive(Clone, Debug)]
pub struct HeaderLinks {
    base_path: String,
    feature_path: String,
    build_path: String,
}

/// The output of a template.
pub(crate) trait Output {
    fn text(&mut self, text: &str);
}

impl Output for Vec<u8> {
    fn text(&mut self, text: &str) {
        self.extend_from_slice(text.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `GeneratorDouble` of view_helpers_test.rb: a page for `file`,
    /// under `root_directory`.
    fn page(file: &str) -> Page {
        let root_directory = "root_directory".to_string();
        Page {
            file_directory: join(&root_directory, &crate::ruby_file::dirname(file)),
            root_directory,
            file_name: crate::ruby_file::basename(file).to_string(),
        }
    }

    #[test]
    fn file_path_in_the_root_directory_to_a_file_in_the_same_directory() {
        assert_eq!(page("foo.html").file_path("bar.html"), "bar.html");
    }

    #[test]
    fn file_path_in_the_root_directory_to_a_file_in_a_subdirectory() {
        assert_eq!(
            page("foo.html").file_path("subdirectory/bar.html"),
            "subdirectory/bar.html"
        );
    }

    #[test]
    fn asset_path_in_the_root_directory() {
        assert_eq!(
            page("foo.html").asset_path("stylesheets/application.css"),
            "assets/stylesheets/application.css"
        );
    }

    #[test]
    fn file_path_n_directories_deep_to_a_file_in_the_same_directory() {
        assert_eq!(
            page("lets/go/crazy/foo.html").file_path("lets/go/crazy/bar.html"),
            "bar.html"
        );
    }

    #[test]
    fn file_path_n_directories_deep_to_a_file_in_the_root_directory() {
        assert_eq!(
            page("lets/go/crazy/foo.html").file_path("bar.html"),
            "../../../bar.html"
        );
    }

    #[test]
    fn file_path_n_directories_deep_to_a_file_with_n_minus_1_directories_in_common() {
        assert_eq!(
            page("lets/go/crazy/foo.html").file_path("lets/go/home/bar.html"),
            "../home/bar.html"
        );
    }

    #[test]
    fn file_path_n_directories_deep_to_a_file_one_directory_deeper() {
        assert_eq!(
            page("lets/go/crazy/foo.html").file_path("lets/go/crazy/everybody/bar.html"),
            "everybody/bar.html"
        );
    }

    #[test]
    fn asset_path_n_directories_deep() {
        assert_eq!(
            page("lets/go/crazy/foo.html").asset_path("stylesheets/application.css"),
            "../../../assets/stylesheets/application.css"
        );
    }
}

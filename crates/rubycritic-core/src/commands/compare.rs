//! `Command::Compare` (and `Command::Ci`, which is the same): analyse the
//! base branch and the feature branch, report on the files that differ,
//! and fail when the score drops by more than the threshold.

use super::build_number_file;
use super::default::{self, report};
use super::status_reporter::StatusReporter;
use crate::analysers::{source_locator, source_locator_options};
use crate::configuration::Configuration;
use crate::core::AnalysedModulesCollection;
use crate::error::{Error, Result};
use crate::ruby_float::float_to_s;
use crate::source_control_systems::git;

/// Which branch is being analysed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Branch {
    Base,
    Feature,
}

pub struct Compare {
    paths: Vec<String>,
    original_config_root: String,
}

impl Compare {
    pub fn new(configuration: &mut Configuration) -> Result<Self> {
        let default = default::Default::new(configuration)?;
        Ok(Compare {
            paths: default.paths().to_vec(),
            original_config_root: configuration.root.clone(),
        })
    }

    pub fn execute(
        &mut self,
        configuration: &mut Configuration,
        status_reporter: &mut StatusReporter,
    ) -> Result<()> {
        if configuration.base_branch == configuration.feature_branch {
            return Err(Error::exception(
                "RuntimeError",
                "The branch you are on and are comparing with are the same.\n          Please switch to a different branch or choose a different branch to compare.",
            ));
        }
        self.compare_branches(configuration, status_reporter)?;
        status_reporter.set_score(
            configuration
                .feature_branch_score
                .expect("set by analyse_branch"),
        )
    }

    fn compare_branches(
        &mut self,
        configuration: &mut Configuration,
        status_reporter: &mut StatusReporter,
    ) -> Result<()> {
        build_number_file::update_build_number(&configuration.root)?;
        self.set_root_paths(configuration);
        let original_no_browser_config = configuration.no_browser;
        configuration.no_browser = true;
        self.analyse_branch(Branch::Base, configuration, status_reporter)?;
        self.analyse_branch(Branch::Feature, configuration, status_reporter)?;
        configuration.no_browser = original_no_browser_config;
        self.analyse_modified_files(configuration, status_reporter)?;
        compare_code_quality(configuration)
    }

    fn set_root_paths(&self, configuration: &mut Configuration) {
        configuration.base_root_directory =
            Some(self.branch_directory(Branch::Base, configuration));
        configuration.feature_root_directory =
            Some(self.branch_directory(Branch::Feature, configuration));
        configuration.compare_root_directory = Some(format!("{}/compare", configuration.root));
    }

    /// Switches to the branch and analyses its files.
    fn analyse_branch(
        &self,
        branch: Branch,
        configuration: &mut Configuration,
        status_reporter: &mut StatusReporter,
    ) -> Result<()> {
        git::switch_branch(branch_name(branch, configuration))?;
        let critic = default::critique(&self.paths, configuration)?;
        let score = critic.score();
        match branch {
            Branch::Base => configuration.base_branch_score = Some(score),
            Branch::Feature => configuration.feature_branch_score = Some(score),
        }
        let branch_directory = self.branch_directory(branch, configuration);
        configuration.set_root(&branch_directory);
        report(&critic, configuration, status_reporter)?;
        match branch {
            Branch::Base => configuration.base_branch_collection = Some(critic),
            Branch::Feature => configuration.feature_branch_collection = Some(critic),
        }
        Ok(())
    }

    /// Reports only the files that differ between the branches.
    fn analyse_modified_files(
        &self,
        configuration: &mut Configuration,
        status_reporter: &mut StatusReporter,
    ) -> Result<()> {
        let base_branch = configuration.base_branch.clone().unwrap_or_default();
        let feature_branch = configuration.feature_branch.clone().unwrap_or_default();
        let modified_paths = git::modified_files(&base_branch, &feature_branch)?;
        let feature_branch_collection = configuration
            .feature_branch_collection
            .as_ref()
            .expect("set by analyse_branch");
        let modified_files: Vec<_> = feature_branch_collection
            .iter()
            .filter(|analysed_module| {
                modified_paths
                    .iter()
                    .any(|path| path == analysed_module.path())
            })
            .cloned()
            .collect();
        let paths: Vec<String> = modified_files
            .iter()
            .map(|analysed_module| analysed_module.path().to_string())
            .collect();
        let analysed_modules = AnalysedModulesCollection::from_modules(
            &source_locator(&paths, &source_locator_options(configuration))?,
            &modified_files,
        );
        let compare_root_directory = configuration
            .compare_root_directory
            .clone()
            .expect("set by set_root_paths");
        configuration.set_root(&compare_root_directory);
        report(&analysed_modules, configuration, status_reporter)
    }

    fn branch_directory(&self, branch: Branch, configuration: &Configuration) -> String {
        format!(
            "{}/compare/{}",
            self.original_config_root,
            branch_name(branch, configuration)
        )
    }
}

fn branch_name(branch: Branch, configuration: &Configuration) -> &str {
    match branch {
        Branch::Base => configuration.base_branch.as_deref(),
        Branch::Feature => configuration.feature_branch.as_deref(),
    }
    .unwrap_or_default()
}

fn compare_code_quality(configuration: &Configuration) -> Result<()> {
    build_details(configuration)?;
    compare_threshold(configuration)
}

/// `build_details`: both scores in `build_details.txt`.
fn build_details(configuration: &Configuration) -> Result<()> {
    let details = format!(
        "Base branch ({}) score: {} \nFeature branch ({}) score: {} \n",
        configuration.base_branch.as_deref().unwrap_or_default(),
        float_to_s(
            configuration
                .base_branch_score
                .expect("set by analyse_branch")
        ),
        configuration.feature_branch.as_deref().unwrap_or_default(),
        float_to_s(
            configuration
                .feature_branch_score
                .expect("set by analyse_branch")
        ),
    );
    let compare_root_directory = configuration
        .compare_root_directory
        .as_deref()
        .expect("set by set_root_paths");
    let path = format!("{compare_root_directory}/build_details.txt");
    std::fs::write(&path, details).map_err(|error| Error::io(&error, "rb_sysopen", &path))
}

/// `compare_threshold`: aborts when the score dropped by more than the
/// threshold.
fn compare_threshold(configuration: &Configuration) -> Result<()> {
    if !mark_build_fail(configuration) {
        return Ok(());
    }
    let (base_score, feature_score) = scores(configuration);
    println!("Threshold: {}", configuration.threshold_score);
    println!(
        "Difference: {}",
        float_to_s((base_score - feature_score).abs())
    );
    Err(Error::Abort(
        "The score difference between the two branches is over the threshold.".to_string(),
    ))
}

/// `mark_build_fail?`.
fn mark_build_fail(configuration: &Configuration) -> bool {
    configuration.threshold_score >= 0 && threshold_reached(configuration)
}

/// `threshold_reached?`.
fn threshold_reached(configuration: &Configuration) -> bool {
    let (base_score, feature_score) = scores(configuration);
    (base_score - feature_score) > configuration.threshold_score as f64
}

fn scores(configuration: &Configuration) -> (f64, f64) {
    (
        configuration
            .base_branch_score
            .expect("set by analyse_branch"),
        configuration
            .feature_branch_score
            .expect("set by analyse_branch"),
    )
}

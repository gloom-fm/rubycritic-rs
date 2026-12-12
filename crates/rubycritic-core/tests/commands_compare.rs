//! Port of `test/lib/rubycritic/commands/compare_test.rb`. Ruby stubs
//! `Git.current_branch`, `Git.switch_branch`, `Git.modified_files`,
//! `Reporter.generate_report` and `build_details`; here a temporary git
//! repository has the branches `base_branch` and `feature_branch`, and the
//! reports are JSON, written under its `tmp/rubycritic`.

mod core_support;

use core_support::{commit, git, git_repository, parse_options, ChangedDirectory, TempDir};
use rubycritic_core::commands::compare::Compare;
use rubycritic_core::commands::status_reporter::StatusReporter;
use rubycritic_core::configuration::{Configuration, Mode};
use rubycritic_core::error::Error;
use rubycritic_core::reek_core::yaml::Value;

const SAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../test/samples");

fn sample(name: &str) -> String {
    std::fs::read_to_string(format!("{SAMPLES}/{name}")).expect("sample exists")
}

/// A repository on `feature_branch`, whose `compare_file.rb` is
/// `base_file` on `base_branch` and `feature_file` on `feature_branch`.
fn repository(base_file: &str, feature_file: &str) -> TempDir {
    let repository = git_repository("base_branch", &[("compare_file.rb", base_file)]);
    git(
        repository.path(),
        &["checkout", "--quiet", "-b", "feature_branch"],
    );
    commit(&repository, &[("compare_file.rb", feature_file)], "Feature");
    repository
}

/// `Config.set(options)` and `Compare.new(options).execute`.
fn compare(
    argv: &[&str],
    change: impl FnOnce(&mut Configuration),
) -> (Configuration, StatusReporter, Result<(), Error>) {
    let options = parse_options(argv);
    let mut configuration = Configuration::set(&options, &std::env::current_dir().unwrap())
        .expect("configuration is set");
    change(&mut configuration);
    let mut status_reporter = StatusReporter::new(options.minimum_score.clone());
    let result = Compare::new(&mut configuration)
        .and_then(|mut comparison| comparison.execute(&mut configuration, &mut status_reporter));
    (configuration, status_reporter, result)
}

#[test]
fn comparing_the_same_branches_aborts_with_the_error_message() {
    let repository = repository(
        &sample("base_branch_file.rb"),
        &sample("feature_branch_file.rb"),
    );
    let _directory = ChangedDirectory::to(repository.path());
    let (_, _, result) = compare(&["-b", "feature_branch", "-f", "json"], |_| {});
    assert_eq!(
        result,
        Err(Error::exception(
            "RuntimeError",
            "The branch you are on and are comparing with are the same.\n          Please switch to a different branch or choose a different branch to compare."
        ))
    );
}

#[test]
fn a_feature_branch_with_a_worse_score_aborts() {
    let repository = repository(
        &sample("base_branch_file.rb"),
        &sample("feature_branch_file.rb"),
    );
    let _directory = ChangedDirectory::to(repository.path());
    let (configuration, status_reporter, result) = compare(
        &[
            "-b",
            "base_branch",
            "-t",
            "0",
            "-f",
            "json",
            "compare_file.rb",
        ],
        |_| {},
    );

    assert_eq!(
        result,
        Err(Error::Abort(
            "The score difference between the two branches is over the threshold.".to_string()
        ))
    );
    let feature_branch_score = configuration.feature_branch_score.unwrap();
    assert_eq!(status_reporter.score, Some(feature_branch_score));
    assert_ne!(status_reporter.score, configuration.base_branch_score);
    assert_eq!(
        status_reporter.status_message,
        Some(format!(
            "Score: {}",
            rubycritic_core::ruby_float::float_to_s(feature_branch_score)
        ))
    );
}

#[test]
fn a_feature_branch_with_an_equal_score_outputs_the_score() {
    // Ruby copies the base branch's file for both branches; here the
    // feature branch only adds a comment.
    let base_file = sample("base_branch_file.rb");
    let repository = repository(&base_file, &format!("# Signup\n{base_file}"));
    let _directory = ChangedDirectory::to(repository.path());
    let (configuration, status_reporter, result) = compare(
        &[
            "-b",
            "feature_branch",
            "-t",
            "0",
            "-f",
            "json",
            "compare_file.rb",
        ],
        |configuration| {
            configuration.base_branch = Some("base_branch".to_string());
        },
    );

    assert_eq!(result, Ok(()));
    let feature_branch_score = configuration.feature_branch_score.unwrap();
    assert_eq!(status_reporter.score, Some(feature_branch_score));
    assert_eq!(status_reporter.score, configuration.base_branch_score);
    assert_eq!(
        status_reporter.status_message,
        Some(format!(
            "Score: {}",
            rubycritic_core::ruby_float::float_to_s(feature_branch_score)
        ))
    );
}

#[test]
fn the_branch_option_compares_with_the_current_branch() {
    let repository = repository(
        &sample("base_branch_file.rb"),
        &sample("feature_branch_file.rb"),
    );
    let _directory = ChangedDirectory::to(repository.path());
    let options = parse_options(&["-b", "base_branch", "-t", "10", "compare_file.rb"]);
    assert_eq!(options.base_branch, Value::Str("base_branch".to_string()));
    assert_eq!(options.feature_branch.as_deref(), Some("feature_branch"));
    assert_eq!(options.mode, Some(Mode::CompareBranches));
    assert_eq!(options.threshold_score, Value::Int(10));
}

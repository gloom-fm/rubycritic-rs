//! Port of `test/lib/rubycritic/commands/status_reporter_test.rb`.

use std::path::Path;

use rubycritic_core::cli::options;
use rubycritic_core::commands::status_reporter::{StatusReporter, SCORE_BELOW_MINIMUM, SUCCESS};

/// `StatusReporter.new(Cli::Options.new(argv).parse.to_h)`, without a
/// `.rubycritic.yml`.
fn reporter(words: &[&str]) -> StatusReporter {
    let argv = words.iter().map(|word| word.to_string()).collect();
    let options = options::parse(argv, false, Path::new("/nonexistent/.rubycritic.yml"))
        .expect("options parse");
    StatusReporter::new(options.minimum_score)
}

#[test]
fn has_a_default_with_default_options() {
    let reporter = reporter(&[]);
    assert_eq!(reporter.status, SUCCESS);
    assert_eq!(reporter.status_message, None);
}

#[test]
fn accepts_a_score_with_default_options() {
    let mut reporter = reporter(&[]);
    reporter.set_score(50.0).unwrap();
    assert_eq!(reporter.status, SUCCESS);
    assert_eq!(reporter.status_message.as_deref(), Some("Score: 50.0"));
}

#[test]
fn formats_the_score_with_default_options() {
    let mut reporter = reporter(&[]);
    reporter.set_score(98.95258620689656).unwrap();
    assert_eq!(reporter.status, SUCCESS);
    assert_eq!(reporter.status_message.as_deref(), Some("Score: 98.95"));
}

#[test]
fn has_a_default_with_a_minimum_score() {
    let reporter = reporter(&["-s", "99"]);
    assert_eq!(reporter.status, SUCCESS);
    assert_eq!(reporter.status_message, None);
}

#[test]
fn fails_when_the_score_is_below_the_minimum() {
    let mut reporter = reporter(&["-s", "99"]);
    reporter.set_score(98.0).unwrap();
    assert_eq!(reporter.status, SCORE_BELOW_MINIMUM);
    assert_eq!(
        reporter.status_message.as_deref(),
        Some("Score (98.0) is below the minimum 99.0")
    );
}

#[test]
fn formats_the_score_when_it_is_below_the_minimum() {
    let mut reporter = reporter(&["-s", "99"]);
    reporter.set_score(98.95258620689656).unwrap();
    assert_eq!(reporter.status, SCORE_BELOW_MINIMUM);
    assert_eq!(
        reporter.status_message.as_deref(),
        Some("Score (98.95) is below the minimum 99.0")
    );
}

#[test]
fn succeeds_when_the_score_equals_the_minimum() {
    let mut reporter = reporter(&["-s", "99"]);
    reporter.set_score(99.0).unwrap();
    assert_eq!(reporter.status, SUCCESS);
    assert_eq!(reporter.status_message.as_deref(), Some("Score: 99.0"));
}

#[test]
fn succeeds_when_the_score_is_above_the_minimum() {
    let mut reporter = reporter(&["-s", "99"]);
    reporter.set_score(100.0).unwrap();
    assert_eq!(reporter.status, SUCCESS);
    assert_eq!(reporter.status_message.as_deref(), Some("Score: 100.0"));
}

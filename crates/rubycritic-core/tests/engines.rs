//! The three engine crates build and run together in one binary.

use rubycritic_core::{flay_core, flog_core, reek_core};

const SOURCE: &[u8] =
    b"class Greeter\n  def greet(name)\n    puts \"Hello #{name}\" if name\n  end\nend\n";

#[test]
fn flog_scores_the_method() {
    let mut flog = flog_core::Flog::new();
    flog.merge(&flog_core::score_source(
        SOURCE,
        "greeter.rb",
        true,
        "3.4.0",
    ));
    flog.calculate_total_scores();
    assert_eq!(
        flog.each_by_score(None).first().map(|(label, _)| *label),
        Some("Greeter#greet")
    );
}

#[test]
fn flay_parses_the_file() {
    let parsed = flay_core::parse_source(SOURCE, "greeter.rb", "3.4.0");
    let mut flay = flay_core::Flay::new();
    flay.process_parsed(
        parsed,
        flay_core::ProcessOptions {
            mass_threshold: flay_core::DEFAULT_MASS,
            fuzzy: None,
        },
    );
    flay.analyze(false);
    assert!(flay.hashes().is_empty());
}

#[test]
fn reek_examines_the_file() {
    let configuration = reek_core::config::AppConfiguration::default();
    let directive = configuration
        .directive_for("greeter.rb")
        .expect("default directive");
    let smells =
        reek_core::examiner::examine(SOURCE, "greeter.rb", &directive, &[]).expect("examined");
    assert!(smells
        .iter()
        .any(|smell| smell.smell_type == "IrresponsibleModule"));
}

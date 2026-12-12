//! `Generator::ConsoleReport` and `Generator::Text::List`.

use super::sorted_modules;
use crate::core::{AnalysedModule, AnalysedModulesCollection, Rating};

/// `ConsoleReport.new(analysed_modules).generate_report`.
pub fn generate_report(analysed_modules: &AnalysedModulesCollection) {
    let rainbow_enabled = rainbow_enabled();
    let reports: Vec<String> = sorted_modules(analysed_modules)
        .into_iter()
        .map(|module| render(module, rainbow_enabled))
        .collect();
    let text = reports.join("\n");
    // `puts` adds a newline unless the text ends with one.
    if text.ends_with('\n') {
        print!("{text}");
    } else {
        println!("{text}");
    }
}

/// `templates/list.erb`.
fn render(analysed_module: &AnalysedModule, rainbow_enabled: bool) -> String {
    let rating = analysed_module.rating();
    let color = |text: &str| foreground(text, rating_color(rating), rainbow_enabled);
    let mut text = format!(
        "{}:\n  Rating:       {}\n  Churn:        {}\n  Complexity:   {}\n  Duplication:  {}\n  Smells:       {}\n",
        color(&analysed_module.name),
        color(rating.letter()),
        analysed_module.churn,
        crate::ruby_float::float_to_s(analysed_module.complexity),
        analysed_module.duplication,
        analysed_module.smells.len()
    );
    for smell in &analysed_module.smells {
        text.push_str(&format!("    * {}\n", smell.to_s()));
        for location in &smell.locations {
            text.push_str(&format!("      - {}\n", location.to_s()));
        }
    }
    text
}

/// `RATING_TO_COLOR`, as the SGR codes Rainbow writes: green, yellow, the
/// X11 colour orange in the 256-colour palette, and red.
fn rating_color(rating: Rating) -> &'static str {
    match rating {
        Rating::A | Rating::B => "32",
        Rating::C => "33",
        Rating::D => "38;5;214",
        Rating::F => "31",
    }
}

/// `Rainbow(text).foreground(color)`.
fn foreground(text: &str, codes: &str, rainbow_enabled: bool) -> String {
    if rainbow_enabled {
        format!("\x1b[{codes}m{text}\x1b[0m")
    } else {
        text.to_string()
    }
}

/// `Rainbow.enabled`: stdout and stderr are terminals and `TERM` is not
/// `dumb`, or `CLICOLOR_FORCE` is `1`.
fn rainbow_enabled() -> bool {
    if std::env::var("CLICOLOR_FORCE").as_deref() == Ok("1") {
        return true;
    }
    let terminals = unsafe { libc::isatty(1) == 1 && libc::isatty(2) == 1 };
    terminals && std::env::var("TERM").as_deref() != Ok("dumb")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Analyser, Location, Smell, SmellStatus};

    /// The module of console_report_test.rb: rated B, with churn 10,
    /// complexity 0, duplication 20 and one smell.
    fn analysed_module() -> AnalysedModule {
        let smell = Smell {
            context: "You".to_string(),
            cost: 3,
            locations: vec![Location::new(
                "test/lib/rubycritic/generators/console_report_test.rb",
                3,
            )],
            message: "Seriously, take a shower or something".to_string(),
            score: None,
            status: SmellStatus::New,
            smell_type: "SmellySmell".to_string(),
            analyser: Analyser::Reek,
        };
        AnalysedModule {
            name: "TestModule".to_string(),
            churn: 10,
            complexity: 0.0,
            duplication: 20,
            smells: vec![smell],
            ..AnalysedModule::new("test/lib/rubycritic/generators/console_report_test.rb")
        }
    }

    /// `output_contains?(*strs)`: a line has each text, in order.
    fn output_contains(output: &str, texts: &[&str]) -> bool {
        output.lines().any(|line| {
            let mut rest = line;
            texts.iter().all(|text| match rest.find(text) {
                Some(index) => {
                    rest = &rest[index + text.len()..];
                    true
                }
                None => false,
            })
        })
    }

    #[test]
    fn starts_the_report_with_the_module_name() {
        let output = render(&analysed_module(), false);
        assert!(output.lines().next().unwrap().contains("TestModule"));
    }

    #[test]
    fn includes_the_module_metrics_in_the_report() {
        let analysed_module = analysed_module();
        let output = render(&analysed_module, false);
        assert_eq!(analysed_module.rating(), Rating::from_cost(3.0));
        assert!(output_contains(
            &output,
            &["Rating", analysed_module.rating().letter()]
        ));
        assert!(output_contains(&output, &["Churn", "10"]));
        assert!(output_contains(&output, &["Complexity", "0"]));
        assert!(output_contains(&output, &["Duplication", "20"]));
        assert!(output_contains(&output, &["Smells", "1"]));
    }

    #[test]
    fn includes_the_smell_and_its_locations_in_the_report() {
        let analysed_module = analysed_module();
        let output = render(&analysed_module, false);
        for smell in &analysed_module.smells {
            assert!(
                output_contains(&output, &[&smell.to_s()]),
                "expected smell type and context to be reported"
            );
            for location in &smell.locations {
                assert!(
                    output_contains(&output, &[&location.to_s()]),
                    "expected all smell locations to be reported"
                );
            }
        }
    }
}

//! Port of `test/lib/rubycritic/core/analysed_module_test.rb`.

use rubycritic_core::core::{
    AnalysedModule, Analyser, ComplexityPerMethod, Location, Smell, SmellStatus,
};

fn smell(cost: i64, locations: Vec<Location>) -> Smell {
    Smell {
        context: String::new(),
        cost,
        locations,
        message: String::new(),
        score: None,
        status: SmellStatus::New,
        smell_type: String::new(),
        analyser: Analyser::Reek,
    }
}

#[test]
fn has_attribute_readers() {
    let analysed_module = AnalysedModule {
        name: "Foo".to_string(),
        churn: 1,
        complexity: 2.0,
        ..AnalysedModule::new("foo.rb")
    };
    assert_eq!(analysed_module.name, "Foo");
    assert_eq!(analysed_module.pathname, "foo.rb");
    assert_eq!(analysed_module.path(), "foo.rb");
    assert_eq!(analysed_module.smells, []);
    assert_eq!(analysed_module.churn, 1);
    assert_eq!(analysed_module.complexity, 2.0);
}

#[test]
fn cost_is_the_remediation_cost_of_fixing_the_analysed_module() {
    let analysed_module = AnalysedModule {
        smells: vec![smell(1, Vec::new()), smell(2, Vec::new())],
        complexity: 0.0,
        ..AnalysedModule::new("foo.rb")
    };
    assert_eq!(analysed_module.cost(), 3.0);
}

#[test]
fn complexity_per_method_is_a_placeholder_when_the_file_has_no_methods() {
    let analysed_module = AnalysedModule {
        complexity: 0.0,
        methods_count: 0,
        ..AnalysedModule::new("foo.rb")
    };
    assert_eq!(
        analysed_module.complexity_per_method(),
        ComplexityPerMethod::NotApplicable
    );
    assert_eq!(analysed_module.complexity_per_method().to_s(), "N/A");
}

#[test]
fn complexity_per_method_is_the_average_complexity_per_method() {
    let analysed_module = AnalysedModule {
        complexity: 10.0,
        methods_count: 2,
        ..AnalysedModule::new("foo.rb")
    };
    assert_eq!(
        analysed_module.complexity_per_method(),
        ComplexityPerMethod::Value(5.0)
    );
}

#[test]
fn smells_at_location_gives_the_smells_at_that_location() {
    let location = Location::with_line_text("./foo", "42");
    let smells = vec![smell(0, vec![location.clone()])];
    let analysed_module = AnalysedModule {
        smells: smells.clone(),
        ..AnalysedModule::new("foo.rb")
    };
    assert_eq!(
        analysed_module.smells_at_location(&location),
        smells.iter().collect::<Vec<_>>()
    );
}

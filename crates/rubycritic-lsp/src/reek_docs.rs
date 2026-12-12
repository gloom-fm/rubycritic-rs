//! Reek's documentation page for each smell, copied from Reek 6.5.0's
//! `docs/` (see `reek_docs/README.md`).

/// Where the pages' relative links (`](Basic-Smell-Options.md)`) point.
const DOCS_URL: &str = "https://github.com/troessner/reek/blob/v6.5.0/docs/";

/// Each detector's `smell_type` and its page.
const PAGES: [(&str, &str); 29] = [
    ("Attribute", include_str!("reek_docs/Attribute.md")),
    (
        "BooleanParameter",
        include_str!("reek_docs/Boolean-Parameter.md"),
    ),
    ("ClassVariable", include_str!("reek_docs/Class-Variable.md")),
    (
        "ControlParameter",
        include_str!("reek_docs/Control-Parameter.md"),
    ),
    ("DataClump", include_str!("reek_docs/Data-Clump.md")),
    (
        "DuplicateMethodCall",
        include_str!("reek_docs/Duplicate-Method-Call.md"),
    ),
    ("FeatureEnvy", include_str!("reek_docs/Feature-Envy.md")),
    (
        "InstanceVariableAssumption",
        include_str!("reek_docs/Instance-Variable-Assumption.md"),
    ),
    (
        "IrresponsibleModule",
        include_str!("reek_docs/Irresponsible-Module.md"),
    ),
    (
        "LongParameterList",
        include_str!("reek_docs/Long-Parameter-List.md"),
    ),
    (
        "LongYieldList",
        include_str!("reek_docs/Long-Yield-List.md"),
    ),
    (
        "ManualDispatch",
        include_str!("reek_docs/Manual-Dispatch.md"),
    ),
    (
        "MissingSafeMethod",
        include_str!("reek_docs/Missing-Safe-Method.md"),
    ),
    (
        "ModuleInitialize",
        include_str!("reek_docs/Module-Initialize.md"),
    ),
    (
        "NestedIterators",
        include_str!("reek_docs/Nested-Iterators.md"),
    ),
    ("NilCheck", include_str!("reek_docs/Nil-Check.md")),
    (
        "RepeatedConditional",
        include_str!("reek_docs/Repeated-Conditional.md"),
    ),
    (
        "SubclassedFromCoreClass",
        include_str!("reek_docs/Subclassed-From-Core-Class.md"),
    ),
    (
        "TooManyConstants",
        include_str!("reek_docs/Too-Many-Constants.md"),
    ),
    (
        "TooManyInstanceVariables",
        include_str!("reek_docs/Too-Many-Instance-Variables.md"),
    ),
    (
        "TooManyMethods",
        include_str!("reek_docs/Too-Many-Methods.md"),
    ),
    (
        "TooManyStatements",
        include_str!("reek_docs/Too-Many-Statements.md"),
    ),
    (
        "UncommunicativeMethodName",
        include_str!("reek_docs/Uncommunicative-Method-Name.md"),
    ),
    (
        "UncommunicativeModuleName",
        include_str!("reek_docs/Uncommunicative-Module-Name.md"),
    ),
    (
        "UncommunicativeParameterName",
        include_str!("reek_docs/Uncommunicative-Parameter-Name.md"),
    ),
    (
        "UncommunicativeVariableName",
        include_str!("reek_docs/Uncommunicative-Variable-Name.md"),
    ),
    (
        "UnusedParameters",
        include_str!("reek_docs/Unused-Parameters.md"),
    ),
    (
        "UnusedPrivateMethod",
        include_str!("reek_docs/Unused-Private-Method.md"),
    ),
    (
        "UtilityFunction",
        include_str!("reek_docs/Utility-Function.md"),
    ),
];

/// The page for `smell_type`, with its relative links pointing at
/// [`DOCS_URL`]. `None` when Reek has no detector of that name.
pub fn page(smell_type: &str) -> Option<String> {
    PAGES
        .iter()
        .find(|(name, _)| *name == smell_type)
        .map(|(_, page)| {
            page.replace("](", &format!("]({DOCS_URL}"))
                .replace(&format!("]({DOCS_URL}http"), "](http")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reek_detector_has_a_page() {
        let missing: Vec<&str> = reek_core::detectors::DETECTORS
            .iter()
            .map(|detector| detector.smell_type)
            .filter(|smell_type| page(smell_type).is_none())
            .collect();
        assert!(missing.is_empty(), "no page for {missing:?}");
    }

    #[test]
    fn relative_links_point_at_reeks_docs() {
        let page = page("IrresponsibleModule").unwrap();

        assert!(page.starts_with("# Irresponsible Module\n"));
        assert!(page.contains(
            "](https://github.com/troessner/reek/blob/v6.5.0/docs/Basic-Smell-Options.md)"
        ));
        assert!(page.contains(
            "](https://blog.codinghorror.com/code-tells-you-how-comments-tell-you-why/)"
        ));
    }

    #[test]
    fn an_unknown_smell_has_no_page() {
        assert_eq!(page("HighComplexity"), None);
    }
}

//! The crate's authored documentation, `docs/SMELL_TYPE.md` pair per
//! smell: the hover page (`smell/`, what the smell means) and the
//! remediation page (`remediation/`, how to fix it) — see `docs/README.md`.
//!
//! The vendored copies of Reek's pages stay in `reek_docs.rs`.

/// `(smell_type, hover page, remediation page)`, one entry per detector of
/// `reek_core` (`reek_docs.rs` lists them), `None` while a smell's pages are
/// unwritten.
const REGISTRY: [(&str, Option<&str>, Option<&str>); 29] = [
    ("Attribute", None, None),
    ("BooleanParameter", None, None),
    ("ClassVariable", None, None),
    ("ControlParameter", None, None),
    ("DataClump", None, None),
    ("DuplicateMethodCall", None, None),
    (
        "FeatureEnvy",
        Some(include_str!("docs/smell/FeatureEnvy.md")),
        Some(include_str!("docs/remediation/FeatureEnvy.md")),
    ),
    ("InstanceVariableAssumption", None, None),
    ("IrresponsibleModule", None, None),
    ("LongParameterList", None, None),
    ("LongYieldList", None, None),
    ("ManualDispatch", None, None),
    ("MissingSafeMethod", None, None),
    ("ModuleInitialize", None, None),
    ("NestedIterators", None, None),
    (
        "NilCheck",
        Some(include_str!("docs/smell/NilCheck.md")),
        Some(include_str!("docs/remediation/NilCheck.md")),
    ),
    ("RepeatedConditional", None, None),
    ("SubclassedFromCoreClass", None, None),
    ("TooManyConstants", None, None),
    ("TooManyInstanceVariables", None, None),
    ("TooManyMethods", None, None),
    ("TooManyStatements", None, None),
    ("UncommunicativeMethodName", None, None),
    ("UncommunicativeModuleName", None, None),
    ("UncommunicativeParameterName", None, None),
    ("UncommunicativeVariableName", None, None),
    ("UnusedParameters", None, None),
    ("UnusedPrivateMethod", None, None),
    ("UtilityFunction", None, None),
];

/// The hover page for `smell_type`. `None` while its page is unwritten and
/// for a name Reek has no detector for.
pub fn smell_page(smell_type: &str) -> Option<&'static str> {
    REGISTRY
        .iter()
        .find(|(name, _, _)| *name == smell_type)
        .and_then(|(_, page, _)| *page)
}

/// The remediation page for `smell_type`. `None` while its page is
/// unwritten and for a name Reek has no detector for. Code actions will
/// consume it when they land; hover keeps it alive in tests until then.
#[cfg_attr(not(test), expect(dead_code))]
pub fn remediation(smell_type: &str) -> Option<&'static str> {
    REGISTRY
        .iter()
        .find(|(name, _, _)| *name == smell_type)
        .and_then(|(_, _, page)| *page)
}

#[cfg(test)]
mod tests {
    use super::*;
    use reek_core::detectors::DETECTORS;

    #[test]
    fn every_detector_is_in_the_registry() {
        let missing: Vec<&str> = DETECTORS
            .iter()
            .map(|detector| detector.smell_type)
            .filter(|smell_type| !REGISTRY.iter().any(|(name, _, _)| name == smell_type))
            .collect();
        assert!(missing.is_empty(), "no registry entry for {missing:?}");
    }

    #[test]
    fn pages_are_clean_markdown() {
        for (name, hover, remediation) in REGISTRY {
            for (kind, page) in [(".hover", hover), (".remediation", remediation)] {
                let Some(page) = page else { continue };
                let bad_lines: Vec<usize> = page
                    .lines()
                    .enumerate()
                    .filter(|(_, line)| {
                        line.trim_end() != *line || line.trim_start().starts_with('<')
                    })
                    .map(|(index, _)| index + 1)
                    .collect();
                assert!(
                    bad_lines.is_empty(),
                    "{name}_{kind}: bad lines {bad_lines:?}"
                );
            }
        }
    }

    #[test]
    fn a_detector_with_uwritten_pages_has_none() {
        assert_eq!(smell_page("IrresponsibleModule"), None);
        assert_eq!(remediation("IrresponsibleModule"), None);
    }

    #[test]
    fn a_detector_with_written_pages_has_both() {
        assert!(smell_page("FeatureEnvy")
            .unwrap()
            .starts_with("Feature Envy describes"));
        assert!(smell_page("NilCheck")
            .unwrap()
            .starts_with("A Nil Check is a type check"));
        assert!(remediation("FeatureEnvy")
            .unwrap()
            .starts_with("# Fixing Feature Envy"));
        assert!(remediation("NilCheck")
            .unwrap()
            .starts_with("# Fixing Nil Check"));
    }

    #[test]
    fn an_unknown_smell_has_no_page() {
        assert_eq!(smell_page("HighComplexity"), None);
        assert_eq!(remediation("HighComplexity"), None);
    }
}

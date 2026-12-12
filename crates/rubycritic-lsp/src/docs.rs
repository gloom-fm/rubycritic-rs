//! The crate's authored documentation, `docs/SMELL_TYPE.md` pair per
//! smell: the hover page (`smell/`, what the smell means) and the
//! remediation page (`remediation/`, how to fix it) — see `docs/README.md`.

/// `(smell_type, hover page, remediation page)`, one entry per detector of
/// `reek_core`, each page in `docs/`.
const REGISTRY: [(&str, &str, &str); 29] = [
    (
        "Attribute",
        include_str!("docs/smell/Attribute.md"),
        include_str!("docs/remediation/Attribute.md"),
    ),
    (
        "BooleanParameter",
        include_str!("docs/smell/BooleanParameter.md"),
        include_str!("docs/remediation/BooleanParameter.md"),
    ),
    (
        "ClassVariable",
        include_str!("docs/smell/ClassVariable.md"),
        include_str!("docs/remediation/ClassVariable.md"),
    ),
    (
        "ControlParameter",
        include_str!("docs/smell/ControlParameter.md"),
        include_str!("docs/remediation/ControlParameter.md"),
    ),
    (
        "DataClump",
        include_str!("docs/smell/DataClump.md"),
        include_str!("docs/remediation/DataClump.md"),
    ),
    (
        "DuplicateMethodCall",
        include_str!("docs/smell/DuplicateMethodCall.md"),
        include_str!("docs/remediation/DuplicateMethodCall.md"),
    ),
    (
        "FeatureEnvy",
        include_str!("docs/smell/FeatureEnvy.md"),
        include_str!("docs/remediation/FeatureEnvy.md"),
    ),
    (
        "InstanceVariableAssumption",
        include_str!("docs/smell/InstanceVariableAssumption.md"),
        include_str!("docs/remediation/InstanceVariableAssumption.md"),
    ),
    (
        "IrresponsibleModule",
        include_str!("docs/smell/IrresponsibleModule.md"),
        include_str!("docs/remediation/IrresponsibleModule.md"),
    ),
    (
        "LongParameterList",
        include_str!("docs/smell/LongParameterList.md"),
        include_str!("docs/remediation/LongParameterList.md"),
    ),
    (
        "LongYieldList",
        include_str!("docs/smell/LongYieldList.md"),
        include_str!("docs/remediation/LongYieldList.md"),
    ),
    (
        "ManualDispatch",
        include_str!("docs/smell/ManualDispatch.md"),
        include_str!("docs/remediation/ManualDispatch.md"),
    ),
    (
        "MissingSafeMethod",
        include_str!("docs/smell/MissingSafeMethod.md"),
        include_str!("docs/remediation/MissingSafeMethod.md"),
    ),
    (
        "ModuleInitialize",
        include_str!("docs/smell/ModuleInitialize.md"),
        include_str!("docs/remediation/ModuleInitialize.md"),
    ),
    (
        "NestedIterators",
        include_str!("docs/smell/NestedIterators.md"),
        include_str!("docs/remediation/NestedIterators.md"),
    ),
    (
        "NilCheck",
        include_str!("docs/smell/NilCheck.md"),
        include_str!("docs/remediation/NilCheck.md"),
    ),
    (
        "RepeatedConditional",
        include_str!("docs/smell/RepeatedConditional.md"),
        include_str!("docs/remediation/RepeatedConditional.md"),
    ),
    (
        "SubclassedFromCoreClass",
        include_str!("docs/smell/SubclassedFromCoreClass.md"),
        include_str!("docs/remediation/SubclassedFromCoreClass.md"),
    ),
    (
        "TooManyConstants",
        include_str!("docs/smell/TooManyConstants.md"),
        include_str!("docs/remediation/TooManyConstants.md"),
    ),
    (
        "TooManyInstanceVariables",
        include_str!("docs/smell/TooManyInstanceVariables.md"),
        include_str!("docs/remediation/TooManyInstanceVariables.md"),
    ),
    (
        "TooManyMethods",
        include_str!("docs/smell/TooManyMethods.md"),
        include_str!("docs/remediation/TooManyMethods.md"),
    ),
    (
        "TooManyStatements",
        include_str!("docs/smell/TooManyStatements.md"),
        include_str!("docs/remediation/TooManyStatements.md"),
    ),
    (
        "UncommunicativeMethodName",
        include_str!("docs/smell/UncommunicativeMethodName.md"),
        include_str!("docs/remediation/UncommunicativeMethodName.md"),
    ),
    (
        "UncommunicativeModuleName",
        include_str!("docs/smell/UncommunicativeModuleName.md"),
        include_str!("docs/remediation/UncommunicativeModuleName.md"),
    ),
    (
        "UncommunicativeParameterName",
        include_str!("docs/smell/UncommunicativeParameterName.md"),
        include_str!("docs/remediation/UncommunicativeParameterName.md"),
    ),
    (
        "UncommunicativeVariableName",
        include_str!("docs/smell/UncommunicativeVariableName.md"),
        include_str!("docs/remediation/UncommunicativeVariableName.md"),
    ),
    (
        "UnusedParameters",
        include_str!("docs/smell/UnusedParameters.md"),
        include_str!("docs/remediation/UnusedParameters.md"),
    ),
    (
        "UnusedPrivateMethod",
        include_str!("docs/smell/UnusedPrivateMethod.md"),
        include_str!("docs/remediation/UnusedPrivateMethod.md"),
    ),
    (
        "UtilityFunction",
        include_str!("docs/smell/UtilityFunction.md"),
        include_str!("docs/remediation/UtilityFunction.md"),
    ),
];

/// The hover page for `smell_type`. `None` for a name Reek has no detector
/// for.
pub fn smell_page(smell_type: &str) -> Option<&'static str> {
    REGISTRY
        .iter()
        .find(|(name, _, _)| *name == smell_type)
        .map(|(_, page, _)| *page)
}

/// The remediation page for `smell_type`. `None` for a name Reek has no
/// detector for. Code actions will consume it when they land; hover keeps
/// it alive in tests until then.
#[cfg_attr(not(test), expect(dead_code))]
pub fn remediation(smell_type: &str) -> Option<&'static str> {
    REGISTRY
        .iter()
        .find(|(name, _, _)| *name == smell_type)
        .map(|(_, _, page)| *page)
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
    fn every_detector_has_both_pages() {
        for (name, hover, remediation) in REGISTRY {
            assert!(
                !hover.starts_with('#'),
                "{name}: its hover page starts with a heading"
            );
            assert!(
                remediation.starts_with("# Fixing "),
                "{name}: remediation page broken"
            );
        }
    }

    #[test]
    fn an_unknown_smell_has_no_page() {
        assert_eq!(smell_page("HighComplexity"), None);
        assert_eq!(remediation("HighComplexity"), None);
    }
}

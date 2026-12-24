//! A requirement usage keeps its `redefines` clause.
//!
//! `requirement massReq :>> massReq { … }` and `requirement redefines massReq { … }` narrow a
//! requirement the enclosing one inherits (the shape the OMG Annex A vehicle model uses under
//! `satisfy`). The usage header carried the clause, but `RequirementUsage` had no field for it, so it
//! was dropped: Spec42 saw no redefinition, could not find the features the redefined requirement
//! provides, and the formatter deleted the clause on a reformat.

use sysml_v2_parser::ast::{
    PackageBodyElement, RequirementDefBodyElement, RootElement, SubsettingKind,
};
use sysml_v2_parser::{emit_sysml, parse};

fn nested_usage_redefines(source: &str) -> Option<SubsettingKind> {
    let root = parse(source).expect("parse");
    let package = root
        .elements
        .iter()
        .find_map(|element| match &element.value {
            RootElement::Package(package) => Some(package),
            _ => None,
        })
        .expect("package");
    let outer = match &package.value.body {
        sysml_v2_parser::ast::PackageBody::Brace { elements, .. } => elements
            .iter()
            .filter_map(|element| match &element.value {
                PackageBodyElement::RequirementUsage(usage) if usage.value.name.is_some() => {
                    Some(usage)
                }
                _ => None,
            })
            .next_back()
            .expect("outer requirement usage"),
        _ => panic!("package body"),
    };
    match &outer.value.body {
        sysml_v2_parser::ast::RequirementDefBody::Brace { elements, .. } => elements
            .iter()
            .find_map(|element| match &element.value {
                RequirementDefBodyElement::RequirementUsage(inner) => Some(inner),
                _ => None,
            })
            .expect("nested requirement usage")
            .value
            .redefines
            .as_ref()
            .map(|relationship| relationship.value.kind),
        _ => panic!("requirement body"),
    }
}

const OPERATOR: &str = "package P {\n    requirement def Spec { requirement r { attribute own; } }\n    requirement s : Spec {\n        requirement r :>> r { attribute :>> own = 1; }\n    }\n}\n";
const KEYWORD: &str = "package P {\n    requirement def Spec { requirement r { attribute own; } }\n    requirement s : Spec {\n        requirement redefines r { attribute :>> own = 1; }\n    }\n}\n";

#[test]
fn the_operator_spelling_is_kept() {
    assert_eq!(
        nested_usage_redefines(OPERATOR),
        Some(SubsettingKind::Redefines)
    );
}

#[test]
fn the_keyword_spelling_is_kept() {
    assert_eq!(
        nested_usage_redefines(KEYWORD),
        Some(SubsettingKind::Redefines)
    );
}

#[test]
fn a_plain_nested_requirement_redefines_nothing() {
    let source =
        "package P {\n    requirement s {\n        requirement r { attribute own; }\n    }\n}\n";
    assert_eq!(nested_usage_redefines(source), None);
}

#[test]
fn formatting_keeps_the_clause_and_reparses_identically() {
    for source in [OPERATOR, KEYWORD] {
        let parsed = parse(source).expect("parse original");
        let emitted = emit_sysml(&parsed).expect("emit");
        assert!(
            emitted.contains(":>> r") || emitted.contains("redefines r"),
            "the clause was dropped:\n{emitted}"
        );
        let reparsed = parse(&emitted)
            .unwrap_or_else(|error| panic!("reparse of emitted text failed: {error}\n{emitted}"));
        assert_eq!(
            parsed.normalize_for_test_comparison(),
            reparsed.normalize_for_test_comparison(),
            "roundtrip AST mismatch; emitted:\n{emitted}"
        );
        assert_eq!(
            nested_usage_redefines(&emitted),
            Some(SubsettingKind::Redefines)
        );
    }
}

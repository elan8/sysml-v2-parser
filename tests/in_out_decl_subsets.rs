//! A directed parameter may carry both a typing and a subsetting (elan8/spec42#698).
//!
//! `in value : AccelerationValue :> ISQ::acceleration;` was read up to the typing, after which the
//! declaration did not close, so the whole parameter ended in `recovered_state_body_element` or
//! `recovered_action_body_element`. Both clauses are one `FeatureSpecializationPart`, in any order.

use sysml_v2_parser::ast::{
    ActionDefBody, ActionDefBodyElement, InOutDecl, PackageBody, PackageBodyElement, RootElement,
    StateDefBody, StateDefBodyElement,
};
use sysml_v2_parser::{emit_sysml, parse};

fn source(owner: &str, parameter: &str) -> String {
    format!(
        "package P {{\n    attribute base : Real;\n    attribute other : Real;\n    {owner} def D {{\n        {parameter}\n    }}\n}}\n"
    )
}

/// `(typed, number of subsetted features, number of redefined features, has a value)`.
type Shape = (bool, usize, usize, bool);

fn shape_of(declaration: &InOutDecl) -> Shape {
    (
        declaration.type_name.is_some(),
        declaration
            .subsets
            .as_ref()
            .map_or(0, |clause| clause.value.target.len()),
        declaration
            .redefines
            .as_ref()
            .map_or(0, |clause| clause.value.target.len()),
        declaration.value.is_some(),
    )
}

fn parameter_shape(source: &str) -> Shape {
    let root = parse(source).unwrap_or_else(|error| panic!("{error}\n{source}"));
    let RootElement::Package(package) = &root.elements[0].value else {
        panic!("package")
    };
    let PackageBody::Brace { elements, .. } = &package.value.body else {
        panic!("package body")
    };
    elements
        .iter()
        .find_map(|element| match &element.value {
            PackageBodyElement::ActionDef(action) => {
                let ActionDefBody::Brace { elements, .. } = &action.value.body else {
                    panic!("action body")
                };
                elements.iter().find_map(|element| match &element.value {
                    ActionDefBodyElement::InOutDecl(declaration) => {
                        Some(shape_of(&declaration.value))
                    }
                    _ => None,
                })
            }
            PackageBodyElement::StateDef(state) => {
                let StateDefBody::Brace { elements, .. } = &state.value.body else {
                    panic!("state body")
                };
                elements.iter().find_map(|element| match &element.value {
                    StateDefBodyElement::InOutDecl(declaration) => {
                        Some(shape_of(&declaration.value))
                    }
                    _ => None,
                })
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no directed parameter was parsed:\n{source}"))
}

#[test]
fn a_typing_and_a_subsetting_are_one_declaration_in_either_order() {
    for owner in ["action", "state"] {
        for (parameter, expected) in [
            ("in x : Real :> base;", (true, 1, 0, false)),
            ("out x : Real subsets base;", (true, 1, 0, false)),
            ("inout x : Real :> base, other;", (true, 2, 0, false)),
            ("in x :> base : Real;", (true, 1, 0, false)),
            ("in x : Real[0..*] :> base;", (true, 1, 0, false)),
            ("in x[0..*] : Real :> base;", (true, 1, 0, false)),
            ("in x : Real :> base = 1.0;", (true, 1, 0, true)),
            ("in x : Real :> base :>> other;", (true, 1, 1, false)),
            ("in x : Real :>> other :> base;", (true, 1, 1, false)),
        ] {
            assert_eq!(
                parameter_shape(&source(owner, parameter)),
                expected,
                "{owner}: {parameter}"
            );
        }
    }
}

#[test]
fn the_lone_forms_keep_their_shape() {
    for (parameter, expected) in [
        ("in x;", (false, 0, 0, false)),
        ("in x : Real;", (true, 0, 0, false)),
        ("in x :> base;", (false, 1, 0, false)),
        ("in x : Real :>> other;", (true, 0, 1, false)),
        ("in x :>> other : Real;", (true, 0, 1, false)),
    ] {
        assert_eq!(
            parameter_shape(&source("action", parameter)),
            expected,
            "{parameter}"
        );
    }
}

#[test]
fn a_subsetting_without_a_target_is_still_an_error() {
    assert!(parse(&source("action", "in x : Real :> ;")).is_err());
}

#[test]
fn formatting_keeps_both_clauses_and_reparses_identically() {
    for parameter in [
        "in x : Real :> base;",
        "in x : Real[0..*] :> base, other;",
        "in x : Real :> base = 1.0;",
        "in x : Real :> base :>> other;",
    ] {
        let source = source("action", parameter);
        let parsed = parse(&source).expect("parse original");
        let emitted = emit_sysml(&parsed).expect("emit");
        let reparsed = parse(&emitted)
            .unwrap_or_else(|error| panic!("reparse of emitted text failed: {error}\n{emitted}"));
        assert_eq!(
            parsed.normalize_for_test_comparison(),
            reparsed.normalize_for_test_comparison(),
            "roundtrip AST mismatch; emitted:\n{emitted}"
        );
    }
}

/// The formatter writes the typing first, so the other order changes once and is then stable.
#[test]
fn a_subsetting_written_first_is_formatted_after_the_typing() {
    let emitted = emit_sysml(&parse(&source("action", "in x :> base : Real;")).expect("parse"))
        .expect("emit");
    assert!(emitted.contains("in x : Real :> base;"), "{emitted}");
    assert_eq!(
        emitted,
        emit_sysml(&parse(&emitted).expect("reparse")).expect("emit again")
    );
}

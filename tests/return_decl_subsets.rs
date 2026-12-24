//! A `return` parameter may carry both a typing and a subsetting.
//!
//! `return y : Real :> base = 2 * x;` is accepted by the OMG Pilot. The declaration had one slot
//! for "the thing after the colon", so a typing together with a subsetting, in either order, ended
//! in `recovered_calc_body_element`. The lone forms keep their shape: `return y : Real = ...` is a
//! typing and `return y :> base = ...` is a subsetting held in `type_name` with `is_subsetting`.

use sysml_v2_parser::ast::{
    CalcDefBody, CalcDefBodyElement, PackageBody, PackageBodyElement, RootElement,
};
use sysml_v2_parser::{emit_sysml, parse};

fn calc_source(return_line: &str) -> String {
    format!(
        "package P {{\n    private import ScalarValues::*;\n    calc def Double {{\n        in x : Real;\n        {return_line}\n    }}\n    attribute base : Real;\n}}\n"
    )
}

/// `(has type_name, is_subsetting, has subsets)` of the calc definition's `return`.
fn return_shape(source: &str) -> (bool, bool, bool) {
    let root = parse(source).unwrap_or_else(|error| panic!("{error}\n{source}"));
    let RootElement::Package(package) = &root.elements[0].value else {
        panic!("package")
    };
    let PackageBody::Brace { elements, .. } = &package.value.body else {
        panic!("package body")
    };
    let calc = elements
        .iter()
        .find_map(|element| match &element.value {
            PackageBodyElement::CalcDef(calc) => Some(calc),
            _ => None,
        })
        .expect("calc def");
    let CalcDefBody::Brace { elements, .. } = &calc.value.body else {
        panic!("calc body")
    };
    elements
        .iter()
        .find_map(|element| match &element.value {
            CalcDefBodyElement::ReturnDecl(ret) => Some((
                ret.value.type_name.is_some(),
                ret.value.is_subsetting,
                ret.value.subsets.is_some(),
            )),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the return was not parsed as a ReturnDecl:\n{source}"))
}

#[test]
fn a_typing_then_a_subsetting_is_one_declaration() {
    assert_eq!(
        return_shape(&calc_source("return y : Real :> base = 2 * x;")),
        (true, false, true)
    );
}

#[test]
fn the_keyword_spelling_of_the_subsetting_is_accepted() {
    assert_eq!(
        return_shape(&calc_source("return y : Real subsets base = 2 * x;")),
        (true, false, true)
    );
}

#[test]
fn a_subsetting_then_a_typing_is_one_declaration() {
    assert_eq!(
        return_shape(&calc_source("return y :> base : Real = 2 * x;")),
        (true, false, true)
    );
}

#[test]
fn the_combination_without_a_value_is_accepted() {
    assert_eq!(
        return_shape(&calc_source("return y : Real :> base;")),
        (true, false, true)
    );
}

#[test]
fn the_lone_forms_keep_their_shape() {
    assert_eq!(
        return_shape(&calc_source("return y : Real = 2 * x;")),
        (true, false, false)
    );
    assert_eq!(
        return_shape(&calc_source("return y :> base = 2 * x;")),
        (true, true, false)
    );
}

#[test]
fn formatting_keeps_both_clauses_and_reparses_identically() {
    let source = calc_source("return y : Real :> base = 2 * x;");
    let parsed = parse(&source).expect("parse original");
    let emitted = emit_sysml(&parsed).expect("emit");
    let reparsed = parse(&emitted)
        .unwrap_or_else(|error| panic!("reparse of emitted text failed: {error}\n{emitted}"));
    assert_eq!(
        parsed.normalize_for_test_comparison(),
        reparsed.normalize_for_test_comparison(),
        "roundtrip AST mismatch; emitted:\n{emitted}"
    );
    assert_eq!(return_shape(&emitted), (true, false, true));
}

/// Written the other way round, the formatter puts the typing first (the canonical order), so the
/// text changes once and is then stable. Reference numbering follows source order, which is why
/// this is not an AST equality check.
#[test]
fn a_subsetting_written_first_is_formatted_with_the_typing_first_and_then_stays() {
    let source = calc_source("return y :> base : Real = 2 * x;");
    let emitted = emit_sysml(&parse(&source).expect("parse original")).expect("emit");
    assert!(
        emitted.contains("return y : Real :> base = 2 * x;"),
        "a clause was dropped or reordered unexpectedly:\n{emitted}"
    );
    assert_eq!(return_shape(&emitted), (true, false, true));
    let again = emit_sysml(&parse(&emitted).expect("reparse")).expect("emit again");
    assert_eq!(emitted, again);
}

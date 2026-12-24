//! `perform` and `view` are members of a use case body.
//!
//! A use case body is an `ActionBody`: `perform action brew : Brew;`, `perform brew;` and a `view`
//! usage are all valid there (the OMG Pilot accepts them), but the use case body had no arm for
//! them and reported `recovered_use_case_body_element` or `missing_body_or_semicolon`.

use sysml_v2_parser::parse;

#[track_caller]
fn assert_parses_without_errors(source: &str) {
    let parsed = parse(source).unwrap_or_else(|error| panic!("{error}\n{source}"));
    assert!(
        !format!("{:?}", parsed.normalize_for_test_comparison()).contains("ParseError"),
        "a parse-error node was produced:\n{source}"
    );
}

#[test]
fn a_use_case_definition_body_accepts_perform_action() {
    assert_parses_without_errors(
        "package P {\n    action def Brew;\n    use case def MakeTea {\n        subject kettle;\n        perform action brew : Brew;\n    }\n}\n",
    );
}

#[test]
fn a_use_case_usage_body_accepts_perform_of_a_reference() {
    assert_parses_without_errors(
        "package P {\n    action brew;\n    use case makeTea {\n        perform brew;\n    }\n}\n",
    );
}

#[test]
fn a_use_case_body_accepts_a_view_usage() {
    assert_parses_without_errors(
        "package P {\n    private import Views::*;\n    use case makeTea {\n        view overview : StandardViewDefinitions::GeneralView {\n            expose makeTea;\n        }\n    }\n}\n",
    );
}

#[test]
fn a_ref_view_in_a_part_usage_body_accepts_expose() {
    assert_parses_without_errors(
        "package P {\n    part kettle {\n        ref view overview : StandardViewDefinitions::GeneralView {\n            expose kettle;\n        }\n    }\n}\n",
    );
}

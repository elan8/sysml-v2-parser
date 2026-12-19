//! Interface definition and usage parsing.

use crate::ast::{InterfaceDef, InterfaceDefBody, InterfaceDefBodyElement, Membership, Node};
use crate::parser::attribute::{attribute_def, attribute_usage};
use crate::parser::build_recovery_error_node_from_span;
use crate::parser::connector::{connect_stmt, end_decl, ref_decl};
use crate::parser::constraint::constraint_usage;
use crate::parser::definition_prefix::{parse_definition_prefix, DefinitionPrefixOptions};
use crate::parser::item::{item_def_required, item_usage};
use crate::parser::lex::{ws_and_notes, INTERFACE_DEF_BODY_STARTERS};
use crate::parser::node_from_to;
use crate::parser::port::{port_def, port_usage};
use crate::parser::Input;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::combinator::map;
use nom::IResult;
use nom::Parser;

fn interface_def_body_element(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<InterfaceDefBodyElement>> {
    if let Ok((next, member)) = crate::parser::metadata_annotation::extended_definition(input) {
        return Ok((
            next,
            crate::parser::node_from_to(
                input,
                next,
                InterfaceDefBodyElement::ExtendedDefinition(Box::new(member)),
            ),
        ));
    }

    // Member boundary: `ws_and_notes` leaves a bare `/* ... */` for this scope's
    // annotating member, which is the `Comment` production's keyword-less spelling.
    let (input, _) = crate::parser::lex::ws_and_notes(input)?;
    let start = input;
    // A `#tag` run and a leading `ref` are both `OccurrenceUsagePrefix` slots that a sibling
    // production in this scope would otherwise claim first -- the two `#` arms and
    // `connector::ref_decl` below; see `occurrence_prefix::starts_contended_prefix`.
    if crate::parser::occurrence_prefix::starts_contended_prefix(input) {
        if let Ok((next, usage)) = port_usage(input) {
            let elem = InterfaceDefBodyElement::PortUsage(Box::new(usage));
            return Ok((next, node_from_to(start, next, elem)));
        }
    }
    // An `end`-led kind-keyworded usage is that family's node with an `end` head; give
    // `part_usage` first refusal ahead of the keyword-less `EndDecl`, which would read `part`
    // as the end's name. `part_usage` refuses by lookahead unless `part` follows the prefix.
    if let Ok((next, usage)) = crate::parser::part::part_usage(input) {
        let elem = InterfaceDefBodyElement::PartUsage(Box::new(usage));
        return Ok((next, node_from_to(start, next, elem)));
    }
    // Interface ends own this overlapping spelling before the restricted-usage guard.
    if let Some((next, member)) = (!crate::parser::body::starts_bare_comment(input))
        .then(|| crate::parser::span::reference_transaction(input, end_decl))
        .and_then(Result::ok)
    {
        return Ok((
            next,
            node_from_to(start, next, InterfaceDefBodyElement::EndDecl(member)),
        ));
    }
    // This body's usage alternatives omit ExtendedUsage. Recognize a complete declaration
    // transactionally before a metadata-prefix arm can split it into unrelated members.
    if crate::parser::span::reference_probe(input, |input| {
        crate::parser::metadata_annotation::extended_usage(input).is_ok()
    }) {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    }

    let (input, elem) = alt((
        map(
            crate::parser::body::annotating_member,
            InterfaceDefBodyElement::Annotating,
        ),
        map(
            crate::parser::dependency::dependency,
            InterfaceDefBodyElement::Dependency,
        ),
        map(connect_stmt, InterfaceDefBodyElement::ConnectStmt),
        // Both `#` productions: the `ExtendedUsage` member spelling (which owns a `;`/`{}`
        // body) is tried before the `PrefixMetadataMember` spelling, which owns no body and
        // leaves the prefixed declaration for the next member iteration.
        alt((
            map(
                crate::parser::metadata_annotation::metadata_keyword_usage,
                InterfaceDefBodyElement::MetadataKeywordUsage,
            ),
            map(
                crate::parser::metadata_annotation::metadata_keyword_prefix,
                InterfaceDefBodyElement::MetadataKeywordUsage,
            ),
        )),
        map(ref_decl, InterfaceDefBodyElement::RefDecl),
        // A nested interface usage; `interface_usage` refuses by lookahead unless `interface`
        // follows the prefix.
        map(crate::parser::part::interface_usage, |usage| {
            InterfaceDefBodyElement::InterfaceUsage(Box::new(usage))
        }),
        // PAR-002 widening: this body previously had no attribute/item/port coverage at all.
        // `item_def_required`/`port_def` tried before their usage siblings, same
        // def-before-usage discipline as the other body enums wired in prior increments (their
        // usage parsers have no guard against a bare `def` token).
        map(attribute_def, InterfaceDefBodyElement::AttributeDef),
        map(attribute_usage, InterfaceDefBodyElement::AttributeUsage),
        map(item_def_required, InterfaceDefBodyElement::ItemDef),
        map(item_usage, InterfaceDefBodyElement::ItemUsage),
        map(port_def, InterfaceDefBodyElement::PortDef),
        map(port_usage, |p| {
            InterfaceDefBodyElement::PortUsage(Box::new(p))
        }),
        // GH-85: bare `flow <a> to <b>;` connecting two of this interface's own ends (OMG spec
        // Annex `Vehicle Example/SysML v2 Spec Annex A SimpleVehicleModel.sysml`).
        map(crate::parser::flow::flow_usage_member, |usage| {
            InterfaceDefBodyElement::FlowUsage(Box::new(usage))
        }),
        // `InterfaceOccurrenceUsageElement` includes `BehaviorUsageElement`, whose
        // `ConstraintUsage` alternative retains its own complete occurrence-prefix and
        // calculation-body grammar (SysML BNF 727-750, 374-389, 1382-1395). This owner adds no
        // interface-specific interpretation of that shared production.
        map(constraint_usage, |usage| {
            InterfaceDefBodyElement::ConstraintUsage(Box::new(usage))
        }),
    ))
    .parse(input)?;
    Ok((input, node_from_to(start, input, elem)))
}

fn interface_def_body_recovery(start: Input<'_>, end: Input<'_>) -> Node<InterfaceDefBodyElement> {
    let mut recovery = build_recovery_error_node_from_span(
        start,
        end,
        INTERFACE_DEF_BODY_STARTERS,
        "interface definition body",
        "recovered_interface_def_body_element",
    );
    if crate::parser::span::reference_probe(start, |input| {
        crate::parser::metadata_annotation::extended_usage(input).is_ok()
    }) {
        recovery.code = "unexpected_keyword_in_scope".to_string();
        recovery.message =
            "extended usage is not permitted in interface definition body".to_string();
        recovery.expected = Some("valid interface definition body member".to_string());
        recovery.suggestion =
            Some("Move this extended usage to a body that admits UsageElement.".to_string());
        recovery.category = Some(crate::DiagnosticCategory::ParseError);
    }

    node_from_to(
        start,
        end,
        InterfaceDefBodyElement::Error(node_from_to(start, end, recovery)),
    )
}

/// Interface def body: `;` or `{` InterfaceDefBodyElement* `}`
///
/// GH-51: previously a hand-rolled `many0` loop that fell back to `advance_to_closing_brace` with
/// no diagnostic at all when an element failed to parse -- unlike `connection_member_body`
/// (`src/parser/connection.rs`), which already used `parse_structured_brace_members` and surfaced
/// a real `Error` element via a recovery callback for the same situation. Now routed through the
/// same shared recovery machinery.
fn interface_def_body(input: Input<'_>) -> IResult<Input<'_>, InterfaceDefBody> {
    let (input, _) = ws_and_notes(input)?;
    if input.fragment().starts_with(b";") {
        let semicolon_start = input;
        let (input, _) = tag(&b";"[..]).parse(semicolon_start)?;
        return Ok((
            input,
            InterfaceDefBody::Semicolon {
                semicolon_span: crate::parser::span::span_from_to(semicolon_start, input),
            },
        ));
    }
    let (input, members) = crate::parser::body::parse_structured_brace_members_with_skip(
        input,
        INTERFACE_DEF_BODY_STARTERS,
        "interface definition body",
        "recovered_interface_def_body_element",
        interface_def_body_element,
        interface_def_body_recovery,
    )?;
    Ok((input, members.into_body()))
}

/// `InterfaceDefinition = OccurrenceDefinitionPrefix 'interface' 'def' DefinitionDeclaration
/// InterfaceBody` (`SysML.xtext:1101-1107`). `def` is required in every scope: without it the
/// member is an `InterfaceUsage` (`interface i : I;`), which `interface_usage` owns.
/// `.reject_header_keyword(b"connect")` stays as a guard: a definition header never takes a
/// `connect` clause.
pub(crate) fn interface_def_required(input: Input<'_>) -> IResult<Input<'_>, Node<InterfaceDef>> {
    parse_interface_def(input)
}

fn parse_interface_def(input: Input<'_>) -> IResult<Input<'_>, Node<InterfaceDef>> {
    let start = input;
    let options = DefinitionPrefixOptions::new(b"interface")
        .individual_allowed()
        .with_captured_visibility()
        .reject_header_keyword(b"connect")
        .def_required();
    let (input, prefix) = parse_definition_prefix(input, options)?;
    let (input, body) = interface_def_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            InterfaceDef {
                definition_prefix: prefix.basic_prefix,
                is_individual: prefix.is_individual,
                identification: prefix.identification,
                specializes: prefix.specializes,
                body,
                membership: Membership::owning(prefix.visibility, prefix.visibility_span),
            },
        ),
    ))
}

#[cfg(test)]
mod par_002_widening_tests {
    use super::*;

    fn input(text: &str) -> Input<'_> {
        crate::parser::span::test_input(text)
    }

    #[test]
    fn interface_def_body_accepts_nested_attribute_usage() {
        let (rest, node) =
            interface_def_body_element(input("attribute mass: Real;")).expect("attribute usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(matches!(
            node.value,
            InterfaceDefBodyElement::AttributeUsage(_)
        ));
    }

    #[test]
    fn interface_def_body_accepts_nested_item_def_not_misparsed_as_usage() {
        let (rest, node) = interface_def_body_element(input("item def MyItem;")).expect("item def");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(matches!(node.value, InterfaceDefBodyElement::ItemDef(_)));
    }

    #[test]
    fn interface_def_body_accepts_nested_item_usage() {
        let (rest, node) =
            interface_def_body_element(input("item i1: MyItem;")).expect("item usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(matches!(node.value, InterfaceDefBodyElement::ItemUsage(_)));
    }

    #[test]
    fn interface_def_body_accepts_nested_port_def_not_misparsed_as_usage() {
        let (rest, node) = interface_def_body_element(input("port def MyPort;")).expect("port def");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(matches!(node.value, InterfaceDefBodyElement::PortDef(_)));
    }

    #[test]
    fn interface_def_body_accepts_nested_port_usage() {
        let (rest, node) =
            interface_def_body_element(input("port p1: MyPort;")).expect("port usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(matches!(node.value, InterfaceDefBodyElement::PortUsage(_)));
    }

    /// PAR-002 acceptance criterion: `port def` yields the same underlying parse (via the shared
    /// `port_def` parser) whether reached through `InterfaceDefBodyElement::PortDef` or
    /// any other body enum wired to the same parser in prior increments (e.g.
    /// `PartDefBodyElement::PortDef`).
    #[test]
    fn port_def_is_same_variant_kind_in_interface_def_body_as_port_def_parser() {
        let text = "port def MyPort;";
        let (_, iface_node) =
            interface_def_body_element(input(text)).expect("nested in interface def body");
        assert!(matches!(
            iface_node.value,
            InterfaceDefBodyElement::PortDef(_)
        ));
        let result = port_def(input(text));
        assert!(result.is_ok(), "port_def should also accept {text:?}");
    }
}

#[cfg(test)]
mod membership_tests {
    use super::*;

    fn input(text: &str) -> Input<'_> {
        crate::parser::span::test_input(text)
    }

    // --- parser work item 4b (final sweep): Membership on InterfaceDef ---

    #[test]
    fn interface_def_visibility_prefix_is_captured_on_membership() {
        let (rest, node) =
            interface_def_required(input("private interface def I1;")).expect("interface def");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Private)
        );
        assert_eq!(
            node.value.membership.kind,
            crate::ast::MembershipKind::OwningMembership
        );
    }

    #[test]
    fn interface_def_without_visibility_prefix_has_no_membership_visibility() {
        let (rest, node) =
            interface_def_required(input("interface def I1;")).expect("interface def");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(node.value.membership.visibility, None);
    }
}

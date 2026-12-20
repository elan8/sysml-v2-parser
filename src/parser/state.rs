use crate::ast::{
    DeclarationName, DoAction, EntryAction, ExitAction, Membership, Node, RefDecl,
    StateBodyModifier, StateDef, StateDefBody, StateDefBodyElement, StateUsage, ThenStmt,
    Transition, TransitionEffect,
};
use crate::parser::body::parse_structured_brace_members;
use crate::parser::build_recovery_error_node_from_span;
use crate::parser::definition_prefix::{parse_definition_prefix, DefinitionPrefixOptions};
use crate::parser::expr::expression;
use crate::parser::lex::{
    name, qualified_reference, starts_with_any_keyword, starts_with_keyword, take_until_terminator,
    visibility_prefix, ws1, ws_and_notes, STATE_BODY_STARTERS,
};

const UNTIL_BODY: &[u8] = b";{";
use crate::parser::metadata_annotation::{metadata_keyword_prefix, metadata_keyword_usage};
use crate::parser::node_from_to;
use crate::parser::payload::transition_accept;
use crate::parser::requirement::requirement_usage;
use crate::parser::Input;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::combinator::{map, opt};
use nom::sequence::preceded;
use nom::{IResult, Parser};

/// `parallel`/`initial` body modifier, kept with its keyword span.
///
/// `StateDefBody` (SysML BNF 1192) admits `parallel` before the body; the usage spelling and
/// `ExhibitStateUsage`, which shares `StateUsageBody`, also admit `initial`. Callers that only
/// accept `parallel` still parse both and let the semantic layer reject the wrong keyword, so an
/// authored modifier is never silently dropped.
pub(crate) fn state_body_modifier(
    input: Input<'_>,
) -> IResult<Input<'_>, Option<Node<StateBodyModifier>>> {
    let (input, _) = ws_and_notes(input)?;
    let start = input;
    let keyword: IResult<Input<'_>, StateBodyModifier> = alt((
        map(tag(&b"parallel"[..]), |_| StateBodyModifier::Parallel),
        map(tag(&b"initial"[..]), |_| StateBodyModifier::Initial),
    ))
    .parse(input);
    let Ok((after_keyword, modifier)) = keyword else {
        return Ok((input, None));
    };
    // A modifier keyword must be a whole word: `initialState { ... }` is a body-less usage named
    // `initialState`, not an `initial` modifier.
    let Ok((rest, ())) = ws1(after_keyword) else {
        return Ok((input, None));
    };
    Ok((rest, Some(node_from_to(start, after_keyword, modifier))))
}

pub(crate) fn state_def(input: Input<'_>) -> IResult<Input<'_>, Node<StateDef>> {
    let start = input;
    let (input, prefix) = parse_definition_prefix(
        input,
        DefinitionPrefixOptions::new(b"state")
            .def_required()
            .individual_allowed()
            .with_captured_visibility(),
    )?;
    let (input, body_modifier) = state_body_modifier(input)?;
    let (input, body) = state_def_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            StateDef {
                definition_prefix: prefix.basic_prefix,
                is_individual: prefix.is_individual,
                identification: prefix.identification,
                specializes: prefix.specializes,
                body_modifier,
                body,
                membership: Membership::owning(prefix.visibility, prefix.visibility_span),
            },
        ),
    ))
}

pub(crate) fn state_def_body(input: Input<'_>) -> IResult<Input<'_>, StateDefBody> {
    alt((crate::parser::body::semicolon_body, state_def_body_brace)).parse(input)
}

fn state_def_body_brace(input: Input<'_>) -> IResult<Input<'_>, StateDefBody> {
    let (input, members) = parse_structured_brace_members(
        input,
        STATE_BODY_STARTERS,
        "state body",
        "recovered_state_body_element",
        state_def_body_element,
        |start, end| {
            let recovery = build_recovery_error_node_from_span(
                start,
                end,
                STATE_BODY_STARTERS,
                "state body",
                "recovered_state_body_element",
            );
            node_from_to(
                start,
                end,
                StateDefBodyElement::Error(node_from_to(start, end, recovery)),
            )
        },
    )?;
    Ok((input, members.into_body()))
}

/// The node keywords of `StateAcceptActionUsage`, `StateSendActionUsage` and
/// `StateAssignmentActionUsage`.
const STATE_EFFECT_KEYWORDS: &[&[u8]] = &[b"accept", b"send", b"assign"];

/// The effect parsers themselves, not `transition_effect`: its trailing-`;` leniency would
/// starve the caller's own body terminator.
fn state_effect(input: Input<'_>) -> IResult<Input<'_>, crate::ast::TransitionEffect> {
    alt((
        transition_effect_accept,
        transition_effect_send,
        transition_effect_assign,
    ))
    .parse(input)
}

/// `ActionNodeUsageDeclaration` followed by the node keyword it declares:
/// `entry action accept S;`, `do action sender send S() to p;`, `exit action a assign x := 1;`.
fn declared_state_effect(input: Input<'_>) -> IResult<Input<'_>, crate::ast::StateActionUsage> {
    crate::parser::span::reference_transaction(input, |input| {
        let (input, declaration) = crate::parser::action::action_node_usage_declaration_before(
            input,
            STATE_EFFECT_KEYWORDS,
        )?;
        let (input, _) = ws_and_notes(input)?;
        if !starts_with_any_keyword(input.fragment(), STATE_EFFECT_KEYWORDS) {
            return Err(nom::Err::Error(nom::error::Error::new(
                input,
                nom::error::ErrorKind::Tag,
            )));
        }
        let (input, effect) = state_effect(input)?;
        Ok((
            input,
            crate::ast::StateActionUsage::Effect {
                declaration: Some(Box::new(declaration)),
                effect: Box::new(effect),
            },
        ))
    })
}

/// State action alternatives share the complete perform declaration with `perform` members.
fn state_behavior_action_target(
    input: Input<'_>,
) -> IResult<Input<'_>, crate::ast::StateActionUsage> {
    let (input, _) = ws_and_notes(input)?;
    if input.fragment().starts_with(b";") || input.fragment().starts_with(b"{") {
        return Ok((input, crate::ast::StateActionUsage::Empty));
    }
    if starts_with_any_keyword(input.fragment(), STATE_EFFECT_KEYWORDS) {
        let (input, effect) = state_effect(input)?;
        return Ok((
            input,
            crate::ast::StateActionUsage::Effect {
                declaration: None,
                effect: Box::new(effect),
            },
        ));
    }
    // An `action` declaration is an accept/send/assign node only when that node keyword follows
    // it; otherwise it is the perform alternative's `'action' UsageDeclaration`.
    if starts_with_keyword(input.fragment(), b"action") {
        if let Ok(result) = declared_state_effect(input) {
            return Ok(result);
        }
    }
    let (input, (target, value)) = crate::parser::perform::perform_action_declaration(input)?;
    Ok((
        input,
        crate::ast::StateActionUsage::Perform {
            target,
            value: value.map(Box::new),
        },
    ))
}

/// Entry action: `entry` (`;` or body) or `entry action` path body / `entry` path body.
fn entry_action(input: Input<'_>) -> IResult<Input<'_>, Node<EntryAction>> {
    // Speculated at member starts it does not own; refuse unless one of this production's
    // leading words follows the trivia, before entering an arena transaction.
    {
        let (cursor, _) = ws_and_notes(input)?;
        if !starts_with_keyword(cursor.fragment(), b"entry") {
            return Err(nom::Err::Error(nom::error::Error::new(
                input,
                nom::error::ErrorKind::Tag,
            )));
        }
    }
    crate::parser::span::reference_transaction(input, entry_action_inner)
}

fn entry_action_inner(input: Input<'_>) -> IResult<Input<'_>, Node<EntryAction>> {
    let start = input;
    let (input, _) = tag(&b"entry"[..]).parse(input)?;
    let (input, head) = state_behavior_action_target(input)?;
    let (input, _) = ws_and_notes(input)?;
    let (input, body) = crate::parser::action::action_def_body(input)?;
    Ok((
        input,
        node_from_to(start, input, EntryAction { action: head, body }),
    ))
}

/// Do action: `do` (`;` or body) or `do action` path body / `do` path body.
fn do_action(input: Input<'_>) -> IResult<Input<'_>, Node<DoAction>> {
    // Speculated at member starts it does not own; refuse unless one of this production's
    // leading words follows the trivia, before entering an arena transaction.
    {
        let (cursor, _) = ws_and_notes(input)?;
        if !starts_with_keyword(cursor.fragment(), b"do") {
            return Err(nom::Err::Error(nom::error::Error::new(
                input,
                nom::error::ErrorKind::Tag,
            )));
        }
    }
    crate::parser::span::reference_transaction(input, do_action_inner)
}

fn do_action_inner(input: Input<'_>) -> IResult<Input<'_>, Node<DoAction>> {
    let start = input;
    let (input, _) = tag(&b"do"[..]).parse(input)?;
    let (input, head) = state_behavior_action_target(input)?;
    let (input, _) = ws_and_notes(input)?;
    let (input, body) = crate::parser::action::action_def_body(input)?;
    Ok((
        input,
        node_from_to(start, input, DoAction { action: head, body }),
    ))
}

/// Exit action: `exit` (`;` or body) or `exit action` path body / `exit` path body.
fn exit_action(input: Input<'_>) -> IResult<Input<'_>, Node<ExitAction>> {
    // Speculated at member starts it does not own; refuse unless one of this production's
    // leading words follows the trivia, before entering an arena transaction.
    {
        let (cursor, _) = ws_and_notes(input)?;
        if !starts_with_keyword(cursor.fragment(), b"exit") {
            return Err(nom::Err::Error(nom::error::Error::new(
                input,
                nom::error::ErrorKind::Tag,
            )));
        }
    }
    crate::parser::span::reference_transaction(input, exit_action_inner)
}

fn exit_action_inner(input: Input<'_>) -> IResult<Input<'_>, Node<ExitAction>> {
    let start = input;
    let (input, _) = tag(&b"exit"[..]).parse(input)?;
    let (input, head) = state_behavior_action_target(input)?;
    let (input, _) = ws_and_notes(input)?;
    let (input, body) = crate::parser::action::action_def_body(input)?;
    Ok((
        input,
        node_from_to(start, input, ExitAction { action: head, body }),
    ))
}

/// Reference usage in a state body.
///
/// `ReferenceUsage` reaches a state body through `ActionBodyItem` (SysML BNF 335, 1359 and
/// 1455). Its `FeatureSpecializationPart` permits a complete `Redefinitions` clause on either
/// side of typing. Keep that clause in the existing `RefDecl` relationship field instead of
/// skipping it as opaque shorthand.
fn state_ref(input: Input<'_>) -> IResult<Input<'_>, Node<RefDecl>> {
    // Speculated at member starts it does not own; refuse by lookahead before entering an
    // arena transaction. See [`kind_keyword_follows`](crate::parser::occurrence_prefix::kind_keyword_follows).
    if !crate::parser::occurrence_prefix::kind_keyword_follows(input, b"ref") {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    }
    crate::parser::span::reference_transaction(input, state_ref_inner)
}

fn state_ref_inner(input: Input<'_>) -> IResult<Input<'_>, Node<RefDecl>> {
    use crate::parser::usage::{
        optional_redefinition, optional_typings, subsetting, typing_reference_fields_from_result,
    };

    let start = input;
    // `BasicUsagePrefix = RefPrefix ('ref')?` -- see `connector::ref_decl`.
    let (input, prefix) = crate::parser::usage::ref_prefix(input)?;
    let (input, _) = tag(&b"ref"[..]).parse(input)?;
    let (input, _) = ws1(input)?;
    // GH-review-comment-1: this slot used to recognize only the literal `state` keyword and
    // discard it, so every other `RefDeclKind` keyword (`ref concern foo : Foo;` etc.) fell
    // through and was misread as the declared name, silently dropping the real name and typing
    // that followed. Route through the same alternation `connector::ref_decl` uses for the 12
    // real keywords. `state` itself is not a `RefDeclKind` -- a well-formed `ref state <name>`
    // is routed earlier through the typed `StateUsage` production (`state_def_body_element`), so
    // reaching this generic fallback with a leading `state` token means that attempt already
    // failed; still consume it defensively here, same as before, rather than let it be misread
    // as the declared name.
    let (input, kind_keyword) = opt(alt((
        map(crate::parser::connector::ref_decl_kind_keyword, Some),
        map((tag(&b"state"[..]), ws1), |_| None),
    )))
    .parse(input)?;
    let kind_keyword = kind_keyword.flatten();
    let (input, name) = opt(name).parse(input)?;
    let (input, leading_multiplicity) = opt(preceded(
        ws_and_notes,
        crate::parser::usage::multiplicity_node,
    ))
    .parse(input)?;
    let (input, leading_multiplicity_modifiers) = if leading_multiplicity.is_some() {
        crate::parser::usage::multiplicity_modifier_slots(input)?
    } else {
        (input, crate::ast::MultiplicityModifiers::default())
    };

    let (input, leading_redefines) = optional_redefinition(input)?;
    let (input, typing_result) = optional_typings(input)?;
    let (type_ref_span, _type_reference, typing) =
        typing_reference_fields_from_result(typing_result);
    // Canonical emission places multiplicity after typing, while the grammar also admits the
    // leading position parsed above. Accept both positions but keep one authoritative slot.
    let (input, trailing_multiplicity) = if leading_multiplicity.is_none() {
        opt(preceded(
            ws_and_notes,
            crate::parser::usage::multiplicity_node,
        ))
        .parse(input)?
    } else {
        (input, None)
    };
    let (input, multiplicity_modifiers) = if trailing_multiplicity.is_some() {
        crate::parser::usage::multiplicity_modifier_slots(input)?
    } else {
        (input, leading_multiplicity_modifiers)
    };
    let multiplicity = leading_multiplicity.or(trailing_multiplicity);
    let (input, trailing_redefines) = if leading_redefines.is_none() {
        optional_redefinition(input)?
    } else {
        (input, None)
    };
    let redefines = leading_redefines.or(trailing_redefines);
    let (input, subsets) = opt(preceded(ws_and_notes, subsetting))
        .parse(input)
        .map(|(input, clause)| (input, clause.map(|(relationship, _value)| relationship)))?;

    let (input, _) = ws_and_notes(input)?;
    let (mut input, value) = opt(preceded(
        preceded(ws_and_notes, tag(&b"="[..])),
        preceded(ws_and_notes, expression),
    ))
    .parse(input)?;
    let value = value.map(crate::parser::feature_value::wrap_bind_expression);

    if !input.fragment().is_empty()
        && !input.fragment().starts_with(b";")
        && !input.fragment().starts_with(b"{")
    {
        let (next, _) = take_until_terminator(input, UNTIL_BODY)?;
        input = next;
    }

    let (input, body) = preceded(ws_and_notes, crate::parser::part::ref_body).parse(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            RefDecl {
                extension_keywords: Vec::new(),
                short_name: None,
                is_derived: prefix.is_derived,
                usage_prefix: prefix.usage_prefix,
                is_constant: prefix.is_constant,
                direction: prefix.direction,
                kind_keyword,
                name,
                typing,
                redefines,
                subsets,
                multiplicity,
                multiplicity_modifiers,
                value,
                body,
                type_ref_span,
                membership: Membership::feature(None, crate::ast::Span::dummy()),
            },
        ),
    ))
}

/// Then (initial state): `then` state-path `;`.
fn then_stmt(input: Input<'_>) -> IResult<Input<'_>, Node<ThenStmt>> {
    // Speculated at member starts it does not own; refuse unless one of this production's
    // leading words follows the trivia, before entering an arena transaction.
    {
        let (cursor, _) = ws_and_notes(input)?;
        if !starts_with_keyword(cursor.fragment(), b"then") {
            return Err(nom::Err::Error(nom::error::Error::new(
                input,
                nom::error::ErrorKind::Tag,
            )));
        }
    }
    crate::parser::span::reference_transaction(input, then_stmt_inner)
}

fn then_stmt_inner(input: Input<'_>) -> IResult<Input<'_>, Node<ThenStmt>> {
    let start = input;
    let (input, _) = tag(&b"then"[..]).parse(input)?;
    let (input, _) = ws1(input)?;
    let (input, state_reference) = crate::parser::lex::reference_path(input)?;
    let (input, _) = preceded(ws_and_notes, tag(&b";"[..])).parse(input)?;
    Ok((
        input,
        node_from_to(start, input, ThenStmt { state_reference }),
    ))
}

/// StructureUsageMember alternatives shared by state definitions and state usages.
fn state_structure_member(input: Input<'_>) -> IResult<Input<'_>, StateDefBodyElement> {
    alt((
        map(
            |input| {
                crate::parser::span::reference_transaction(input, crate::parser::item::item_usage)
            },
            |usage| StateDefBodyElement::ItemUsage(Box::new(usage)),
        ),
        map(
            |input| {
                crate::parser::span::reference_transaction(
                    input,
                    crate::parser::occurrence_body::occurrence_usage,
                )
            },
            |usage| StateDefBodyElement::OccurrenceUsage(Box::new(usage)),
        ),
        map(
            |input| {
                crate::parser::span::reference_transaction(
                    input,
                    crate::parser::part::connection_usage_member,
                )
            },
            |usage| StateDefBodyElement::ConnectionUsage(Box::new(usage)),
        ),
        map(
            |input| {
                crate::parser::span::reference_transaction(
                    input,
                    crate::parser::part::interface_usage,
                )
            },
            |usage| StateDefBodyElement::InterfaceUsage(Box::new(usage)),
        ),
        map(
            |input| {
                crate::parser::span::reference_transaction(
                    input,
                    crate::parser::allocation::allocation_usage,
                )
            },
            |usage| StateDefBodyElement::AllocationUsage(Box::new(usage)),
        ),
        map(
            |input| {
                crate::parser::span::reference_transaction(
                    input,
                    crate::parser::flow::flow_usage_member,
                )
            },
            |usage| StateDefBodyElement::FlowUsage(Box::new(usage)),
        ),
        map(
            |input| {
                crate::parser::span::reference_transaction(input, crate::parser::view::view_usage)
            },
            |usage| StateDefBodyElement::ViewUsage(Box::new(usage)),
        ),
        map(
            |input| {
                crate::parser::span::reference_transaction(
                    input,
                    crate::parser::view::rendering_usage,
                )
            },
            |usage| StateDefBodyElement::RenderingUsage(Box::new(usage)),
        ),
    ))
    .parse(input)
}

fn state_def_body_element(input: Input<'_>) -> IResult<Input<'_>, Node<StateDefBodyElement>> {
    if let Ok(member) = crate::parser::package::definition_package_member(
        input,
        StateDefBodyElement::Package,
        StateDefBodyElement::LibraryPackage,
    ) {
        return Ok(member);
    }
    if let Ok((next, member)) = crate::parser::metadata_annotation::extended_definition(input) {
        return Ok((
            next,
            crate::parser::node_from_to(
                input,
                next,
                StateDefBodyElement::ExtendedDefinition(Box::new(member)),
            ),
        ));
    }
    if !crate::parser::body::starts_bare_comment(input) {
        if let Ok((next, member)) = state_structure_member(input) {
            return Ok((next, node_from_to(input, next, member)));
        }
    }
    if let Ok((next, member)) = crate::parser::metadata_annotation::extended_usage(input) {
        return Ok((
            next,
            crate::parser::node_from_to(
                input,
                next,
                StateDefBodyElement::ExtendedUsage(Box::new(member)),
            ),
        ));
    }

    let start = input;
    if !crate::parser::body::starts_bare_comment(start) {
        if let Ok((next, usage)) = crate::parser::part::variant_usage(start) {
            return Ok((
                next,
                node_from_to(start, next, StateDefBodyElement::VariantUsage(usage)),
            ));
        }
    }
    // `ref action` and `ref state` are typed ActionUsage/StateUsage forms in this shared
    // ActionBodyItem scope. They must precede the generic RefDecl parser; rejected attempts are
    // transactional, preserving bare `ref name` for that generic fallback.
    if starts_with_keyword(start.fragment(), b"ref") {
        if let Ok((next, usage)) =
            crate::parser::span::reference_transaction(start, crate::parser::action::action_usage)
        {
            return Ok((
                next,
                node_from_to(
                    start,
                    next,
                    StateDefBodyElement::ActionUsage(Box::new(usage)),
                ),
            ));
        }
        if let Ok((next, usage)) = crate::parser::span::reference_transaction(start, state_usage) {
            return Ok((
                next,
                node_from_to(start, next, StateDefBodyElement::StateUsage(usage)),
            ));
        }
    }
    let mut parser = alt((
        map(
            crate::parser::body::annotating_member,
            StateDefBodyElement::Annotating,
        ),
        map(
            crate::parser::dependency::dependency,
            StateDefBodyElement::Dependency,
        ),
        map(
            metadata_keyword_usage,
            StateDefBodyElement::MetadataKeywordUsage,
        ),
        map(
            metadata_keyword_prefix,
            StateDefBodyElement::MetadataKeywordUsage,
        ),
        map(entry_action, StateDefBodyElement::Entry),
        map(do_action, StateDefBodyElement::Do),
        map(exit_action, StateDefBodyElement::Exit),
        map(then_stmt, StateDefBodyElement::Then),
        // Keep referential ports on the PortUsage path before the generic RefDecl.
        map(crate::parser::port::port_usage, |n| {
            StateDefBodyElement::PortUsage(Box::new(n))
        }),
        map(state_ref, |n| StateDefBodyElement::Ref(Box::new(n))),
        map(requirement_usage, StateDefBodyElement::RequirementUsage),
        map(state_usage, StateDefBodyElement::StateUsage),
        map(crate::parser::attribute::attribute_usage, |n| {
            StateDefBodyElement::AttributeUsage(Box::new(n))
        }),
        map(crate::parser::action::action_usage, |n| {
            StateDefBodyElement::ActionUsage(Box::new(n))
        }),
        map(
            crate::parser::occurrence_body::succession_usage,
            StateDefBodyElement::SuccessionUsage,
        ),
        map(
            crate::parser::occurrence_body::assert_constraint_member,
            StateDefBodyElement::AssertConstraint,
        ),
        map(crate::parser::part::part_usage, |n| {
            StateDefBodyElement::PartUsage(Box::new(n))
        }),
        map(crate::parser::constraint::constraint_usage, |n| {
            StateDefBodyElement::ConstraintUsage(Box::new(n))
        }),
        map(
            crate::parser::action::in_out_decl,
            StateDefBodyElement::InOutDecl,
        ),
        map(transition, |n| StateDefBodyElement::Transition(Box::new(n))),
        map(transition_shorthand, |n| {
            StateDefBodyElement::Transition(Box::new(n))
        }),
    ));
    let (next, member) = parser.parse(input)?;
    Ok((next, node_from_to(start, next, member)))
}

/// State usage: `OccurrenceUsagePrefix` subset `state` name (`:` type)? (`:>`/`:>>` …)? body.
/// GH-45: `direction`/`derived`/`individual` prefix keywords follow BNF `RefPrefix`/
/// `OccurrenceUsagePrefix` order (§8.2.2.9.2, §8.2.2.18.2, reached via `StateUsage =
/// OccurrenceUsagePrefix 'state' ...` -> `OccurrenceUsagePrefix : BasicUsagePrefix ...` ->
/// `BasicUsagePrefix : RefPrefix ...`): direction, `derived`, `abstract`, `ref`, then
/// `individual` -- mirrors `part::usage::part_usage`'s identical composition. `constant` and
/// portion kind (`snapshot`/`timeslice`) are the remaining `OccurrenceUsagePrefix` slots; left
/// out for now, no real usage evidence found on state usages to justify them (checked against the
/// vendored SysML v2 Systems Library / spec Annex examples).
pub(crate) fn state_usage(input: Input<'_>) -> IResult<Input<'_>, Node<StateUsage>> {
    let start = input;
    // `( SourceSuccessionMember )? …UsageMember`: `then` precedes the membership. It is taken
    // only when `state` follows the prefix, so `then stateful;` stays a `then` reference.
    let (input, _) = ws_and_notes(input)?;
    let (input, then_span) = if starts_with_keyword(input.fragment(), b"then")
        && crate::parser::occurrence_prefix::kind_keyword_follows(input, b"state")
    {
        crate::parser::occurrence_prefix::optional_keyword_token(input, b"then")?
    } else {
        (input, None)
    };
    let (input, (visibility_span, visibility)) = visibility_prefix(input)?;
    let (input, _) = ws_and_notes(input)?;
    let (input, direction) =
        nom::combinator::opt(crate::parser::attribute::direction_prefix).parse(input)?;
    let (input, is_derived) =
        nom::combinator::opt(preceded(tag(&b"derived"[..]), ws1)).parse(input)?;
    let (input, is_abstract) =
        nom::combinator::opt(preceded(tag(&b"abstract"[..]), ws1)).parse(input)?;
    let (input, is_variation) = if is_abstract.is_none() {
        nom::combinator::opt(preceded(tag(&b"variation"[..]), ws1)).parse(input)?
    } else {
        (input, None)
    };
    let (input, is_reference) =
        nom::combinator::opt(preceded(tag(&b"ref"[..]), ws1)).parse(input)?;
    let (input, is_individual) =
        nom::combinator::opt(preceded(tag(&b"individual"[..]), ws1)).parse(input)?;
    let (input, _) = tag(&b"state"[..]).parse(input)?;
    // SysML allows anonymous state usages: `state: Mode;` (Identification may be empty), and a
    // short name with or without a declared name: `state <'S1'> s1;`, `state <'S1'> : Mode;`.
    let (input, short_name) = crate::parser::lex::short_name_prefix(input)?;
    let (after_gap, _) = ws_and_notes(input)?;
    // `state def …` is a definition, not a usage named `def`.
    if starts_with_keyword(after_gap.fragment(), b"def") {
        return Err(nom::Err::Error(nom::error::Error::new(
            after_gap,
            nom::error::ErrorKind::Tag,
        )));
    }
    // The `Identification` is optional, so a usage declaration may open directly with a
    // `FeatureSpecializationPart` -- `state :>> logic { … }` redefines an inherited state without
    // naming it, as `part :>> body` and `action :>> run` already do. `redefines`, `subsets` and
    // `references` are reserved words, so they cannot be a name.
    let starts_specialization = after_gap.fragment().starts_with(b":>")
        || after_gap.fragment().starts_with(b"::>")
        || starts_with_keyword(after_gap.fragment(), b"redefines")
        || starts_with_keyword(after_gap.fragment(), b"subsets")
        || starts_with_keyword(after_gap.fragment(), b"references");
    let (input, n) = if (after_gap.fragment().starts_with(b":")
        && !after_gap.fragment().starts_with(b":>")
        && !after_gap.fragment().starts_with(b":>>"))
        || after_gap.fragment().starts_with(b";")
        || after_gap.fragment().starts_with(b"{")
        || after_gap.fragment().starts_with(b"[")
        || starts_specialization
        || starts_with_keyword(after_gap.fragment(), b"parallel")
        || starts_with_keyword(after_gap.fragment(), b"defined")
    {
        (after_gap, None)
    } else {
        let (input, _) = crate::parser::lex::gap_before_declared_name(input, short_name)?;
        let (input, n) = name(input)?;
        (input, Some(n))
    };
    let (input, leading) = crate::parser::usage::specialization_clauses(input)?;
    let (input, type_result) = crate::parser::usage::optional_typings(input)?;
    let (input, multiplicity) =
        nom::combinator::opt(crate::parser::usage::multiplicity_node).parse(input)?;
    let (input, multiplicity_modifiers) = crate::parser::usage::multiplicity_modifier_slots(input)?;
    let (input, trailing) = crate::parser::usage::specialization_clauses(input)?;
    let (_type_ref_span, type_name, typing) =
        crate::parser::usage::typing_reference_fields_from_result(type_result);
    let subsets = trailing
        .subsets
        .clone()
        .or(leading.subsets.clone())
        .map(|(target, _)| target);
    let redefines = trailing.redefines.clone().or(leading.redefines.clone());
    let references = crate::parser::usage::append_single_target_subsettings(
        leading.references,
        trailing.references,
    );
    // Optional modifier before body: `parallel` or `initial` (SysML state usage)
    let (input, body_modifier) = state_body_modifier(input)?;
    let (input, _) = ws_and_notes(input)?;
    let (input, body) = state_def_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            StateUsage {
                then_span,
                direction,
                is_derived: is_derived.is_some(),
                is_abstract: is_abstract.is_some(),
                is_variation: is_variation.is_some(),
                is_reference: is_reference.is_some(),
                is_individual: is_individual.is_some(),
                name: n,
                short_name,
                state_reference: None,
                type_name,
                typing,
                multiplicity,
                multiplicity_modifiers,
                subsets,
                redefines,
                references,
                body_modifier,
                body,
                membership: Membership::feature(visibility, visibility_span),
            },
        ),
    ))
}

/// The optional brace body owned by every structured `EffectBehaviorUsage` alternative.
///
/// This is deliberately brace-only: the authoritative production has `('{'
/// ActionBodyItem* '}')?` after the action declaration (SysML BNF 1324-1334), not a second
/// `UsageBody`; a semicolon remains the transition parser's lenient separator.
fn transition_effect_body(
    input: Input<'_>,
) -> IResult<Input<'_>, Option<crate::ast::ActionDefBody>> {
    opt(preceded(
        ws_and_notes,
        crate::parser::action::action_def_body_brace,
    ))
    .parse(input)
}

/// Optional `: Type` suffix on an effect payload/declaration.
fn transition_effect_type_suffix(
    input: Input<'_>,
) -> IResult<Input<'_>, Option<crate::ast::QualifiedReferenceId>> {
    opt(preceded(
        preceded(ws_and_notes, tag(&b":"[..])),
        preceded(ws_and_notes, qualified_reference),
    ))
    .parse(input)
}

/// `do action` effect: `action` UsageDeclaration? (`{` ActionBodyItem* `}`)? — SysML v2
/// `TransitionPerformActionUsage`, e.g. `do action powerUp : PowerUp;` or `do action { in x; }`.
fn transition_effect_perform(input: Input<'_>) -> IResult<Input<'_>, TransitionEffect> {
    let (input, _) = preceded(tag(&b"action"[..]), ws1).parse(input)?;
    let (input, action_name) = opt(name).parse(input)?;
    let (input, type_name) = transition_effect_type_suffix(input)?;
    let (input, body) = transition_effect_body(input)?;
    Ok((
        input,
        TransitionEffect::Perform {
            name: action_name,
            type_name,
            body,
        },
    ))
}

/// `do accept` effect: `accept` payload (`:` type)? (`via` expr)?, e.g.
/// `do accept Ack via commPort`.
fn transition_effect_accept(input: Input<'_>) -> IResult<Input<'_>, TransitionEffect> {
    let (input, _) = preceded(tag(&b"accept"[..]), ws1).parse(input)?;
    let (input, payload) = expression(input)?;
    let (input, type_name) = transition_effect_type_suffix(input)?;
    let (input, via) = opt(preceded(
        preceded(ws_and_notes, tag(&b"via"[..])),
        preceded(ws1, expression),
    ))
    .parse(input)?;
    let (input, body) = transition_effect_body(input)?;
    Ok((
        input,
        TransitionEffect::Accept {
            payload,
            type_name,
            via,
            body,
        },
    ))
}

/// `do send` effect: `send` payload (`:` type)? (`via` expr)? (`to` expr)? — SysML v2
/// `SenderReceiverPart`, e.g. `do send new TimeoutSignal() via commPort`.
fn transition_effect_send(input: Input<'_>) -> IResult<Input<'_>, TransitionEffect> {
    let (input, _) = preceded(tag(&b"send"[..]), ws1).parse(input)?;
    let (input, payload) = expression(input)?;
    let (input, type_name) = transition_effect_type_suffix(input)?;
    let (input, via) = opt(preceded(
        preceded(ws_and_notes, tag(&b"via"[..])),
        preceded(ws1, expression),
    ))
    .parse(input)?;
    let (input, to) = opt(preceded(
        preceded(ws_and_notes, tag(&b"to"[..])),
        preceded(ws1, expression),
    ))
    .parse(input)?;
    let (input, body) = transition_effect_body(input)?;
    Ok((
        input,
        TransitionEffect::Send {
            payload,
            type_name,
            via,
            to,
            body,
        },
    ))
}

/// `do assign` effect: `assign` lhs `:=` rhs.
fn transition_effect_assign(input: Input<'_>) -> IResult<Input<'_>, TransitionEffect> {
    let (input, _) = preceded(tag(&b"assign"[..]), ws1).parse(input)?;
    let (input, lhs) = expression(input)?;
    let (input, _) = preceded(ws_and_notes, tag(&b":="[..])).parse(input)?;
    let (input, rhs) = preceded(ws_and_notes, expression).parse(input)?;
    let (input, body) = transition_effect_body(input)?;
    Ok((input, TransitionEffect::Assign { lhs, rhs, body }))
}

/// Transition `do` effect: structured `action`/`accept`/`send`/`assign` action usage, or a bare
/// expression shorthand (e.g. a reference to an existing action usage).
fn transition_effect(input: Input<'_>) -> IResult<Input<'_>, TransitionEffect> {
    let (input, _) = ws_and_notes(input)?;
    let (input, effect) = alt((
        transition_effect_perform,
        transition_effect_accept,
        transition_effect_send,
        transition_effect_assign,
        map(expression, TransitionEffect::Expression),
    ))
    .parse(input)?;
    // Lenient: some models write a trailing `;` after the effect action usage even though
    // the grammar's TransitionUsage has no separator before `then` (matches spec examples,
    // e.g. `do action powerUp : PowerUp;\nthen on;`).
    let (input, _) = opt(preceded(ws_and_notes, tag(&b";"[..]))).parse(input)?;
    Ok((input, effect))
}

pub(crate) fn transition(input: Input<'_>) -> IResult<Input<'_>, Node<Transition>> {
    let start = input;
    let (input, _) = tag(&b"transition"[..]).parse(input)?;
    let (input, _) = ws1(input)?;
    // `TransitionUsage = 'transition' ( UsageDeclaration 'first' )? ...`: the declaration's
    // `Identification` may carry a short name, with or without a declared name.
    let (input, short_name) = crate::parser::lex::short_name_prefix(input)?;
    let (input, n) = {
        let (peek, _) = ws_and_notes(input)?;
        if starts_with_keyword(peek.fragment(), b"first")
            || starts_with_keyword(peek.fragment(), b"accept")
            || starts_with_keyword(peek.fragment(), b"if")
            || starts_with_keyword(peek.fragment(), b"do")
            || starts_with_keyword(peek.fragment(), b"then")
        {
            (input, None)
        } else {
            let (input, n) = preceded(ws_and_notes, name).parse(input)?;
            (input, Some(n))
        }
    };
    transition_tail(start, input, short_name, n)
}

/// Shorthand transition without the `transition` keyword (validation `05-2`):
/// `accept … [if …] [do …] then target;` or `first … then …;` / `if … then …;` / `then …;`.
fn transition_shorthand(input: Input<'_>) -> IResult<Input<'_>, Node<Transition>> {
    let start = input;
    let (peek, _) = ws_and_notes(input)?;
    if !(starts_with_keyword(peek.fragment(), b"first")
        || starts_with_keyword(peek.fragment(), b"accept")
        || starts_with_keyword(peek.fragment(), b"if")
        || starts_with_keyword(peek.fragment(), b"then"))
    {
        return Err(nom::Err::Error(nom::error::Error::new(
            peek,
            nom::error::ErrorKind::Tag,
        )));
    }
    // Bare `do … then …` is uncommon and would fight `do_action`; omit that starter here.
    transition_tail(start, input, None, None)
}

fn transition_tail<'a>(
    start: Input<'a>,
    input: Input<'a>,
    short_name: Option<DeclarationName>,
    name: Option<DeclarationName>,
) -> IResult<Input<'a>, Node<Transition>> {
    // Optional: `first` source with optional `accept` trigger.
    let (input, first_clause) = opt((
        preceded(ws_and_notes, tag(&b"first"[..])),
        ws1,
        expression,
        opt(transition_accept),
    ))
    .parse(input)?;
    let (source, accept_from_first, is_initial) = match first_clause {
        // Named transitions use `first` for the source state; only unnamed transitions are initial.
        Some((_, _, src, acc)) => (Some(src), acc, name.is_none() && short_name.is_none()),
        None => (None, None, false),
    };
    // Shorthand may start with a top-level `accept` (no `first` source).
    let (input, accept) = if accept_from_first.is_some() {
        (input, accept_from_first)
    } else {
        let (input, acc) = opt(transition_accept).parse(input)?;
        (input, acc)
    };
    // Optional: `if` guard and `do` effect before `then`
    let (input, guard) = opt((
        preceded(ws_and_notes, tag(&b"if"[..])),
        preceded(ws1, expression),
    ))
    .parse(input)?;
    let guard = guard.map(|(_, expr)| expr);
    let (input, effect) = opt((
        preceded(ws_and_notes, tag(&b"do"[..])),
        preceded(ws1, transition_effect),
    ))
    .parse(input)?;
    let effect = effect.map(|(_, eff)| eff);
    let (input, _) = preceded(ws_and_notes, tag(&b"then"[..])).parse(input)?;
    let (input, _) = ws1(input)?;
    let (input, target) = expression(input)?;
    let (input, body) =
        preceded(ws_and_notes, crate::parser::action::action_def_body).parse(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            Transition {
                short_name,
                name,
                source,
                is_initial,
                accept,
                guard,
                effect,
                target,
                body,
            },
        ),
    ))
}

#[cfg(test)]
mod membership_tests {
    use super::*;

    fn input(text: &str) -> Input<'_> {
        crate::parser::span::test_input(text)
    }

    // --- parser work item 4b (final sweep): Membership on StateDef/StateUsage ---

    #[test]
    fn state_def_visibility_prefix_is_captured_on_membership() {
        let (rest, node) = state_def(input("private state def S1;")).expect("state def");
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
    fn state_def_without_visibility_prefix_has_no_membership_visibility() {
        let (rest, node) = state_def(input("state def S1;")).expect("state def");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(node.value.membership.visibility, None);
    }

    #[test]
    fn state_usage_visibility_prefix_is_captured_on_membership() {
        let source = input("protected state s1 : $::Modes::S1;");
        let (_, node) = state_usage(source).expect("state usage");
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Protected)
        );
        assert_eq!(
            node.value.membership.kind,
            crate::ast::MembershipKind::FeatureMembership
        );
        assert_eq!(
            node.value
                .type_name
                .and_then(|id| crate::parser::usage::reference_text(source, id))
                .as_deref(),
            Some("$::Modes::S1")
        );
    }

    #[test]
    fn state_usage_without_visibility_prefix_has_no_membership_visibility() {
        let (_, node) = state_usage(input("state s1 : S1;")).expect("state usage");
        assert_eq!(node.value.membership.visibility, None);
    }

    #[test]
    fn then_state_target_is_an_arena_backed_reference() {
        let source = input("then Modes::ready;");
        let (rest, node) = super::then_stmt(source).expect("then state");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            crate::parser::usage::reference_text(source, node.value.state_reference).as_deref(),
            Some("Modes::ready")
        );
    }

    #[test]
    fn shorthand_accept_transition_parses_without_transition_keyword() {
        let (rest, node) = super::transition_shorthand(input("accept 'Start Signal' then on;"))
            .expect("shorthand accept transition");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(node.value.accept.is_some());
        assert!(node.value.name.is_none());
        assert!(node.value.source.is_none());
    }
}

#[cfg(test)]
mod state_body_member_tests {
    use super::*;

    fn input(text: &str) -> Input<'_> {
        crate::parser::span::test_input(text)
    }

    /// Spec42 Gap 42: `attribute :>> isTriggerDuring;` (Systems Library `States.sysml`) is a
    /// typed attribute-usage member of a state body, not opaque recovery text.
    #[test]
    fn state_body_dispatches_an_attribute_redefinition_member() {
        let (rest, node) = state_def_body_element(input("attribute :>> isTriggerDuring;"))
            .expect("attribute member");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        let StateDefBodyElement::AttributeUsage(usage) = node.value else {
            panic!("expected AttributeUsage, got {:?}", node.value);
        };
        assert!(usage.value.redefines.is_some());
        assert!(usage.value.name.is_none());
    }

    /// Spec42 Gap 42: `action :>> subactions :> middle { }` declares an anonymous action usage
    /// whose leading specialization clauses stand in for the name.
    #[test]
    fn state_body_dispatches_an_anonymous_action_redefinition_member() {
        let (rest, node) = state_def_body_element(input("action :>> subactions :> middle { }"))
            .expect("action member");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        let StateDefBodyElement::ActionUsage(usage) = node.value else {
            panic!("expected ActionUsage, got {:?}", node.value);
        };
        assert!(usage.value.redefines.is_some());
        assert!(usage.value.subsets.is_some());
        assert!(usage.value.name.is_none());
    }

    /// elan8/spec42#619: an unnamed state usage whose specialization stands in for its name, in
    /// every spelling the grammar admits, as `part` and `action` already accept.
    #[test]
    fn state_body_dispatches_an_anonymous_state_redefinition_member() {
        for text in [
            "state :>> logic { attribute added : Real = 1; }",
            "state redefines logic { attribute added : Real = 1; }",
            "state :> logic { }",
            "state subsets logic { }",
            "state ::> logic;",
            "state references logic;",
            "state <'S1'> :>> logic { }",
        ] {
            let (rest, node) = state_def_body_element(input(text)).unwrap_or_else(|error| {
                panic!("{text}: {error:?}");
            });
            assert!(
                rest.fragment().is_empty(),
                "{text}: rest {:?}",
                rest.fragment()
            );
            let StateDefBodyElement::StateUsage(usage) = node.value else {
                panic!("{text}: expected StateUsage, got {:?}", node.value);
            };
            assert!(usage.value.name.is_none(), "{text}");
            assert!(
                usage.value.redefines.is_some()
                    || usage.value.subsets.is_some()
                    || !usage.value.references.is_empty(),
                "{text}: the specialization is kept"
            );
        }
    }

    /// A state named `redefinesX` or a keyword-led name must still be a name.
    #[test]
    fn a_state_named_like_a_specialization_keyword_prefix_keeps_its_name() {
        for name in ["redefinesX", "subsetsAll", "referencesList"] {
            let text = format!("state {name};");
            let (_, node) = state_def_body_element(input(&text)).expect("named state");
            let StateDefBodyElement::StateUsage(usage) = node.value else {
                panic!("{text}: expected StateUsage");
            };
            assert!(usage.value.name.is_some(), "{text}");
        }
    }

    /// Spec42 Gap 42: the Systems Library's per-end-multiplicity succession spelling.
    #[test]
    fn state_body_dispatches_a_succession_member() {
        let src = input(
            "succession stateSequencing first [0..1] exclusiveStates then [0..1] exclusiveStates;",
        );
        let (rest, node) = state_def_body_element(src).expect("succession member");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        let StateDefBodyElement::SuccessionUsage(usage) = node.value else {
            panic!("expected SuccessionUsage, got {:?}", node.value);
        };
        assert_eq!(
            usage
                .value
                .name
                .map(|n| crate::parser::lex::name_bytes(src, n)),
            Some(&b"stateSequencing"[..])
        );
        assert!(usage.value.source_multiplicity.is_some());
        assert!(usage.value.target_multiplicity.is_some());
    }

    /// Spec42 Gap 42: `assert constraint { ... }` is a typed member of a state body.
    #[test]
    fn state_body_dispatches_an_assert_constraint_member() {
        let (rest, node) =
            state_def_body_element(input("assert constraint { notEmpty(exclusiveStates) }"))
                .expect("assert constraint member");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(matches!(
            node.value,
            StateDefBodyElement::AssertConstraint(_)
        ));
    }

    /// Review comment 1: `ref concern foo : Foo;` used to fall through the generic `RefDecl`
    /// fallback with `kind_keyword` hardcoded to `None` (only the literal, non-`RefDeclKind`
    /// `state` token was recognized here), so `concern` was misread as the declared name and
    /// `foo : Foo` was silently discarded as unparsed shorthand.
    #[test]
    fn state_body_ref_decl_recognizes_a_non_state_kind_keyword() {
        let src = input("ref concern foo : Foo;");
        let (rest, node) = state_def_body_element(src).expect("ref concern member");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        let StateDefBodyElement::Ref(decl) = node.value else {
            panic!("expected Ref, got {:?}", node.value);
        };
        assert_eq!(
            decl.value.kind_keyword,
            Some(crate::ast::RefDeclKind::Concern)
        );
        assert_eq!(
            decl.value
                .name
                .map(|n| crate::parser::lex::name_bytes(src, n)),
            Some(&b"foo"[..]),
            "the declared name must not be the swallowed kind keyword"
        );
        assert!(
            decl.value.typing.is_some(),
            "the `: Foo` typing clause must not be silently discarded"
        );
    }

    /// The pre-existing `ref state <name>` fallback shape (well-formed input is routed earlier
    /// through the typed `StateUsage` production; this exercises the generic `RefDecl` fallback
    /// directly, same as before the fix) must keep working: `state` is not a `RefDeclKind` and
    /// `kind_keyword` stays `None`.
    #[test]
    fn state_body_ref_decl_still_accepts_the_legacy_state_fallback_spelling() {
        let src = input("ref state fallbackName;");
        let (rest, node) = state_ref(src).expect("ref state fallback");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(node.value.kind_keyword, None);
        assert_eq!(
            node.value
                .name
                .map(|n| crate::parser::lex::name_bytes(src, n)),
            Some(&b"fallbackName"[..])
        );
    }
}

#[cfg(test)]
mod state_body_span_tests {
    use crate::ast::{Body, PackageBodyElement, RootElement, StateDefBodyElement};

    #[test]
    fn state_body_wrappers_cover_the_authored_members() {
        let source = "state def Machine { private state ready { do action work; } entry action initialize; ref port p; }";
        let document = crate::parse(source).expect("state definition");
        let RootElement::Member(member) = &document.root.elements[0].value else {
            panic!("expected root member");
        };
        let PackageBodyElement::StateDef(state) = &member.value else {
            panic!("expected state definition");
        };
        let Body::Brace { elements, .. } = &state.body else {
            panic!("expected state definition body");
        };
        let authored = |span: crate::ast::Span| &source[span.offset..span.offset + span.len];
        assert_eq!(
            elements
                .iter()
                .map(|node| authored(node.span))
                .collect::<Vec<_>>(),
            [
                "private state ready { do action work; }",
                "entry action initialize;",
                "ref port p;"
            ]
        );
        let StateDefBodyElement::StateUsage(nested) = &elements[0].value else {
            panic!("expected nested state");
        };
        let Body::Brace { elements, .. } = &nested.body else {
            panic!("expected nested state body");
        };
        assert_eq!(authored(elements[0].span), "do action work;");
    }
}

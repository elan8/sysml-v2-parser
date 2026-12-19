//! Shared occurrence-style body parsing for occurrence defs and generic `DefinitionBody` users.

use crate::ast::{
    AssertConstraintMember, DefinitionBody, DefinitionBodyElement, Membership, Node,
    OccurrenceBodyElement, OccurrenceUsage, OccurrenceUsageBody, OccurrenceUsagePrefix,
    ParseErrorNode, SuccessionUsage,
};
use crate::parser::attribute::attribute_usage;
use crate::parser::body::parse_structured_brace_members;
use crate::parser::build_recovery_error_node_from_span;
use crate::parser::constraint::constraint_def_body;
use crate::parser::expr::path_expression;
use crate::parser::flow::flow_usage_member;
use crate::parser::lex::{
    name, qualified_reference, recover_body_element, reference_path, starts_with_keyword,
    visibility_prefix, ws1, ws_and_notes,
};
use crate::parser::node_from_to;
use crate::parser::occurrence_prefix::{
    next_word_is_reserved, occurrence_usage_prefix, optional_keyword_token,
};
use crate::parser::part::{bind_, exhibit_state_as_state_usage, part_usage};
use crate::parser::requirement::satisfy;
use crate::parser::usage::{
    multiplicity_node as multiplicity_parser, optional_typings, specialization_clauses,
};
use crate::parser::Input;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::combinator::{map, opt};
use nom::sequence::preceded;
use nom::IResult;
use nom::Parser;

pub(crate) const OCCURRENCE_BODY_STARTERS: &[&[u8]] = &[
    b"dependency",
    b"package",
    b"library",
    b"standard",
    b"protected",
    b"public",
    b"allocate",
    b"bind",
    b"doc",
    b"event",
    // `assert`, `not` and `satisfy` are the three FIRST tokens of a `SatisfyRequirementUsage`;
    // see `PART_BODY_STARTERS` for why all three have to be recovery boundaries.
    b"assert",
    b"not",
    b"satisfy",
    b"requirement",
    b"concern",
    b"attribute",
    // `occurrence_body_element` owns keyword-less redefinition feature bindings. These three
    // are their complete prefix FIRST set, so recovery before a later valid binding does not
    // swallow that sibling into the malformed span.
    b":>>",
    b":>",
    b"redefines",
    b"flow",
    b"first",
    b"message",
    b"succession",
    b"part",
    b"individual",
    b"occurrence",
    b"snapshot",
    b"timeslice",
    b"@",
    b"#",
    b"end",
    b"ref",
    b"abstract",
    b"private",
    b"in",
    b"connection",
    // The rest of FIRST(`OccurrenceUsagePrefix`) -- `#`, `abstract`, `in`, `individual`, `ref`,
    // `snapshot` and `timeslice` are already listed above. See
    // `planning/occurrence-usage-prefix-matrix.md` §4.
    b"constant",
    b"derived",
    b"inout",
    b"out",
    b"variation",
];

/// `;` or brace body with occurrence-style members (`attribute`, `part`, `occurrence`, …).
pub(crate) fn occurrence_definition_body(input: Input<'_>) -> IResult<Input<'_>, DefinitionBody> {
    occurrence_definition_body_with_labels(
        input,
        "definition body",
        "recovered_definition_body_element",
    )
}

pub(crate) fn occurrence_def_definition_body(
    input: Input<'_>,
) -> IResult<Input<'_>, DefinitionBody> {
    occurrence_definition_body_with_labels(
        input,
        "occurrence definition body",
        "recovered_occurrence_def_body_element",
    )
}

fn occurrence_definition_body_with_labels<'a>(
    input: Input<'a>,
    scope_label: &'static str,
    recovery_code: &'static str,
) -> IResult<Input<'a>, DefinitionBody> {
    let (input, _) = ws_and_notes(input)?;
    if input.fragment().starts_with(b";") {
        let semicolon_start = input;
        let (input, _) = tag(&b";"[..]).parse(semicolon_start)?;
        return Ok((
            input,
            DefinitionBody::Semicolon {
                semicolon_span: crate::parser::span::span_from_to(semicolon_start, input),
            },
        ));
    }
    let (input, members) = parse_structured_brace_members(
        input,
        OCCURRENCE_BODY_STARTERS,
        scope_label,
        recovery_code,
        |input| {
            let start = input;
            let (input, element) = nom::combinator::map(
                occurrence_body_element,
                DefinitionBodyElement::OccurrenceMember,
            )
            .parse(input)?;
            Ok((input, node_from_to(start, input, element)))
        },
        |start, end| {
            let recovery = build_recovery_error_node_from_span(
                start,
                end,
                OCCURRENCE_BODY_STARTERS,
                scope_label,
                recovery_code,
            );
            node_from_to(
                start,
                end,
                DefinitionBodyElement::Error(node_from_to(start, end, recovery)),
            )
        },
    )?;
    Ok((input, members.into_body()))
}

/// Everything an occurrence usage's head contributes beyond the shared `OccurrenceUsagePrefix`.
///
/// `then` is a `SourceSuccessionMember` and the visibility keyword is a `MemberPrefix`, so both
/// sit outside the prefix and outside the usage; `event` and `occurrence` are kind keywords that
/// follow it. None of the four is a prefix slot.
struct OccurrenceHead {
    prefix: OccurrenceUsagePrefix,
    then_span: Option<crate::ast::Span>,
    is_event: bool,
    /// `EventOccurrenceUsage`'s first alternative -- `event <path>` names an existing occurrence
    /// rather than declaring one, so there is no declaration label to read.
    is_event_reference: bool,
    /// See `OccurrenceUsage::has_occurrence_keyword`.
    has_occurrence_keyword: bool,
    membership: Membership,
}

/// The four spellings that share one `OccurrenceUsagePrefix`, parsed as one production.
///
/// ```text
/// OccurrenceUsage      = OccurrenceUsagePrefix 'occurrence' Usage                    -- BNF 573
/// IndividualUsage      = BasicUsagePrefix 'individual' UsageExtensionKeyword* Usage  -- 576
/// PortionUsage         = BasicUsagePrefix 'individual'? PortionKind
///                        UsageExtensionKeyword* Usage                                -- 580
/// EventOccurrenceUsage = OccurrenceUsagePrefix 'event'
///                        ( OwnedReferenceSubsetting FeatureSpecializationPart?
///                        | 'occurrence' UsageDeclaration? ) UsageCompletion           -- 589
/// ```
///
/// The prefix is identical in all four -- `IndividualUsage` and `PortionUsage` inline the same
/// slots instead of naming the production -- so what distinguishes them is which slots were
/// authored and which kind keyword follows, not which prefix grammar applies. Parsing them as one
/// production is what makes `individual snapshot s : Ind;` and `in individual :>> testVehicle :
/// TestVehicle1 { … }` parse: both are in the pinned corpus, and both were recovery nodes while
/// four separate parsers each accepted a different subset of the prefix.
///
/// Wrapped in a reference transaction because a `UsageExtensionKeyword` allocates an arena entry
/// for its qualified name before the production is known to apply.
pub(crate) fn occurrence_usage(input: Input<'_>) -> IResult<Input<'_>, Node<OccurrenceUsage>> {
    // The production has keyword-less spellings (`individual snapshot s : Ind;`), so the guard
    // asks whether any word this production can begin with leads: `then`, visibility, a prefix
    // slot keyword or `#` extension, `event`, or `occurrence`. Exact word matches, not first
    // bytes, so `attribute`/`part`/... members refuse here instead of parsing a whole prefix
    // inside an arena transaction and rolling it back.
    if !crate::parser::occurrence_prefix::could_start_occurrence_usage(input) {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    }
    crate::parser::span::reference_transaction(input, occurrence_usage_inner)
}

fn occurrence_usage_inner(input: Input<'_>) -> IResult<Input<'_>, Node<OccurrenceUsage>> {
    let (input, _) = ws_and_notes(input)?;
    // The node's own span has to start at the first authored token, not at the kind keyword:
    // every prefix span it now records sits ahead of the declaration, and deserialization checks
    // that each one lies inside the node that owns it.
    let start = input;
    // `DefinitionBodyItem = ( SourceSuccessionMember )? OccurrenceUsageMember`, and
    // `OccurrenceUsageMember = MemberPrefix …`, so `then` precedes the visibility keyword, which
    // precedes the usage's own prefix.
    let (input, then_span) = optional_keyword_token(input, b"then")?;
    let (input, (visibility_span, visibility)) = visibility_prefix(input)?;
    let (input, prefix) = occurrence_usage_prefix(input)?;
    let (input, event_span) = optional_keyword_token(input, b"event")?;
    // `occurrence` is optional only after `event`: `EventOccurrenceUsage`'s first alternative
    // names an existing occurrence (`event someOccurrence;`, OMG spec Annex
    // `17b-Sequence-Modeling.sysml`).
    let (input, occurrence_span) = optional_keyword_token(input, b"occurrence")?;
    let has_kind_keyword = event_span.is_some() || occurrence_span.is_some();
    // `IndividualUsage` and `PortionUsage` are the two spellings with no kind keyword of their
    // own; each requires the prefix slot that names it. Without one of those slots there is no
    // production here, and consuming the prefix anyway would turn a sibling family's declaration
    // into an occurrence usage.
    if !has_kind_keyword && prefix.individual_span().is_none() && prefix.portion().is_none() {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    }
    // `ref individual item :>> driver : Alice;` (`training/28. Individuals/Individuals and Time
    // Slices.sysml:10`) is an `ItemUsage` whose prefix happens to end where this one would: the
    // next token is `item`, that family's kind keyword, not a declaration label. A reserved
    // keyword can never be an unquoted declaration name, so the keyword-less spellings refuse it
    // and leave the member to the family that owns it.
    if !has_kind_keyword && next_word_is_reserved(input) {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    }
    let (rest, usage) = occurrence_usage_tail(
        input,
        OccurrenceHead {
            prefix,
            then_span,
            is_event: event_span.is_some(),
            is_event_reference: event_span.is_some() && occurrence_span.is_none(),
            has_occurrence_keyword: occurrence_span.is_some(),
            membership: Membership::feature(visibility, visibility_span),
        },
    )?;
    Ok((rest, node_from_to(start, rest, usage.value)))
}

fn occurrence_usage_tail(
    input: Input<'_>,
    head: OccurrenceHead,
) -> IResult<Input<'_>, Node<OccurrenceUsage>> {
    let start = input;
    let (input, short_name) = crate::parser::lex::short_name_prefix(input)?;
    let (input, _) = ws_and_notes(input)?;
    // §6 G22: `occurrence :>> causes;` redefines an inherited occurrence without renaming it, so
    // the declaration name is optional. The keyword-less event form instead references an
    // existing occurrence and may use a dotted/qualified path.
    let (input, name, occurrence_reference) = if head.is_event_reference {
        let (input, reference) = reference_path(input)?;
        (input, None, Some(reference))
    } else if starts_specialization_or_body(input) {
        (input, None, None)
    } else {
        let (input, name) = name(input)?;
        (input, Some(name), None)
    };
    // BNF puts the multiplicity directly after the identification, before the typing part:
    // `event occurrence zeroCrossingEvents[0..*] : ZeroCrossingEventDef { ... }` (Domain
    // Libraries/Analysis/StateSpaceRepresentation.sysml). The emitter canonicalizes it to the
    // after-type position, which reparses below into the same AST.
    let (input, early_multiplicity) =
        opt(preceded(ws_and_notes, multiplicity_parser)).parse(input)?;
    let (input, leading_clauses) = specialization_clauses(input)?;
    let (input, type_name) = optional_typings(input)?;
    let type_is_conjugated = type_name
        .as_ref()
        .is_some_and(|(_, is_conjugated, _, _)| *is_conjugated);
    let type_name = type_name.and_then(|(_, _, targets, _)| targets.first().copied());
    // GH-51: real usage carries a multiplicity here (`causes[1..*]`); see `OccurrenceUsage::
    // multiplicity`'s doc comment.
    let (input, late_multiplicity) =
        opt(preceded(ws_and_notes, multiplicity_parser)).parse(input)?;
    let multiplicity = early_multiplicity.or(late_multiplicity);
    // `#73`: `abstract occurrence situations : Situation[*] nonunique;` — feature modifiers after
    // multiplicity; without skipping them the usage fails and becomes `KermlFeatureDecl`.
    let (input, _) = crate::parser::usage::skip_usage_feature_modifiers(input)?;
    let (input, trailing_clauses) = specialization_clauses(input)?;
    // Optional value clause, e.g. `in occurrence terminatedOccurrence default that as
    // Occurrence { ... }` (Systems Library `Actions.sysml`).
    let (input, value) = opt(crate::parser::feature_value::feature_value_part).parse(input)?;
    let (input, body) = occurrence_usage_body(input)?;
    // `Usage = UsageDeclaration UsageCompletion`, and `UsageCompletion` is only the optional
    // value followed by `UsageBody` (SysML BNF 305-315; Pilot `SysML.xtext` 360-369).
    // Specializations therefore end before the body. A speculative post-body `:>>` previously
    // stole the next anonymous feature binding from this enclosing occurrence body, then failed
    // when that sibling's `=` was not a terminator for the nested occurrence.
    let subsets = trailing_clauses
        .subsets
        .map(|(name, _filter)| name)
        .or_else(|| leading_clauses.subsets.map(|(name, _filter)| name));
    let redefines = trailing_clauses.redefines.or(leading_clauses.redefines);
    let references = crate::parser::usage::append_single_target_subsettings(
        leading_clauses.references,
        trailing_clauses.references,
    );
    let crosses = crate::parser::usage::append_single_target_subsettings(
        leading_clauses.crosses,
        trailing_clauses.crosses,
    );
    let intersects = trailing_clauses.intersects.or(leading_clauses.intersects);
    Ok((
        input,
        node_from_to(
            start,
            input,
            OccurrenceUsage {
                short_name,
                prefix: head.prefix,
                then_span: head.then_span,
                is_event: head.is_event,
                has_occurrence_keyword: head.has_occurrence_keyword,
                name,
                occurrence_reference,
                type_name,
                type_is_conjugated,
                multiplicity,
                subsets,
                redefines,
                references,
                crosses,
                intersects,
                value,
                body,
                membership: head.membership,
            },
        ),
    ))
}

/// True when the next token starts a specialization clause, a typing clause, or the body -- i.e.
/// the usage has no name of its own.
fn starts_specialization_or_body(input: Input<'_>) -> bool {
    let Ok((peek, _)) = ws_and_notes(input) else {
        return false;
    };
    let frag = peek.fragment();
    frag.starts_with(b":") || frag.starts_with(b"{") || frag.starts_with(b";")
}

fn occurrence_usage_body(input: Input<'_>) -> IResult<Input<'_>, OccurrenceUsageBody> {
    let (input, _) = ws_and_notes(input)?;
    alt((
        crate::parser::body::semicolon_body,
        occurrence_usage_body_brace,
    ))
    .parse(input)
}

/// `individual`/`portion` occurrence usages recurse through this brace body the same way
/// `parse_structured_brace_members`/`package_body_brace` recurse through theirs (an `individual
/// part x : T { individual y : U { ... } }` chain), so it needs the same stack-overflow guard --
/// at body entry, and again before each member (see `with_nested_body_stack`'s doc comment).
/// Unguarded, this was the one nesting loop the `VehicleIndividuals.sysml` fix (which patched the
/// two loops above) missed: an `individual x : T { doc /* ... */ ... }` chain ~30 levels deep
/// (well within `MAX_SYNTAX_NESTING`) overflowed the default 8 MiB thread stack in a debug build.
fn occurrence_usage_body_brace(input: Input<'_>) -> IResult<Input<'_>, OccurrenceUsageBody> {
    crate::parser::stack::with_nested_body_stack(move || occurrence_usage_body_brace_inner(input))
}

fn occurrence_usage_body_brace_inner(input: Input<'_>) -> IResult<Input<'_>, OccurrenceUsageBody> {
    let open_start = input;
    let (mut input, _) = tag(&b"{"[..]).parse(open_start)?;
    let open_span = crate::parser::span::span_from_to(open_start, input);
    let mut elements = Vec::new();
    loop {
        // `OccurrenceBodyElement` includes `AnnotatingElement`; retain a bare regular comment
        // for that dispatcher rather than consuming it as lexical trivia at the body boundary.
        let (next, _) = crate::parser::lex::ws_and_notes(input)?;
        input = next;
        if input.fragment().is_empty() || input.fragment().starts_with(b"}") {
            let (input, close) = crate::parser::body::close_or_end_of_input(input)?;
            return Ok((
                input,
                OccurrenceUsageBody::Brace {
                    open_span,
                    elements,
                    close,
                },
            ));
        }
        let reference_checkpoint = input.extra.reference_checkpoint();
        // Probe again before the member, same as `parse_structured_brace_members_inner`/
        // `package_body_brace_inner`: the entry check above cannot see this member's own header
        // or a following `doc` chain.
        match crate::parser::stack::with_nested_body_stack(|| occurrence_body_element(input)) {
            Ok((next, element)) => {
                if next.location_offset() == input.location_offset() {
                    input.extra.rollback_references(reference_checkpoint);
                    return Err(nom::Err::Error(nom::error::Error::new(
                        input,
                        nom::error::ErrorKind::Many0,
                    )));
                }
                elements.push(element);
                input = next;
            }
            Err(_) => {
                input.extra.rollback_references(reference_checkpoint);
                let start_unknown = input;
                let (next, _) = recover_body_element(input, OCCURRENCE_BODY_STARTERS)?;
                if next.location_offset() == start_unknown.location_offset() {
                    let (closing, _) = crate::parser::body::advance_to_closing_brace_or_end(input)?;
                    let recovery = build_recovery_error_node_from_span(
                        start_unknown,
                        closing,
                        OCCURRENCE_BODY_STARTERS,
                        "occurrence body",
                        "recovered_occurrence_body_element",
                    );
                    let node: Node<ParseErrorNode> = node_from_to(start_unknown, closing, recovery);
                    elements.push(node_from_to(
                        start_unknown,
                        closing,
                        OccurrenceBodyElement::Error(node),
                    ));
                    let (input, close) = crate::parser::body::close_or_end_of_input(closing)?;
                    return Ok((
                        input,
                        OccurrenceUsageBody::Brace {
                            open_span,
                            elements,
                            close,
                        },
                    ));
                }
                let recovery = build_recovery_error_node_from_span(
                    start_unknown,
                    next,
                    OCCURRENCE_BODY_STARTERS,
                    "occurrence body",
                    "recovered_occurrence_body_element",
                );
                let node: Node<ParseErrorNode> = node_from_to(start_unknown, next, recovery);
                elements.push(node_from_to(
                    start_unknown,
                    next,
                    OccurrenceBodyElement::Error(node),
                ));
                input = next;
            }
        }
    }
}

pub(crate) fn occurrence_body_element(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<OccurrenceBodyElement>> {
    if let Ok(member) = crate::parser::package::definition_package_member(
        input,
        OccurrenceBodyElement::Package,
        OccurrenceBodyElement::LibraryPackage,
    ) {
        return Ok(member);
    }
    if let Ok((next, member)) = crate::parser::metadata_annotation::extended_definition(input) {
        return Ok((
            next,
            crate::parser::node_from_to(
                input,
                next,
                OccurrenceBodyElement::ExtendedDefinition(Box::new(member)),
            ),
        ));
    }
    if let Ok((next, member)) = crate::parser::metadata_annotation::extended_usage(input) {
        return Ok((
            next,
            crate::parser::node_from_to(
                input,
                next,
                OccurrenceBodyElement::ExtendedUsage(Box::new(member)),
            ),
        ));
    }

    // Member boundary: `ws_and_notes` leaves a bare `/* ... */` for this scope's
    // annotating member, which is the `Comment` production's keyword-less spelling.
    let (input, _) = crate::parser::lex::ws_and_notes(input)?;
    let start = input;
    // A `#tag` run and a leading `ref` are both `OccurrenceUsagePrefix` slots that a sibling
    // production in this scope would otherwise claim first; see
    // `occurrence_prefix::starts_contended_prefix`.
    if crate::parser::occurrence_prefix::starts_contended_prefix(start) {
        // `ConnectionUsage` owns its `#tag` and `ref` prefixes; see
        // `planning/connection-usage-prefix-matrix.md`.
        if crate::parser::occurrence_prefix::kind_keyword_follows(start, b"connection") {
            if let Ok((next, usage)) = crate::parser::part::connection_usage_member(start) {
                let elem = OccurrenceBodyElement::ConnectionUsage(Box::new(usage));
                return Ok((next, node_from_to(start, next, elem)));
            }
        }
        if let Ok((next, usage)) = occurrence_usage(start) {
            let elem = OccurrenceBodyElement::OccurrenceUsage(Box::new(usage));
            return Ok((next, node_from_to(start, next, elem)));
        }
        if let Ok((next, usage)) = satisfy(start) {
            let elem = OccurrenceBodyElement::Satisfy(Box::new(usage));
            return Ok((next, node_from_to(start, next, elem)));
        }
        if let Ok((next, usage)) = crate::parser::item::item_usage(start) {
            let elem = OccurrenceBodyElement::ItemUsage(usage);
            return Ok((next, node_from_to(start, next, elem)));
        }
        if let Ok((next, usage)) = part_usage(start) {
            let elem = OccurrenceBodyElement::PartUsage(Box::new(usage));
            return Ok((next, node_from_to(start, next, elem)));
        }
    }
    let (input, elem) = alt((
        // Grouped into a sub-`alt` to stay under nom's 21-branch limit.
        alt((
            map(
                crate::parser::body::annotating_member,
                OccurrenceBodyElement::Annotating,
            ),
            map(
                crate::parser::dependency::dependency,
                OccurrenceBodyElement::Dependency,
            ),
        )),
        // Both `#` productions, in the order the grammar disambiguates them: the `ExtendedUsage`
        // member spelling requires its own `;`/`{`, so a head without one falls through to the
        // `PrefixMetadataMember` spelling, which leaves the prefixed declaration for the next
        // member iteration. Grouped into a sub-`alt` to stay under nom's 21-branch limit.
        alt((
            map(
                crate::parser::metadata_annotation::metadata_keyword_usage,
                OccurrenceBodyElement::MetadataKeywordUsage,
            ),
            map(
                crate::parser::metadata_annotation::metadata_keyword_prefix,
                OccurrenceBodyElement::MetadataKeywordUsage,
            ),
        )),
        map(
            assert_constraint_member,
            OccurrenceBodyElement::AssertConstraint,
        ),
        map(attribute_usage, OccurrenceBodyElement::AttributeUsage),
        // §6 G15: keyword-less `:>> name (= value)? (;|{ ... })` redefinition binding.
        map(
            crate::parser::attribute::redefinition_feature_binding,
            OccurrenceBodyElement::AttributeUsage,
        ),
        map(flow_usage_member, OccurrenceBodyElement::FlowUsage),
        // `BindingConnectorAsUsage` is a `NonOccurrenceUsageElement`, which an occurrence
        // definition body admits through `DefinitionBodyItem` (SysML BNF 237-247, 349-353,
        // 702-707; the pinned Pilot SysML grammar agrees). Reuse its typed parser so connector
        // ends and an optional usage body remain source-backed rather than becoming recovery.
        map(bind_, OccurrenceBodyElement::Bind),
        map(succession_usage, OccurrenceBodyElement::SuccessionUsage),
        // `satisfy`, and the `requirement` and `concern` usages it refers to, which
        // `DefinitionBody` admits whatever the definition kind (`NonOccurrenceUsageElement`).
        // Grouped to stay under nom's 21-branch limit.
        alt((
            map(satisfy, |n| OccurrenceBodyElement::Satisfy(Box::new(n))),
            map(
                crate::parser::requirement::requirement_usage,
                OccurrenceBodyElement::RequirementUsage,
            ),
            map(
                crate::parser::requirement::concern_usage,
                OccurrenceBodyElement::ConcernUsage,
            ),
        )),
        // Before `end_decl`, which refuses a kind keyword after `end`: `end port p : P;` is a
        // port usage that is an end. `port_usage` refuses by lookahead unless `port` follows.
        map(crate::parser::port::port_usage, |n| {
            OccurrenceBodyElement::PortUsage(Box::new(n))
        }),
        // Allocation / connection ends in structured definition bodies (`allocation def { end …; }`).
        map(
            crate::parser::connector::end_decl,
            OccurrenceBodyElement::EndDecl,
        ),
        // §6 G17: a nested `allocate` decomposing the enclosing allocation usage.
        map(
            crate::parser::part::allocate_,
            OccurrenceBodyElement::Allocate,
        ),
        map(part_usage, |p| {
            OccurrenceBodyElement::PartUsage(Box::new(p))
        }),
        // GH-87: `item x;` inside an occurrence body -- `item_usage` already fully supports the
        // bare (untyped, no value) form, it just wasn't dispatched here (`part_usage` above
        // already was).
        map(
            crate::parser::item::item_usage,
            OccurrenceBodyElement::ItemUsage,
        ),
        map(occurrence_usage, |n| {
            OccurrenceBodyElement::OccurrenceUsage(Box::new(n))
        }),
        // §6 G30: `exhibit (state)? <name> ...` inside occurrence/snapshot bodies (found while
        // closing G15/G18 — real usage: `exhibit vehicleStates.on { ... }` in OMG spec Annex
        // `6-Individual and Snapshots.sysml`).
        map(
            exhibit_state_as_state_usage,
            OccurrenceBodyElement::StateUsage,
        ),
        map(crate::parser::part::connection_usage_member, |n| {
            OccurrenceBodyElement::ConnectionUsage(Box::new(n))
        }),
        // `perform action …` before bare `perform …`, as every other owning body orders them.
        map(crate::parser::part::perform_action_decl, |n| {
            OccurrenceBodyElement::Perform(Box::new(n))
        }),
        map(crate::parser::part::perform_usage, |n| {
            OccurrenceBodyElement::Perform(Box::new(n))
        }),
        // Last of the structured arms: `ref_decl` accepts a bare `ref` with no kind keyword, so
        // trying it earlier would claim members the kinded parsers above own.
        map(
            crate::parser::connector::ref_decl,
            OccurrenceBodyElement::RefDecl,
        ),
        // Last, so every keyword-led member above keeps priority over the keyword-less usage.
        map(
            crate::parser::attribute::default_reference_member,
            |usage| OccurrenceBodyElement::DefaultReferenceUsage(Box::new(usage)),
        ),
    ))
    .parse(input)?;
    Ok((input, node_from_to(start, input, elem)))
}

/// Standalone succession usage: `succession` multiplicity? (`first` multiplicity? source)?
/// `then` multiplicity? target `;` or `{ ... }`. Distinct from `succession flow X to Y;`
/// (handled by `flow_usage_member`, which requires the `flow` keyword right after
/// `succession`) and from the action-body `first ... then ...` control node (`FirstStmt`,
/// only valid inside an action body). Real usage from the SysML Systems Library
/// (`Flows.sysml`): `succession [seBeforeNum] first [0..1] sourceEvent then [0..1] self;`.
pub(crate) fn succession_usage(input: Input<'_>) -> IResult<Input<'_>, Node<SuccessionUsage>> {
    let Ok((peek, _)) = ws_and_notes(input) else {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    };
    if !crate::parser::occurrence_prefix::kind_keyword_follows(input, b"succession")
        && !starts_with_keyword(peek.fragment(), b"first")
    {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    }
    crate::parser::span::reference_transaction(input, succession_usage_inner)
}

fn succession_usage_inner(input: Input<'_>) -> IResult<Input<'_>, Node<SuccessionUsage>> {
    let start = input;
    let (input, _) = ws_and_notes(input)?;
    let (input, (visibility_span, visibility)) = visibility_prefix(input)?;
    let (input, succession_keyword_span) = optional_keyword_token(input, b"succession")?;
    // GH-51: optional name for the succession usage itself (BNF `SuccessionAsUsage`'s
    // `('succession' UsageDeclaration)?` prefix), e.g. `succession causalOrdering first a then
    // b;` (real usage: Systems Library `Domain Libraries/Cause and Effect/
    // CausationConnections.sysml`) -- mirrors `action::succession_prefix`'s name-optionality
    // check for the sibling `first`-embedded form. `flow` is excluded so a malformed `succession
    // flow ...` that reaches this parser (normally claimed first by `flow_usage_member`) doesn't
    // misread the keyword as a name.
    // The `UsageDeclaration` after `succession` reaches `Identification`, so a short name may
    // precede the name or stand alone (`succession <'S1'> first a then b;`).
    let (input, short_name) = if succession_keyword_span.is_none() {
        (input, None)
    } else {
        crate::parser::lex::short_name_prefix(input)?
    };
    let (input, name) = if succession_keyword_span.is_none() {
        (input, None)
    } else {
        let (peek, _) = ws_and_notes(input)?;
        let frag = peek.fragment();
        // GH-92.3: a bare `:` (type clause with no name) also means "no name" here, e.g.
        // `succession : HappensJustBefore first a then b;` (`Vehicle Example/
        // VehicleIndividuals.sysml:49`) -- previously only "no name, `first`/multiplicity
        // follows directly" was recognized, so a leading `:` fell through to the name parser
        // below and failed outright.
        if starts_with_keyword(frag, b"first")
            || starts_with_keyword(frag, b"flow")
            || frag.starts_with(b"[")
            || (frag.starts_with(b":") && !frag.starts_with(b":>") && !frag.starts_with(b":>>"))
        {
            (input, None)
        } else {
            let (input, parsed_name) = preceded(ws_and_notes, name).parse(input)?;
            (input, Some(parsed_name))
        }
    };
    // GH-92.3: optional `: Type` clause on the succession usage itself, mirroring
    // `action::succession_prefix`'s identical `succession_type` handling for the sibling
    // action-body `first`-embedded form.
    let (input, type_name) = if succession_keyword_span.is_none() {
        (input, None)
    } else {
        let (peek, _) = ws_and_notes(input)?;
        if peek.fragment().starts_with(b":") && !peek.fragment().starts_with(b":>") {
            let (input, _) = preceded(ws_and_notes, tag(&b":"[..])).parse(input)?;
            let (input, type_name) = preceded(ws_and_notes, qualified_reference).parse(input)?;
            (input, Some(type_name))
        } else {
            (input, None)
        }
    };
    let (input, multiplicity) = opt(preceded(ws_and_notes, multiplicity_parser)).parse(input)?;
    let (input, _) = opt(preceded(ws_and_notes, preceded(tag(&b"first"[..]), ws1))).parse(input)?;
    let (input, source_multiplicity) =
        opt(preceded(ws_and_notes, multiplicity_parser)).parse(input)?;
    let (input, source) = preceded(ws_and_notes, path_expression).parse(input)?;
    let (input, _) = preceded(ws_and_notes, tag(&b"then"[..])).parse(input)?;
    let (input, target_multiplicity) =
        opt(preceded(ws_and_notes, multiplicity_parser)).parse(input)?;
    let (input, target) = preceded(ws_and_notes, path_expression).parse(input)?;
    let (input, body) = crate::parser::part::ref_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            SuccessionUsage {
                succession_keyword_span,
                name,
                short_name,
                type_name,
                multiplicity,
                source,
                source_multiplicity,
                target,
                target_multiplicity,
                body,
                membership: Membership::feature(visibility, visibility_span),
            },
        ),
    ))
}

pub(crate) fn assert_constraint_member(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<AssertConstraintMember>> {
    // Speculated at member starts it does not own; refuse by lookahead before entering an
    // arena transaction. See [`kind_keyword_follows`](crate::parser::occurrence_prefix::kind_keyword_follows).
    if !crate::parser::occurrence_prefix::kind_keyword_follows(input, b"assert") {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    }
    crate::parser::span::reference_transaction(input, assert_constraint_member_inner)
}

fn assert_constraint_member_inner(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<AssertConstraintMember>> {
    let start = input;
    let (input, (visibility_span, visibility)) =
        preceded(ws_and_notes, visibility_prefix).parse(input)?;
    let (input, _) = preceded(ws_and_notes, tag(&b"assert"[..])).parse(input)?;
    let (input, _) = ws1(input)?;
    let (input, is_negated) = opt(preceded(tag(&b"not"[..]), ws1))
        .parse(input)
        .map(|(i, o)| (i, o.is_some()))?;
    // GH-89: the `constraint` keyword itself is optional -- `assert <name> { ... }`, referencing
    // a previously-declared standalone `constraint` by name and rebinding its `in` parameters, is
    // real usage (`assert massAnalysis3 { in totalMass = mass; ... }`, Simple Tests/
    // ConstraintTest.sysml:78), richer than the already-supported `assert constraint ...` form.
    let (input, constraint_keyword) =
        opt(preceded(tag(&b"constraint"[..]), ws_and_notes)).parse(input)?;
    // With the `constraint` keyword this declares an `AssertConstraintUsage`, whose
    // `ConstraintUsageDeclaration` carries a full `Identification` (`assert constraint <'C1'>
    // c : C;`). The keyword-less form references an existing constraint and has none.
    let (input, short_name) = if constraint_keyword.is_some() {
        crate::parser::lex::short_name_prefix(input)?
    } else {
        (input, None)
    };
    let (input, _) = ws_and_notes(input)?;
    let (input, declaration_name, target) = if constraint_keyword.is_some()
        && (input.fragment().starts_with(b"{")
            || input.fragment().starts_with(b";")
            || (short_name.is_some() && input.fragment().starts_with(b":")))
    {
        (input, None, None)
    } else if constraint_keyword.is_some() {
        let (input, parsed_name) = name(input)?;
        (input, Some(parsed_name), None)
    } else {
        let (input, target) = reference_path(input)?;
        (input, None, Some(target))
    };
    let (input, type_name) = opt(preceded(
        preceded(ws_and_notes, tag(&b":"[..])),
        preceded(ws_and_notes, qualified_reference),
    ))
    .parse(input)?;
    let (input, body) = constraint_def_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            AssertConstraintMember {
                declaration_name,
                short_name,
                target,
                type_name,
                body,
                is_negated,
                membership: Membership::feature(visibility, visibility_span),
            },
        ),
    ))
}

/// PARSER_BACKLOG_ROADMAP.md §6, G3: `assert_constraint_member` never parsed a name at all, so
/// real usage like `assert constraint engineSelectionRational { }` (OMG spec Annex
/// `10b-Trade-off Among Alternative Configurations.sysml`) fell through to opaque recovery --
/// not just missing from `PartUsageBodyElement`, but unmodeled in the grammar entirely.
#[cfg(test)]
mod assert_constraint_name_tests {
    use super::*;

    fn input(text: &str) -> Input<'_> {
        crate::parser::span::test_input(text)
    }

    #[test]
    fn assert_constraint_accepts_a_name() {
        let source = input("assert constraint engineSelectionRational { }");
        let (rest, node) = assert_constraint_member(source).expect("named assert constraint");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value
                .declaration_name
                .map(|n| crate::parser::lex::name_bytes(source, n)),
            Some(&b"engineSelectionRational"[..])
        );
        assert!(node.value.target.is_none());
        assert!(!node.value.is_negated);
    }

    /// §6 G22 (found while fixing G4): the *typed* named form still fell through to opaque
    /// recovery after G3 added plain names. Real usage: OMG spec Annex `15_05-Unification of
    /// Expression and Constraint Definition.sysml`.
    #[test]
    fn assert_constraint_accepts_a_name_and_a_type() {
        let source = input(
            "assert constraint discBrakeFitConstraint_Alt: DiscBrakeFitConstraint_Alt { in wheel = WheelAssy::wheel; }",
        );
        let (rest, node) = assert_constraint_member(source).expect("typed assert constraint");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value
                .declaration_name
                .map(|n| crate::parser::lex::name_bytes(source, n)),
            Some(&b"discBrakeFitConstraint_Alt"[..])
        );
        assert_eq!(
            node.value
                .type_name
                .and_then(|id| crate::parser::usage::reference_text(source, id))
                .as_deref(),
            Some("DiscBrakeFitConstraint_Alt")
        );
    }

    /// §6 G17: an allocation usage body may decompose the outer allocation with nested
    /// `allocate` members. Real usage: OMG spec Annex `12b-Allocation.sysml`.
    #[test]
    fn occurrence_body_accepts_a_nested_allocate() {
        let (rest, node) = occurrence_body_element(input(
            "allocate torqueGenerator.generateTorque to powerTrain.engine.generateTorque;",
        ))
        .expect("nested allocate");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(matches!(node.value, OccurrenceBodyElement::Allocate(_)));
    }

    /// §6 G30: exhibit usages inside occurrence/snapshot bodies.
    #[test]
    fn occurrence_body_accepts_exhibit_state_usage() {
        let (rest, node) =
            occurrence_body_element(input("exhibit vehicleStates.on;")).expect("exhibit state");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(matches!(node.value, OccurrenceBodyElement::StateUsage(_)));
    }

    #[test]
    fn assert_constraint_anonymous_form_still_works() {
        let (rest, node) =
            assert_constraint_member(input("assert constraint { }")).expect("anonymous form");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(node.value.declaration_name, None);
        assert!(node.value.target.is_none());
    }

    #[test]
    fn assert_constraint_negated_named_form() {
        let source = input("assert not constraint c { }");
        let (rest, node) = assert_constraint_member(source).expect("negated named form");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value
                .declaration_name
                .map(|n| crate::parser::lex::name_bytes(source, n)),
            Some(&b"c"[..])
        );
        assert!(node.value.is_negated);
    }
}

#[cfg(test)]
mod membership_tests {
    use super::*;

    fn input(text: &str) -> Input<'_> {
        crate::parser::span::test_input(text)
    }

    #[test]
    fn occurrence_usage_captures_intersects() {
        let source = input("occurrence o1 : O1 intersects a;");
        let (rest, node) = occurrence_usage(source).expect("occurrence usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value
                .intersects
                .as_ref()
                .map(|n| crate::parser::usage::reference_list_text(source, &n.value.target)),
            Some("a".to_string())
        );
    }

    // --- parser work item 4b (final sweep): Membership on OccurrenceUsage/SuccessionUsage ---

    #[test]
    fn occurrence_usage_visibility_prefix_is_captured_on_membership() {
        let (_, node) =
            occurrence_usage(input("protected occurrence o1 : O1;")).expect("occurrence usage");
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Protected)
        );
        assert_eq!(
            node.value.membership.kind,
            crate::ast::MembershipKind::FeatureMembership
        );
    }

    #[test]
    fn occurrence_usage_without_visibility_prefix_has_no_membership_visibility() {
        let source = input("occurrence o1 : $::Occurrences::O1;");
        let (_, node) = occurrence_usage(source).expect("occurrence usage");
        assert_eq!(node.value.membership.visibility, None);
        assert_eq!(
            node.value
                .type_name
                .and_then(|id| crate::parser::usage::reference_text(source, id))
                .as_deref(),
            Some("$::Occurrences::O1")
        );
    }

    #[test]
    fn event_shorthand_keeps_its_dotted_reference_in_the_arena() {
        let source = input("event sequence.publishMessage;");
        let (rest, node) = occurrence_usage(source).expect("event reference");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(node.value.name.is_none());
        assert_eq!(
            node.value
                .occurrence_reference
                .and_then(|id| crate::parser::usage::reference_text(source, id))
                .as_deref(),
            Some("sequence.publishMessage")
        );
    }

    #[test]
    fn occurrence_usage_accepts_abstract_nonunique() {
        let source = input("abstract occurrence situations : Situation[*] nonunique;");
        let (rest, node) = occurrence_usage(source).expect("abstract nonunique occurrence");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value
                .prefix
                .basic()
                .expect("basic head")
                .ref_prefix
                .variance
                .as_ref()
                .map(|node| node.value),
            Some(crate::ast::DefinitionPrefix::Abstract)
        );
        assert_eq!(
            node.value
                .name
                .map(|n| crate::parser::lex::name_bytes(source, n)),
            Some(&b"situations"[..])
        );
    }

    #[test]
    fn individual_usage_visibility_prefix_is_captured_on_membership() {
        let (_, node) =
            occurrence_usage(input("private individual o1 : O1;")).expect("individual usage");
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Private)
        );
        assert!(node.value.prefix.individual_span().is_some());
    }

    #[test]
    fn snapshot_usage_visibility_prefix_is_captured_on_membership() {
        let (_, node) =
            occurrence_usage(input("public snapshot o1 : O1;")).expect("snapshot usage");
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Public)
        );
        assert_eq!(
            node.value.prefix.portion().map(|node| node.value),
            Some(crate::ast::OccurrencePortionKind::Snapshot)
        );
    }

    /// BNF places the multiplicity directly after the identification, before the typing part:
    /// `event occurrence zeroCrossingEvents[0..*] : ZeroCrossingEventDef` (Domain Libraries/
    /// Analysis/StateSpaceRepresentation.sysml). Surfaced by spec42 Gap 33 once action bodies
    /// dispatched `event` members through `occurrence_usage`.
    #[test]
    fn occurrence_usage_retains_multiplicity_authored_before_the_typing() {
        let (rest, node) = occurrence_usage(input("event occurrence z[0..*] : Z;"))
            .expect("event occurrence with early multiplicity");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(node.value.is_event);
        assert!(node.value.multiplicity.is_some());
        assert!(node.value.type_name.is_some());
    }

    #[test]
    fn timeslice_usage_visibility_prefix_is_captured_on_membership() {
        let (_, node) =
            occurrence_usage(input("protected timeslice o1 : O1;")).expect("timeslice usage");
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Protected)
        );
        assert_eq!(
            node.value.prefix.portion().map(|node| node.value),
            Some(crate::ast::OccurrencePortionKind::Timeslice)
        );
    }

    /// `SourceSuccessionMember = 'then' …` precedes `OccurrenceUsageMember`'s `MemberPrefix`, so
    /// a `then` form has no visibility of its own unless one is written after it.
    #[test]
    fn then_timeslice_usage_always_has_no_membership_visibility() {
        let (_, node) =
            occurrence_usage(input("then timeslice o1 : O1;")).expect("then timeslice usage");
        assert_eq!(node.value.membership.visibility, None);
        assert!(node.value.then_span.is_some());
    }

    #[test]
    fn succession_usage_visibility_prefix_is_captured_on_membership() {
        let (_, node) = succession_usage(input("protected succession first a then b;"))
            .expect("succession usage");
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Protected)
        );
        assert_eq!(
            node.value.membership.kind,
            crate::ast::MembershipKind::FeatureMembership
        );
    }

    #[test]
    fn succession_usage_without_visibility_prefix_has_no_membership_visibility() {
        let (_, node) =
            succession_usage(input("succession first a then b;")).expect("succession usage");
        assert_eq!(node.value.membership.visibility, None);
    }
}

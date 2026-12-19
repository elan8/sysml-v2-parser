//! Attribute definition and usage parsing.

use crate::ast::{
    AttributeBody, AttributeBodyElement, AttributeDef, AttributeUsage, DefaultReferenceUsage,
    InOut, Membership, Multiplicity, Node, SubsettingKind, SubsettingRelationship, TypingKind,
};
use crate::parser::body::parse_structured_brace_members;
use crate::parser::build_recovery_error_node_from_span;
use crate::parser::lex::{
    identification, name, qualified_reference, short_name_prefix, starts_with_keyword,
    subset_operator, ws1, ws_and_notes,
};
use crate::parser::node_from_to;
use crate::parser::usage::{
    feature_usage_header, multiplicity_node, optional_typings, prefix_redefinition_target,
    specialization_clauses, typing_node, typing_relationship_node,
};
use crate::parser::Input;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::combinator::{map, opt};
use nom::sequence::preceded;
use nom::IResult;
use nom::Parser;

const ATTRIBUTE_BODY_STARTERS: &[&[u8]] = &[
    b"dependency",
    b"doc",
    b"metadata",
    b"attribute",
    b"comment",
    b"@",
    b"#",
    b":>>",
    b":>",
    b":",
    b"redefines",
    b"ref",
    b"item",
    b"assert",
    b"constraint",
    b"requirement",
    b"concern",
    b"satisfy",
    b"private",
    b"derived",
    b"abstract",
    b"part",
    b"binding",
    b"connection",
    b"value",
    b"occurrence",
    // This body is shared with `item def` / `item` usage bodies, which own standalone
    // `SuccessionAsUsage` members -- `succession s first a then b;` and the bare
    // `first a then b;` spelling (`succession_usage` in `attribute_body_element`). Both have to
    // be recovery boundaries so a malformed sibling before one does not swallow it.
    b"first",
    b"succession",
    b"feature",
    b"member",
    b"var",
    b"composite",
    b"portion",
    b"step",
    b"expr",
    b"bool",
    b"inv",
    b"connector",
    b"class",
    b"end",
    // KerML classifier-keyword family dispatched via `kerml_classifier_structured`
    // (spec42 Gap 38).
    b"classifier",
    b"struct",
    b"datatype",
    b"association",
    b"assoc",
    b"behavior",
    b"interaction",
    b"predicate",
    b"metaclass",
    b"function",
    b"multiplicity",
    b"type",
    // The rest of FIRST(`OccurrenceUsagePrefix`), which a `PartUsage` in this scope now spells
    // ahead of `part` -- see `planning/part-usage-prefix-matrix.md` §6. `#`, `abstract`,
    // `derived`, `part` and `ref` were already listed.
    b"constant",
    b"in",
    b"individual",
    b"inout",
    b"out",
    b"snapshot",
    b"timeslice",
    b"variation",
    b"variant",
];

const METADATA_BODY_STARTERS: &[&[u8]] = &[
    b"dependency",
    b"doc",
    b"attribute",
    b"ref",
    b"comment",
    b":>",
    b":>>",
    b":",
    b"derived",
    b"item",
    b"abstract",
    // Structured members shared with `attribute_body_element` (spec42 Gap 40).
    b"part",
    b"connect",
    b"assert",
    // The rest of FIRST(`OccurrenceUsagePrefix`) -- see
    // `planning/part-usage-prefix-matrix.md` §6.
    b"#",
    b"constant",
    b"in",
    b"individual",
    b"inout",
    b"out",
    b"snapshot",
    b"timeslice",
    b"variation",
];

fn is_reserved_shorthand_starter(name: &[u8]) -> bool {
    let Ok(name) = std::str::from_utf8(name) else {
        return false;
    };
    matches!(
        name,
        "interface"
            | "part"
            | "connect"
            | "bind"
            | "perform"
            | "allocate"
            | "port"
            | "state"
            | "satisfy"
            | "action"
            | "attribute"
            | "ref"
            | "doc"
            | "metadata"
            | "filter"
            | "use"
            | "view"
            | "viewpoint"
            | "render"
            | "rendering"
            | "requirement"
            | "require"
            | "concern"
            | "actor"
            | "item"
            | "individual"
            | "constraint"
            | "calc"
            | "enum"
            | "occurrence"
            | "end"
    )
}

/// Pilot's `DefaultReferenceUsage` adds an optional bare `end` before the pinned `RefPrefix`.
/// Keep exactly that extension recoverable in SysML-owned bodies; KerML's distinct `end feature`
/// production has a different following keyword and is not selected by this guard.
pub(crate) fn is_pilot_end_default_reference(input: Input<'_>) -> bool {
    let Ok((input, _)) = ws_and_notes(input) else {
        return false;
    };
    if !starts_with_keyword(input.fragment(), b"end") {
        return false;
    }
    let Ok((input, _)) = tag::<_, _, nom::error::Error<Input<'_>>>(&b"end"[..]).parse(input) else {
        return false;
    };
    let Ok((input, _)) = ws_and_notes(input) else {
        return false;
    };
    input.fragment().starts_with(b":")
}

/// One `MultiplicityPart` (BNF §8.2.2.6.6): an optional multiplicity range plus the ordering and
/// uniqueness keyword slots, each admitted at most once.
///
/// Callers that accept the part on either side of the specializations -- the two positions
/// `FeatureSpecializationPart` allows -- parse it at both and fold with [`Self::merge`],
/// first-wins.
#[derive(Default, Clone)]
struct FeatureModifiers {
    multiplicity: Option<Node<Multiplicity>>,
    modifiers: crate::ast::MultiplicityModifiers,
}

/// Parse one `MultiplicityPart`: an optional multiplicity range followed by the ordering and
/// uniqueness keyword slots (SysML BNF 492-496, KerML BNF 636-640).
///
/// ```text
/// MultiplicityPart : Feature =
///       ownedRelationship += OwnedMultiplicity
///     | ( ownedRelationship += OwnedMultiplicity )?
///       ( isOrdered ?= 'ordered' ... | ... 'nonunique' ... )
/// ```
///
/// The production admits *one* `OwnedMultiplicity`, and it comes before the keywords. So this
/// reads at most one range and then defers to
/// [`crate::parser::usage::multiplicity_modifier_slots`], which owns the keyword spellings, their
/// spans, and their own cardinality. A second range, or a range written after a keyword
/// (`[1] ordered [2]`), is left unconsumed: the enclosing declaration fails at that `[` and the
/// enclosing scope's member recovery captures the whole member by source span, so the excess is an
/// explicit malformed node rather than a range the parser consumes and ignores.
///
/// The result is written straight into the returned struct: collecting into a `Vec` first would
/// allocate on a path the grammar re-enters speculatively for every attribute declaration, only to
/// fold the result into these same two fields.
fn feature_modifiers(input: Input<'_>) -> IResult<Input<'_>, FeatureModifiers> {
    feature_modifiers_after(FeatureModifiers::default(), input)
}

/// [`feature_modifiers`] resuming from what an earlier position of the same declaration read.
///
/// A declaration may offer this position more than once, because `FeatureSpecializationPart`
/// (SysML BNF 424-426, KerML BNF 632-634) lets the part sit either side of the specializations.
/// Threading the earlier result through as the accumulator keeps the whole declaration to one
/// range and one spelling per keyword slot: a filled field stops consumption instead of consuming
/// the excess and folding it away.
fn feature_modifiers_after(
    prior: FeatureModifiers,
    input: Input<'_>,
) -> IResult<Input<'_>, FeatureModifiers> {
    let (input, multiplicity) = match prior.multiplicity {
        // A range is already authored for this declaration, so a second one is not this
        // production's; leave it for recovery.
        already @ Some(_) => (input, already),
        None => {
            let (after_ws, _) = ws_and_notes(input)?;
            match multiplicity_node(after_ws) {
                Ok((rest, node)) => (rest, Some(node)),
                // No range here: leave the whitespace before the next token unconsumed, as
                // `preceded` did.
                Err(_) => (input, None),
            }
        }
    };
    let (input, modifiers) =
        crate::parser::usage::multiplicity_modifier_slots_after(prior.modifiers, input)?;
    Ok((
        input,
        FeatureModifiers {
            multiplicity,
            modifiers,
        },
    ))
}

#[derive(Clone, Copy)]
enum MetadataBindingPrefix {
    Subsets,
    Redefines,
}

pub(crate) fn attribute_body_element(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<AttributeBodyElement>> {
    if let Ok((next, member)) = crate::parser::metadata_annotation::extended_definition(input) {
        return Ok((
            next,
            crate::parser::node_from_to(
                input,
                next,
                AttributeBodyElement::ExtendedDefinition(Box::new(member)),
            ),
        ));
    }
    if let Ok((next, member)) = crate::parser::metadata_annotation::extended_usage(input) {
        return Ok((
            next,
            crate::parser::node_from_to(
                input,
                next,
                AttributeBodyElement::ExtendedUsage(Box::new(member)),
            ),
        ));
    }

    let start = input;
    // Member boundary: `ws_and_notes` leaves a bare `/* ... */` for this scope's
    // annotating member, which is the `Comment` production's keyword-less spelling.
    let (input, _) = crate::parser::lex::ws_and_notes(input)?;
    if is_pilot_end_default_reference(start) {
        return Err(nom::Err::Failure(nom::error::Error::new(
            start,
            nom::error::ErrorKind::Tag,
        )));
    }
    // A `#tag` run and a leading `ref` are both `OccurrenceUsagePrefix` slots that a sibling
    // production in this scope would otherwise claim first; see
    // `occurrence_prefix::starts_contended_prefix`. `connector::ref_decl` reads `ref part …` as a
    // `RefDecl` and `metadata_keyword_prefix` reads `#Tag` as a standalone member, and neither
    // knows about the `part` keyword that follows, so `PartUsage` gets first refusal.
    if crate::parser::occurrence_prefix::starts_contended_prefix(start) {
        // `ConnectionUsage` owns its `#tag` and `ref` prefixes; see
        // `planning/connection-usage-prefix-matrix.md`.
        if crate::parser::occurrence_prefix::kind_keyword_follows(start, b"connection") {
            if let Ok((next, usage)) = crate::parser::part::connection_usage_member(start) {
                let elem = AttributeBodyElement::Connection(Box::new(usage));
                return Ok((next, node_from_to(start, next, elem)));
            }
        }
        if let Ok((next, usage)) = crate::parser::part::part_usage(start) {
            let elem = AttributeBodyElement::PartUsage(Box::new(usage));
            return Ok((next, node_from_to(start, next, elem)));
        }
    }
    let (input, elem) = alt((
        map(
            crate::parser::body::attribute_annotating_member,
            AttributeBodyElement::Annotating,
        ),
        map(
            crate::parser::dependency::dependency,
            AttributeBodyElement::Dependency,
        ),
        map(attribute_def, AttributeBodyElement::AttributeDef),
        map(attribute_usage, AttributeBodyElement::AttributeUsage),
        map(
            default_reference_usage,
            AttributeBodyElement::DefaultReferenceUsage,
        ),
        // KerML type-body members: this body grammar also serves KerML `class`/`struct`/
        // `datatype` bodies via `class_def`, whose members are feature members (`feature x :
        // Natural[1];`, `member`/`derived`/`composite`/`portion`/`var` prefixed, `step`/`expr`/
        // `bool` kinds), invariants, connectors, and nested class definitions.
        map(crate::parser::constraint::kerml_feature, |n| {
            AttributeBodyElement::KermlFeature(Box::new(n))
        }),
        map(crate::parser::constraint::kerml_invariant_member, |n| {
            AttributeBodyElement::Invariant(Box::new(n))
        }),
        map(crate::parser::constraint::kerml_connector_member, |n| {
            AttributeBodyElement::KermlConnector(Box::new(n))
        }),
        // The KerML classifier-keyword family (`class`, `struct`, `classifier`, `datatype`,
        // `assoc`, `behavior`, ...) nested in a type body (spec42 Gap 38).
        map(crate::parser::package::kerml_classifier_structured, |n| {
            AttributeBodyElement::KermlClassifier(Box::new(n))
        }),
        map(value_keyword_binding, AttributeBodyElement::AttributeUsage),
        // §6 G27: this body is shared with `item def` / `item` usage bodies, which legally own
        // occurrence members. Placed after the bindings so a member merely *named* `occurrence`
        // still reaches them first.
        map(crate::parser::occurrence_body::occurrence_usage, |n| {
            AttributeBodyElement::OccurrenceUsage(Box::new(n))
        }),
        map(
            crate::parser::occurrence_body::succession_usage,
            AttributeBodyElement::SuccessionUsage,
        ),
        // This body is also shared with `item def`/`item` usage bodies, which legally own
        // connector members (`connect a to b;`) and metadata tags (`#keyword`, bare or
        // prefixing the next member) -- see the OMG spec Annex `14c-Language Extensions.sysml`
        // FMEA library example, which uses both extensively.
        // Members `PartUsageBodyElement`/`PartDefBodyElement` already reach that this shared
        // body silently dropped to `Other` (spec42 Gap 49a): named/multiplicity-qualified
        // binds, named/typed connections, nested calcs, and plain (non-`assert`) constraints
        // (Geometry `ShapeItems.sysml`, Quantities and Units `Time.sysml`, Systems Library
        // `Items.sysml`). `calc_def_required` before `calc_usage` for the usual bare-`def`
        // reason; `connect_` rides in the same sub-alt to stay under nom's 21-branch limit.
        alt((
            map(crate::parser::part::connect_, AttributeBodyElement::Connect),
            map(crate::parser::part::bind_, |n| {
                AttributeBodyElement::Bind(Box::new(n))
            }),
            map(crate::parser::part::connection_usage_member, |n| {
                AttributeBodyElement::Connection(Box::new(n))
            }),
            map(crate::parser::constraint::calc_def_required, |n| {
                AttributeBodyElement::CalcDef(Box::new(n))
            }),
            map(crate::parser::constraint::calc_usage, |n| {
                AttributeBodyElement::CalcUsage(Box::new(n))
            }),
            map(crate::parser::constraint::constraint_usage, |n| {
                AttributeBodyElement::ConstraintUsage(Box::new(n))
            }),
            // `requirement`, `concern` and `satisfy` members: `DefinitionBody` admits them
            // whatever the definition kind, so `item def` and `occurrence def` own them too.
            map(
                crate::parser::requirement::requirement_usage,
                AttributeBodyElement::RequirementUsage,
            ),
            map(
                crate::parser::requirement::concern_usage,
                AttributeBodyElement::ConcernUsage,
            ),
            map(crate::parser::requirement::satisfy, |n| {
                AttributeBodyElement::Satisfy(Box::new(n))
            }),
        )),
        map(
            crate::parser::metadata_annotation::metadata_keyword_usage,
            AttributeBodyElement::MetadataKeywordUsage,
        ),
        map(
            crate::parser::metadata_annotation::metadata_keyword_prefix,
            AttributeBodyElement::MetadataKeywordUsage,
        ),
        // #72: `assert constraint` inside attribute / item bodies (15_01, 15_08).
        map(
            crate::parser::occurrence_body::assert_constraint_member,
            AttributeBodyElement::AssertConstraint,
        ),
        // `ref` / `ref part` / `ref :>> …` in attribute / item bodies (15_11, 15_19, 17a, 17b).
        map(
            crate::parser::connector::ref_decl,
            AttributeBodyElement::RefDecl,
        ),
        // Nested `part` in item / attribute bodies (validation `3e`, `14c`).
        map(crate::parser::part::part_usage, |n| {
            AttributeBodyElement::PartUsage(Box::new(n))
        }),
        // Nested `item` usage in item / attribute bodies, e.g. `item picture : Picture;` inside
        // `attribute def Show { ... }`. See `AttributeBodyElement::ItemUsage`.
        map(crate::parser::item::item_usage, |n| {
            AttributeBodyElement::ItemUsage(Box::new(n))
        }),
        map(
            crate::parser::part::variant_usage,
            AttributeBodyElement::VariantUsage,
        ),
    ))
    .parse(input)?;
    Ok((input, node_from_to(start, input, elem)))
}

/// §6 G9: `value :>> elements: Integer;` spells an attribute member with the `value` keyword.
/// Deliberately scoped to attribute-definition bodies (not the shared usage dispatch): the whole
/// OMG release contains exactly one occurrence, in `15_11-Variable Length Collection Types.sysml`,
/// so widening `attribute_usage` itself would make `value` a usage keyword everywhere for no gain.
/// The keyword carries no information the AST doesn't already hold, so it is consumed and dropped.
fn value_keyword_binding(input: Input<'_>) -> IResult<Input<'_>, Node<AttributeUsage>> {
    let start = input;
    let (input, _) = ws_and_notes(input)?;
    let (input, _) = tag(&b"value"[..]).parse(input)?;
    let (input, _) = ws1(input)?;
    let (input, binding) = attribute_feature_binding(input)?;
    Ok((input, node_from_to(start, input, binding.value)))
}

/// Attribute body feature binding: (`:>>` | `:>`)? name (`:` type)? (`=` value)? (`;` | `{` body `}`).
///
/// Catalog unit definitions use this shape for `unitConversion` redefinitions, e.g.
/// `:>> unitConversion: ConversionByPrefix { :>> prefix = kilo; :>> referenceUnit = m; }`.
pub(crate) fn attribute_feature_binding(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<AttributeUsage>> {
    let start = input;
    let (input, _) = ws_and_notes(input)?;
    let (input, prefix) = nom::combinator::opt(alt((
        // GH-92.1: accept the literal `redefines` keyword too, not just `:>>` -- both are
        // synonyms per `redefine_operator` (already used elsewhere, e.g. `part_usage`), e.g.
        // `redefines mass = 1000 [kg];` (`Mass Roll-up Example/Vehicles.sysml:26`).
        map(
            preceded(ws_and_notes, crate::parser::lex::redefine_operator),
            |_| MetadataBindingPrefix::Redefines,
        ),
        map(preceded(ws_and_notes, subset_operator), |_| {
            MetadataBindingPrefix::Subsets
        }),
    )))
    .parse(input)?;
    let (input, _) = ws_and_notes(input)?;
    let (_, target_spelling) = name(input)?;
    let target_bytes = crate::parser::lex::name_bytes(input, target_spelling);
    // The prefixed forms take the same comma-separated multi-target list as every other
    // `:>>`/`:>` clause (`:>> A::x, B::y { ... }`, Quantities and Units `SI.kerml`; spec42
    // Gap 49b); the unprefixed binding keeps its single name-reference.
    let (input, targets) = if prefix.is_some() {
        crate::parser::usage::specialization_targets(input)?
    } else {
        let (input, target) = qualified_reference(input)?;
        (input, vec![target])
    };
    if is_reserved_shorthand_starter(target_bytes) {
        return Err(nom::Err::Error(nom::error::Error::new(
            start,
            nom::error::ErrorKind::Tag,
        )));
    }
    // Covers the whole `(':>>' | ':>')? name` fragment -- the leading operator token itself
    // (before the name) isn't separately tracked here, matching how this ad hoc prefix shape
    // (distinct from `usage::specialization_clauses`) has always worked.
    let prefix_span = crate::parser::span_from_to(start, input);
    let target_only = prefix.is_some();
    let (input, typing_result) = optional_typings(input)?;
    let (typing_span, typing) = typing_result
        .map(|(span, is_conj, s, sp)| (Some(span), Some(typing_node(span, is_conj, s, sp))))
        .unwrap_or((None, None));
    let (input, mods) = feature_modifiers(input)?;
    let (input, value) =
        nom::combinator::opt(preceded(ws_and_notes, crate::parser::feature_value_part))
            .parse(input)?;
    let (input, mods) = feature_modifiers_after(mods, input)?;
    let (input, body) = attribute_body(input)?;
    let (subsets, redefines) = match prefix {
        Some(MetadataBindingPrefix::Subsets) => (
            Some(crate::parser::usage::subsetting_relationship_node(
                targets,
                SubsettingKind::Subsets,
                prefix_span,
            )),
            None,
        ),
        Some(MetadataBindingPrefix::Redefines) => (
            None,
            Some(crate::parser::usage::subsetting_relationship_node(
                targets,
                SubsettingKind::Redefines,
                prefix_span,
            )),
        ),
        None => (None, None),
    };
    Ok((
        input,
        node_from_to(
            start,
            input,
            AttributeUsage {
                // A prefix form (`:>> target` / `:> target`) names a semantic target, not a new
                // declaration. Its spelling lives only in the arena-backed relationship.
                name: (!target_only).then_some(target_spelling),
                short_name: None,
                typing,
                subsets,
                redefines,
                references: Vec::new(),
                crosses: Vec::new(),
                intersects: None,
                value,
                body,
                typing_span,
                redefines_span: None,
                direction: None,
                multiplicity: mods.multiplicity,
                multiplicity_modifiers: mods.modifiers.clone(),
                is_derived: false,
                usage_prefix: None,
                is_constant: false,
                is_reference: false,
                is_end: false,
                // No visibility prefix exists on this ad hoc `(':>>' | ':>')? name` feature-binding
                // shape (see `prefix_span`'s comment above) -- always `FeatureMembership`, no
                // explicit visibility.
                membership: Membership::feature(None, crate::ast::Span::dummy()),
            },
        ),
    ))
}

/// SysML `DefaultReferenceUsage = RefPrefix Usage` (SysML BNF 332--333). This is the sole
/// source-backed parser for keyword-less usages. The pinned grammar has no bare `end` slot;
/// Pilot's extension remains a recovery case rather than successful syntax.
pub(crate) fn default_reference_usage(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<DefaultReferenceUsage>> {
    // The keyword-less usage: nothing marks it, but its head is still constrained -- after the
    // visibility and `RefPrefix` slots it must open a short name, an anonymous
    // specialization/typing clause, or a declared name, and an unquoted reserved keyword can
    // never be that name. Refusing those heads here keeps the sibling keyword-led members from
    // paying an arena transaction to be told what their own keyword already said.
    {
        const SLOTS: &[&[u8]] = &[
            b"public",
            b"private",
            b"protected",
            b"inout",
            b"in",
            b"out",
            b"derived",
            b"abstract",
            b"variation",
            b"constant",
        ];
        let (mut cursor, _) = ws_and_notes(input)?;
        loop {
            let fragment = cursor.fragment();
            match fragment.first() {
                // `<short>`, `:`-led anonymous clauses, `=`-led defaults, and the bare `;`
                // empty member (a `DefaultReferenceUsage` with every slot absent) are legal
                // heads.
                Some(b'<' | b':' | b'=' | b';') => break,
                Some(b'\'') => break,
                Some(byte) if byte.is_ascii_alphabetic() || *byte == b'_' => {}
                _ => {
                    return Err(nom::Err::Error(nom::error::Error::new(
                        input,
                        nom::error::ErrorKind::Tag,
                    )));
                }
            }
            if let Some(slot) = SLOTS
                .iter()
                .find(|candidate| starts_with_keyword(fragment, candidate))
            {
                let (rest, _) =
                    nom::bytes::complete::take::<_, _, nom::error::Error<Input<'_>>>(slot.len())
                        .parse(cursor)?;
                let (rest, _) = ws_and_notes(rest)?;
                cursor = rest;
                continue;
            }
            let word_len = fragment
                .iter()
                .take_while(|byte| byte.is_ascii_alphanumeric() || **byte == b'_')
                .count();
            if is_reserved_shorthand_starter(&fragment[..word_len])
                || crate::parser::lex::is_reserved_keyword_in(cursor, &fragment[..word_len])
            {
                return Err(nom::Err::Error(nom::error::Error::new(
                    input,
                    nom::error::ErrorKind::Tag,
                )));
            }
            break;
        }
    }
    crate::parser::span::reference_transaction(input, default_reference_usage_inner)
}

fn default_reference_usage_inner(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<DefaultReferenceUsage>> {
    let start = input;
    let (input, _) = ws_and_notes(input)?;
    let (input, (visibility_span, visibility)) = crate::parser::lex::visibility_prefix(input)?;
    let (input, _) = ws_and_notes(input)?;
    let (input, prefix) = crate::parser::occurrence_prefix::ref_prefix(input);
    let identification_start = input;
    let (input, identification) = identification(input)?;
    if identification.name.is_some_and(|name| {
        let bytes = crate::parser::lex::name_bytes(identification_start, name);
        is_reserved_shorthand_starter(bytes)
            || crate::parser::lex::is_reserved_keyword_in(identification_start, bytes)
    }) {
        return Err(nom::Err::Error(nom::error::Error::new(
            start,
            nom::error::ErrorKind::Tag,
        )));
    }
    let name = identification.name;
    let short_name = identification.short_name;
    // `UsageDeclaration` accepts an empty Identification, so a keyword-less usage can begin
    // immediately with a `FeatureSpecializationPart`, for example
    // `:>> unitConversion : ConversionByConvention { ... }`.  Keep its ordering in the shared
    // header rather than making DefaultReferenceUsage a second, narrower specialization parser:
    // the pinned grammar admits leading relationships, typing, multiplicity, modifiers, a second
    // typing, and trailing relationships (SysML BNF 424--426).
    let (input, header) = feature_usage_header(input)?;
    let typing_span = header.typing.as_ref().map(|typing| typing.span);
    let leading_value = header
        .subsetting_value
        .map(crate::parser::feature_value::wrap_bind_expression);
    let (input, value) =
        opt(preceded(ws_and_notes, crate::parser::feature_value_part)).parse(input)?;
    let (input, body) = attribute_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            DefaultReferenceUsage {
                prefix,
                name,
                short_name,
                typing: header.typing,
                subsets: header.subsets,
                redefines: header.redefines,
                references: header.references,
                crosses: header.crosses,
                intersects: header.intersects,
                value: value.or(leading_value),
                multiplicity: header.multiplicity,
                multiplicity_modifiers: header.multiplicity_modifiers,
                typing_span,
                membership: Membership::feature(visibility, visibility_span),
                body,
            },
        ),
    ))
}

/// Narrow action/calc compatibility entry point: its owning scopes require a value to preserve
/// their bare-identifier recovery contract, while all syntax and AST ownership stays shared.
///
/// A member led by a specialization operator (`:>> stateSpace : CartState;`, State Space
/// Representation Examples/CartSample.sysml) is no bare identifier, so it needs no value.
pub(crate) fn default_reference_value_binding(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<DefaultReferenceUsage>> {
    let (peek, _) = ws_and_notes(input)?;
    // `:`, `:>` and `:>>` only: `::>`, `::` and `:=` start no declaration this entry point owns.
    let fragment = peek.fragment();
    // DefaultReferenceUsage is nullable up to its UsageBody. A bare semicolon is therefore an
    // explicit empty anonymous usage, including in action and requirement bodies.
    let empty_member = fragment.starts_with(b";");
    let specialization_led =
        fragment.starts_with(b":") && !fragment.starts_with(b"::") && !fragment.starts_with(b":=");
    let (input, usage) = default_reference_usage(input)?;
    if usage.value.value.is_none() && !specialization_led && !empty_member {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    }
    Ok((input, usage))
}

/// [`default_reference_value_binding`] for the bodies that also own a directed keyword-less usage
/// (`out :>> fuelEconomy = 35[mph];`, `in massActual :> ISQ::mass;`). A direction, like a leading
/// specialization operator, is not a bare identifier, so such a member needs no value.
pub(crate) fn default_reference_member(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<DefaultReferenceUsage>> {
    let (peek, _) = ws_and_notes(input)?;
    let directed = [&b"in"[..], b"out", b"inout"]
        .iter()
        .any(|keyword| starts_with_keyword(peek.fragment(), keyword));
    if directed {
        default_reference_usage(input)
    } else {
        default_reference_value_binding(input)
    }
}

/// §6 G15: the same feature binding as [`attribute_feature_binding`], but with the `:>>` / `:>`
/// prefix *required*, so it can be offered in body dispatchers whose members are otherwise
/// keyword-led. Without the mandatory prefix the underlying parser would also swallow bare
/// `name : Type;` members and shadow the kind-keyword arms around it.
///
/// Real usage: `:>> mass = m;` and `:>> t = t0 { ... }` inside the snapshot bodies of the OMG
/// spec Annex `6-Individual and Snapshots.sysml`.
pub(crate) fn redefinition_feature_binding(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<AttributeUsage>> {
    let (peek, _) = ws_and_notes(input)?;
    // `MemberPrefix` visibility: `private redefines b = 1;`, `protected :>> c = 2;` (#178).
    let (after_visibility, (visibility_span, visibility)) =
        crate::parser::lex::visibility_prefix(peek)?;
    // GH-92.1: bare `redefines <target> = <value>;` (the literal keyword, not just the `:>>`
    // symbol) with no `attribute`/`part` keyword at all, e.g. `redefines mass = 1000 [kg];`
    // (`Mass Roll-up Example/Vehicles.sysml:26`).
    if !after_visibility.fragment().starts_with(b":>")
        && !starts_with_keyword(after_visibility.fragment(), b"redefines")
    {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    }
    let (rest, mut usage) = attribute_feature_binding(after_visibility)?;
    if visibility.is_some() {
        usage.value.membership = Membership::feature(visibility, visibility_span);
        usage.span = crate::parser::span::span_from_to(peek, rest);
    }
    Ok((rest, usage))
}

fn attribute_body_recovery(start: Input<'_>, end: Input<'_>) -> Node<AttributeBodyElement> {
    let recovery = build_recovery_error_node_from_span(
        start,
        end,
        ATTRIBUTE_BODY_STARTERS,
        "attribute body",
        "recovered_attribute_body_element",
    );
    node_from_to(
        start,
        end,
        AttributeBodyElement::Error(node_from_to(start, end, recovery)),
    )
}

/// Attribute body: `;` or `{` AttributeBodyElement* `}`.
pub(crate) fn attribute_body(input: Input<'_>) -> IResult<Input<'_>, AttributeBody> {
    let (input, _) = ws_and_notes(input)?;
    if input.fragment().starts_with(b";") {
        let semicolon_start = input;
        let (input, _) = tag(&b";"[..]).parse(semicolon_start)?;
        return Ok((
            input,
            AttributeBody::Semicolon {
                semicolon_span: crate::parser::span::span_from_to(semicolon_start, input),
            },
        ));
    }
    let (input, members) = parse_structured_brace_members(
        input,
        ATTRIBUTE_BODY_STARTERS,
        "attribute body",
        "recovered_attribute_body_element",
        attribute_body_element,
        attribute_body_recovery,
    )?;
    Ok((input, members.into_body()))
}

/// Attribute definition: 'attribute' 'def' name ( ':>' | ':' )? qualified_name? body.
///
/// `def` is the sole grammar discriminator from [`attribute_usage`]. It is mandatory in every
/// scope; a def-less attribute is always a usage, including at package level.
pub(crate) fn attribute_def(input: Input<'_>) -> IResult<Input<'_>, Node<AttributeDef>> {
    let start = input;
    let (input, _) = ws_and_notes(input)?;
    let (input, (visibility_span, visibility)) = crate::parser::lex::visibility_prefix(input)?;
    // `AttributeDefinition = DefinitionPrefix 'attribute' 'def' Definition` (SysML BNF 510; Pilot
    // `SysML.xtext` 746), and `DefinitionPrefix` (BNF 225) reaches `BasicDefinitionPrefix` (BNF
    // 219). This used to consume `abstract` and drop it on the floor, and refuse `variation`
    // outright.
    let (input, definition_prefix) =
        crate::parser::definition_prefix::parse_basic_definition_prefix(
            input,
            crate::parser::definition_prefix::BasicPrefixSlot::Basic,
        )?;
    let (input, _) = tag(&b"attribute"[..]).parse(input)?;
    let (input, _) = ws1(input)?;
    let (input, _) = preceded(tag(&b"def"[..]), ws1).parse(input)?;
    let (input, ident) = identification(input)?;
    // `Definition` requires an `Identification`, but either half suffices: `attribute def
    // <'1'> : Real;` has only a short name and declares no `NAME`.
    if ident.name.is_none() && ident.short_name.is_none() {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    }
    let name_str = ident.name;
    let short_name = ident.short_name;
    let (input, typing_result) = optional_typings(input)?;
    let (typing_span, typing) = typing_result
        .map(|(span, is_conj, s, sp)| (Some(span), Some(typing_node(span, is_conj, s, sp))))
        .unwrap_or((None, None));
    let (input, mods) = feature_modifiers(input)?;
    let (input, leading_clauses) = specialization_clauses(input)?;
    let leading_subset = leading_clauses.subsets;
    let (typing_span, typing, leading_value) = if typing.is_none() {
        leading_subset
            .map(|(rel, value)| {
                // A leading `:>` subset clause with no separate `:` typing doubles as this
                // attribute def's type (existing behavior); it's a subclassification-shaped
                // target. Reuses the SubsettingRelationship node's own span, which does cover
                // the `:>`/`subsets` fragment (unlike the dummy span this used before subsetting
                // clauses were themselves typed with real spans).
                (
                    Some(rel.span),
                    Some(typing_relationship_node(
                        rel.span,
                        TypingKind::Subclassification,
                        false,
                        rel.value.target,
                        crate::ast::TypingSpelling::Operator,
                    )),
                    value,
                )
            })
            .unwrap_or((typing_span, typing, None))
    } else {
        (typing_span, typing, None)
    };
    let (input, value) =
        nom::combinator::opt(preceded(ws_and_notes, crate::parser::feature_value_part))
            .parse(input)?;
    let value = value.or(leading_value.map(crate::parser::feature_value::wrap_bind_expression));
    let value_span = value.as_ref().map(|node| node.span);
    let (input, _) = specialization_clauses(input)?;
    let (input, mods) = feature_modifiers_after(mods, input)?;
    let (input, body) = attribute_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            AttributeDef {
                definition_prefix,
                name: name_str,
                short_name,
                typing,
                multiplicity: mods.multiplicity,
                value,
                body,
                typing_span,
                value_span,
                multiplicity_modifiers: mods.modifiers.clone(),
                membership: Membership::owning(visibility, visibility_span),
            },
        ),
    ))
}

pub(crate) fn direction_prefix(input: Input<'_>) -> IResult<Input<'_>, InOut> {
    // Speculated at many member starts; refuse on the first byte before the `tag` trials.
    if !matches!(input.fragment().first(), Some(b'i' | b'o')) {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    }
    alt((
        map(preceded(tag(&b"in"[..]), ws1), |_| InOut::In),
        map(preceded(tag(&b"out"[..]), ws1), |_| InOut::Out),
        map(preceded(tag(&b"inout"[..]), ws1), |_| InOut::InOut),
    ))
    .parse(input)
}

/// `in`/`out`/`inout attribute` usage (port def bodies): direction + [`attribute_usage`].
pub(crate) fn directed_attribute_usage(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<AttributeUsage>> {
    let start = input;
    let (input, _) = ws_and_notes(input)?;
    let (input, direction) = direction_prefix(input)?;
    let (input, mut usage) = attribute_usage(input)?;
    usage.value.direction = Some(direction);
    Ok((input, node_from_to(start, input, usage.value)))
}

/// Attribute usage:
/// - (`private` | `protected` | `public`)? `attribute` name ( (`:>` | `:`) type )? ( `redefines`
///   qualified_name )? ( '=' value )? body
/// - `attribute :>>` qualified_name ( '=' value )? body
///
/// The visibility prefix is accepted (and discarded, like `attribute_def`'s) so a `def`-less
/// declaration such as `private attribute foo: Type = value;` still dispatches here instead of
/// falling through to an opaque/recovered element. This shape is used in the official Systems
/// Library catalog (e.g. `IntervalScale`'s `private attribute zeroDegreeCelsiusInKelvin: ...`).
pub(crate) fn attribute_usage(input: Input<'_>) -> IResult<Input<'_>, Node<AttributeUsage>> {
    enum AttributeUsageHead {
        Named {
            name: Option<crate::ast::DeclarationName>,
        },
        PrefixRedefines {
            redefines_span: crate::ast::Span,
            redefines: Node<SubsettingRelationship>,
        },
        /// `attribute ::> m = ms.totalMass;` (GH-88.1, `Simple Tests/CalculationTest.sysml:14`):
        /// the `::>` reference-subsetting target stands in for the name, same pattern as
        /// `PrefixRedefines` for `:>>`.
        PrefixReferences {
            references: Node<crate::ast::SingleTargetSubsetting>,
        },
        /// `attribute :> differencesOf[1] { ... }` (GH-88.5, `Geometry Examples/
        /// CarWithShapeAndCSG.sysml:84`): the `:>` subsets target stands in for the name, same
        /// pattern as `PrefixRedefines`/`PrefixReferences` for `:>>`/`::>`.
        PrefixSubsets {
            subsets: Node<SubsettingRelationship>,
            subsets_value: Option<Node<crate::ast::Expression>>,
        },
    }

    let start = input;
    let (input, _) = ws_and_notes(input)?;
    let (input, (visibility_span, visibility)) = crate::parser::lex::visibility_prefix(input)?;
    // `UnextendedUsagePrefix : Usage = EndUsagePrefix | BasicUsagePrefix` (BNF §8.2.2.6.2):
    // `end` and the `RefPrefix` keywords below are mutually exclusive alternatives, not
    // combinable -- a usage is either an `EndUsagePrefix` (`end` + optional cross-feature
    // member, not modeled here since attribute usages have no cross-feature member syntax) or a
    // `RefPrefix` (`derived`/`constant`). Distinct from the unrelated `EndDecl`/`end_decl`
    // construct (a separate named-connector-end declaration, `end name : Type;`).
    let (input, is_end) = nom::combinator::opt(preceded(tag(&b"end"[..]), ws1)).parse(input)?;
    let is_end = is_end.is_some();
    // `BasicUsagePrefix = RefPrefix ('ref')?`, `RefPrefix = 'derived'? ('abstract'|'variation')?
    // 'constant'?` (BNF §8.2.2.6.2) -- usage-only prefix keywords, no `Definition` equivalent.
    // GH-88.2/88.3: `abstract`/`variation`/`ref` are all legal here per the BNF (confirmed real
    // usage: `derived constant ref attribute y :> x;`, Simple Tests/PartTest.sysml:9; `abstract
    // attribute minMass :> ISQ::mass;`, Mass Roll-up Example/MassRollup.sysml:21) -- a previous
    // assumption that `abstract`/`variation` "aren't legal on an attribute usage" was incorrect.
    // Skipped entirely when `end` already matched, since the two are alternatives.
    let (input, prefix, is_reference) = if is_end {
        (input, crate::parser::usage::RefPrefix::default(), false)
    } else {
        let (input, prefix) = crate::parser::usage::ref_prefix(input)?;
        let (input, is_reference) =
            nom::combinator::opt(preceded(tag(&b"ref"[..]), ws1)).parse(input)?;
        (input, prefix, is_reference.is_some())
    };
    let crate::parser::usage::RefPrefix {
        direction: prefix_direction,
        is_derived,
        usage_prefix,
        is_constant,
    } = prefix;
    let (input, _) = tag(&b"attribute"[..]).parse(input)?;
    // SysML allows anonymous attribute usages: `attribute: Real;` (Identification may be empty).
    let (after_kw, _) = ws_and_notes(input)?;
    let input = if (after_kw.fragment().starts_with(b":")
        && !after_kw.fragment().starts_with(b":>")
        && !after_kw.fragment().starts_with(b":>>"))
        || starts_with_keyword(after_kw.fragment(), b"defined")
    {
        after_kw
    } else {
        let (input, _) = ws1(input)?;
        input
    };
    // `Identification`'s `( '<' ShortName '>' )?` half (BNF §8.2.2.2), shared with `attribute_def`
    // via `identification` -- confirmed real usage in the OMG Geometry domain library's
    // `VehicleGeometryAndCoordinateFrames.sysml` (`attribute <wcf> wheelCoordinateFrame : ...`,
    // `attribute <lbpr> lugBoltPlacementRadius :>> radius ...`), previously unparseable here.
    let (input, short_name) = short_name_prefix(input)?;
    // Consume (not just peek) any whitespace/comments between the short name's closing `>` and
    // whatever follows -- `short_name_prefix` only skips ws *inside* the `< ... >` brackets, so a
    // short name leaves fresh un-consumed whitespace here that wasn't present in the no-short-name
    // path (where `ws1` above already fully consumed it).
    let (input, _) = ws_and_notes(input)?;
    let peek = input;
    let (input, usage_head) =
        if let Ok((input, references)) = crate::parser::usage::reference_subsetting(peek) {
            // Checked before the generic `:`-anonymous branch below: `::>` starts with `:` but not
            // `:>`/`:>>`, so without this it would wrongly fall into that branch and leave `::>`
            // itself unconsumed.
            (input, AttributeUsageHead::PrefixReferences { references })
        } else if (peek.fragment().starts_with(b":")
            && !peek.fragment().starts_with(b":>")
            && !peek.fragment().starts_with(b":>>"))
            || starts_with_keyword(peek.fragment(), b"defined")
        {
            (input, AttributeUsageHead::Named { name: None })
        } else {
            alt((
                map(
                    preceded(ws_and_notes, prefix_redefinition_target),
                    |(redefines_span, redefines)| AttributeUsageHead::PrefixRedefines {
                        redefines_span,
                        redefines,
                    },
                ),
                // GH-88.5: `attribute :> differencesOf[1] { ... }` -- tried after `:>>` above (whose
                // own tag would otherwise be partially matched by this one) since `:>` is a strict
                // prefix of `:>>`.
                map(
                    preceded(ws_and_notes, crate::parser::usage::subsetting),
                    |(subsets, subsets_value)| AttributeUsageHead::PrefixSubsets {
                        subsets,
                        subsets_value,
                    },
                ),
                map(name, |name| AttributeUsageHead::Named { name: Some(name) }),
            ))
            .parse(input)?
        };
    let (
        input,
        name_str,
        typing_span,
        typing,
        redefines_span,
        redefines,
        head_references,
        head_subsets,
        head_subsets_value,
        mods0,
    ) = match usage_head {
        AttributeUsageHead::PrefixRedefines {
            redefines_span,
            redefines,
        } => {
            let (input, pre_typing_mods) = feature_modifiers(input)?;
            let (input, typing_result) = optional_typings(input)?;
            let (typing_span, typing) = typing_result
                .map(|(span, is_conj, s, sp)| (Some(span), Some(typing_node(span, is_conj, s, sp))))
                .unwrap_or((None, None));
            let (input, mods0) = feature_modifiers_after(pre_typing_mods, input)?;
            (
                input,
                None,
                typing_span,
                typing,
                Some(redefines_span),
                Some(redefines),
                None,
                None,
                None,
                mods0,
            )
        }
        AttributeUsageHead::PrefixReferences { references } => {
            let (input, pre_typing_mods) = feature_modifiers(input)?;
            let (input, typing_result) = optional_typings(input)?;
            let (typing_span, typing) = typing_result
                .map(|(span, is_conj, s, sp)| (Some(span), Some(typing_node(span, is_conj, s, sp))))
                .unwrap_or((None, None));
            let (input, mods0) = feature_modifiers_after(pre_typing_mods, input)?;
            (
                input,
                None,
                typing_span,
                typing,
                None,
                None,
                Some(references),
                None,
                None,
                mods0,
            )
        }
        AttributeUsageHead::PrefixSubsets {
            subsets,
            subsets_value,
        } => {
            let (input, pre_typing_mods) = feature_modifiers(input)?;
            let (input, typing_result) = optional_typings(input)?;
            let (typing_span, typing) = typing_result
                .map(|(span, is_conj, s, sp)| (Some(span), Some(typing_node(span, is_conj, s, sp))))
                .unwrap_or((None, None));
            let (input, mods0) = feature_modifiers_after(pre_typing_mods, input)?;
            (
                input,
                None,
                typing_span,
                typing,
                None,
                None,
                None,
                Some(subsets),
                subsets_value,
                mods0,
            )
        }
        AttributeUsageHead::Named { name } => {
            // §6 G10: the multiplicity may precede the typing clause -- `attribute
            // occurs[0..1]: Real;` (OMG spec Annex `14c-Language Extensions.sysml`). Only the
            // trailing position (`attribute a : Real[0..1];`) was accepted before, so the
            // leading one left `: Real` unconsumed and the member fell through to recovery.
            // `FeatureModifiers::merge` is first-wins, so reading both positions is safe.
            let (input, pre_typing_mods) = feature_modifiers(input)?;
            let (input, typing_result) = optional_typings(input)?;
            let (typing_span, typing) = typing_result
                .map(|(span, is_conj, s, sp)| (Some(span), Some(typing_node(span, is_conj, s, sp))))
                .unwrap_or((None, None));
            let (input, mods0) = feature_modifiers_after(pre_typing_mods, input)?;
            (
                input,
                name,
                typing_span,
                typing,
                None,
                None,
                None,
                None,
                None,
                mods0,
            )
        }
    };
    let (input, leading_clauses) = specialization_clauses(input)?;
    let (input, mods) = feature_modifiers_after(mods0, input)?;
    let leading_subsets_value = leading_clauses
        .subsets
        .as_ref()
        .and_then(|(_, value)| value.clone())
        .or(head_subsets_value);
    let (input, value) =
        nom::combinator::opt(preceded(ws_and_notes, crate::parser::feature_value_part))
            .parse(input)?;
    let (input, trailing_clauses) = specialization_clauses(input)?;
    let (input, mods) = feature_modifiers_after(mods, input)?;
    let redefines = trailing_clauses
        .redefines
        .or(leading_clauses.redefines)
        .or(redefines);
    let subsets = trailing_clauses
        .subsets
        .or(leading_clauses.subsets)
        .map(|(target, _)| target)
        .or(head_subsets);
    let references = head_references
        .into_iter()
        .chain(leading_clauses.references)
        .chain(trailing_clauses.references)
        .collect();
    let crosses = crate::parser::usage::append_single_target_subsettings(
        leading_clauses.crosses,
        trailing_clauses.crosses,
    );
    let intersects = trailing_clauses.intersects.or(leading_clauses.intersects);
    let value =
        value.or(leading_subsets_value.map(crate::parser::feature_value::wrap_bind_expression));
    let (input, body) = attribute_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            AttributeUsage {
                name: name_str,
                short_name,
                typing,
                subsets,
                redefines,
                references,
                crosses,
                intersects,
                value,
                body,
                typing_span,
                redefines_span,
                // `RefPrefix`'s direction slot. `directed_attribute_usage` still overwrites this
                // with the direction it consumed itself, which is the same value.
                direction: prefix_direction,
                multiplicity: mods.multiplicity,
                multiplicity_modifiers: mods.modifiers.clone(),
                is_derived,
                usage_prefix,
                is_constant,
                is_reference,
                is_end,
                membership: Membership::feature(visibility, visibility_span),
            },
        ),
    ))
}

fn metadata_body_element(input: Input<'_>) -> IResult<Input<'_>, Node<AttributeBodyElement>> {
    if let Ok((next, member)) = crate::parser::metadata_annotation::extended_definition(input) {
        return Ok((
            next,
            crate::parser::node_from_to(
                input,
                next,
                AttributeBodyElement::ExtendedDefinition(Box::new(member)),
            ),
        ));
    }
    if let Ok((next, member)) = crate::parser::metadata_annotation::extended_usage(input) {
        return Ok((
            next,
            crate::parser::node_from_to(
                input,
                next,
                AttributeBodyElement::ExtendedUsage(Box::new(member)),
            ),
        ));
    }

    let start = input;
    // Member boundary: `ws_and_notes` leaves a bare `/* ... */` for this scope's
    // annotating member, which is the `Comment` production's keyword-less spelling.
    let (input, _) = crate::parser::lex::ws_and_notes(input)?;
    // A `#tag` run and a leading `ref` are both `OccurrenceUsagePrefix` slots that a sibling
    // production in this scope would otherwise claim first; see
    // `occurrence_prefix::starts_contended_prefix`. `connector::ref_decl` reads `ref part …` as a
    // `RefDecl` and `metadata_keyword_prefix` reads `#Tag` as a standalone member, and neither
    // knows about the `part` keyword that follows, so `PartUsage` gets first refusal.
    if crate::parser::occurrence_prefix::starts_contended_prefix(start) {
        if let Ok((next, usage)) = crate::parser::part::part_usage(start) {
            let elem = AttributeBodyElement::PartUsage(Box::new(usage));
            return Ok((next, node_from_to(start, next, elem)));
        }
    }
    let (input, elem) = alt((
        map(
            crate::parser::body::annotating_member,
            AttributeBodyElement::Annotating,
        ),
        map(
            crate::parser::dependency::dependency,
            AttributeBodyElement::Dependency,
        ),
        map(attribute_def, AttributeBodyElement::AttributeDef),
        map(attribute_usage, AttributeBodyElement::AttributeUsage),
        // A member with no kind keyword is a `DefaultReferenceUsage` (SysML BNF 332--333), as in
        // every other definition body: `:> annotatedElement : SysML::Usage;`, `approved = true;`.
        // It is a reference usage, not an attribute, so it is never read as an `AttributeUsage`.
        // The `ref`-led spelling of the same member is the `RefDecl` arm below.
        map(
            default_reference_usage,
            AttributeBodyElement::DefaultReferenceUsage,
        ),
        // The same structured members `attribute_body_element` already dispatches (spec42
        // Gap 40): previously this narrower grammar dropped e.g. `ref self : MetadataItem
        // redefines Metaobject::self, Item::self;` (Systems Library `Metadata.sysml`) to
        // recovery. Each member is parsed through its own production.
        map(
            crate::parser::connector::ref_decl,
            AttributeBodyElement::RefDecl,
        ),
        map(crate::parser::part::part_usage, |n| {
            AttributeBodyElement::PartUsage(Box::new(n))
        }),
        map(crate::parser::item::item_usage, |n| {
            AttributeBodyElement::ItemUsage(Box::new(n))
        }),
        map(crate::parser::part::connect_, AttributeBodyElement::Connect),
        map(
            crate::parser::occurrence_body::assert_constraint_member,
            AttributeBodyElement::AssertConstraint,
        ),
    ))
    .parse(input)?;
    Ok((input, node_from_to(start, input, elem)))
}

fn metadata_body_recovery(start: Input<'_>, end: Input<'_>) -> Node<AttributeBodyElement> {
    let recovery = build_recovery_error_node_from_span(
        start,
        end,
        METADATA_BODY_STARTERS,
        "metadata body",
        "recovered_metadata_body_element",
    );
    node_from_to(
        start,
        end,
        AttributeBodyElement::Error(node_from_to(start, end, recovery)),
    )
}

/// Metadata annotation/usage body: `;` or `{` members `}` (structured attribute bindings).
pub(crate) fn metadata_body(input: Input<'_>) -> IResult<Input<'_>, AttributeBody> {
    let (input, _) = ws_and_notes(input)?;
    if input.fragment().starts_with(b";") {
        let semicolon_start = input;
        let (input, _) = tag(&b";"[..]).parse(semicolon_start)?;
        return Ok((
            input,
            AttributeBody::Semicolon {
                semicolon_span: crate::parser::span::span_from_to(semicolon_start, input),
            },
        ));
    }
    let (input, members) = parse_structured_brace_members(
        input,
        METADATA_BODY_STARTERS,
        "metadata body",
        "recovered_metadata_body_element",
        metadata_body_element,
        metadata_body_recovery,
    )?;
    Ok((input, members.into_body()))
}

#[cfg(test)]
mod attribute_body_tests {
    use super::*;
    use crate::ast::{Expression, QualifiedReferenceId};
    use crate::parser::Input;

    fn input(text: &str) -> Input<'_> {
        crate::parser::span::test_input(text)
    }

    fn target_texts(source: Input<'_>, targets: &[QualifiedReferenceId]) -> Vec<String> {
        targets
            .iter()
            .map(|id| crate::parser::usage::reference_text(source, *id).expect("reference text"))
            .collect()
    }

    /// Spec42 Gap 49b: the bare `:>>`/`:>` shorthand (no `attribute` keyword) accepts the same
    /// comma-separated multi-target list as every other redefinition clause (`SI.kerml`'s
    /// `kelvin` member).
    #[test]
    fn bare_redefinition_shorthand_accepts_multiple_targets() {
        let (rest, node) = attribute_feature_binding(input(":>> A::x::factors, B::y::factors;"))
            .expect("bare multi-target redefinition");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        let redefines = node.value.redefines.as_ref().expect("redefines clause");
        assert_eq!(redefines.value.target.len(), 2);
        assert!(node.value.name.is_none());
    }

    /// Spec42 Gap 40: `metadata def` bodies dispatch the same structured members as other
    /// attribute-shaped bodies instead of dropping them to opaque capture (`ref self :
    /// MetadataItem redefines Metaobject::self, Item::self;`, Systems Library `Metadata.sysml`).
    #[test]
    fn metadata_body_dispatches_structured_members() {
        let (rest, body) = metadata_body(input(
            "{ ref self : M redefines Metaobject::self, Item::self; item picture : Picture; }",
        ))
        .expect("metadata body");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        let AttributeBody::Brace { elements, .. } = body else {
            panic!("expected brace body");
        };
        assert!(matches!(
            elements[0].value,
            AttributeBodyElement::RefDecl(_)
        ));
        assert!(matches!(
            elements[1].value,
            AttributeBodyElement::ItemUsage(_)
        ));
    }

    /// Spec42 Gap 38: KerML classifier-keyword declarations (other than `class`, which stays on
    /// `class_def`) nested inside an attribute-shaped body dispatch to the typed
    /// `KermlClassifierDecl` production.
    #[test]
    fn attribute_body_dispatches_nested_kerml_classifiers() {
        let source = input("classifier C1;");
        let (rest, node) = attribute_body_element(source).expect("nested classifier");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        let AttributeBodyElement::KermlClassifier(decl) = node.value else {
            panic!("expected KermlClassifier");
        };
        assert_eq!(
            decl.value.keyword,
            crate::ast::KermlClassifierKeyword::Classifier
        );
        assert_eq!(
            decl.value
                .identification
                .name
                .map(|n| crate::parser::lex::name_bytes(source, n)),
            Some(&b"C1"[..])
        );
    }

    #[test]
    fn attribute_usage_captures_intersects() {
        let source = input("attribute reading : Weight intersects a, b;");
        let (rest, node) = attribute_usage(source).expect("attribute usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value
                .intersects
                .as_ref()
                .map(|n| target_texts(source, &n.value.target)),
            Some(vec!["a".to_string(), "b".to_string()])
        );
    }

    #[test]
    fn metadata_def_keyword_less_member_is_a_default_reference_usage() {
        for text in [
            "{ :> annotatedElement : SysML::Usage; }",
            "{ :>> annotatedElement : SysML::Usage; }",
        ] {
            let source = input(text);
            let (rest, body) = metadata_body(source).expect("metadata def body");
            assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
            let AttributeBody::Brace { elements, .. } = body else {
                panic!("expected a brace body for {text}");
            };
            let [element] = elements.as_slice() else {
                panic!("expected one member for {text}, got {elements:?}");
            };
            let AttributeBodyElement::DefaultReferenceUsage(usage) = &element.value else {
                panic!("expected a DefaultReferenceUsage for {text}, got {element:?}");
            };
            assert!(usage.value.name.is_none());
            let relationship = usage
                .value
                .subsets
                .as_ref()
                .or(usage.value.redefines.as_ref())
                .expect("the authored specialization");
            assert_eq!(
                target_texts(source, &relationship.value.target),
                vec!["annotatedElement".to_string()]
            );
        }
    }

    #[test]
    fn metadata_def_ref_member_is_a_ref_decl() {
        for text in [
            "{ ref :>> annotatedElement : SysML::Usage; }",
            "{ ref :> annotatedElement : SysML::ConnectionUsage; }",
        ] {
            let source = input(text);
            let (rest, body) = metadata_body(source).expect("metadata def body");
            assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
            let AttributeBody::Brace { elements, .. } = body else {
                panic!("expected a brace body for {text}");
            };
            let [Node {
                value: AttributeBodyElement::RefDecl(decl),
                ..
            }] = elements.as_slice()
            else {
                panic!("expected one RefDecl for {text}, got {elements:?}");
            };
            assert!(decl.value.typing.is_some(), "typing is kept for {text}");
        }
    }

    #[test]
    fn attribute_usage_accepts_leading_visibility_modifier() {
        let text = "private attribute zeroDegreeCelsiusInKelvin: ThermodynamicTemperatureValue = 273.15 [K];";
        let source = input(text);
        let (rest, node) = attribute_usage(source).expect("attribute usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value
                .name
                .map(|n| crate::parser::lex::name_bytes(source, n)),
            Some(&b"zeroDegreeCelsiusInKelvin"[..])
        );
        assert_eq!(
            node.value
                .typing
                .as_ref()
                .map(|n| target_texts(source, &n.value.target)),
            Some(vec!["ThermodynamicTemperatureValue".to_string()])
        );
        assert!(node.value.value.is_some());
    }

    // --- parser work item 4b: Membership captures the previously-discarded visibility prefix ---

    #[test]
    fn attribute_usage_visibility_prefix_is_captured_on_membership() {
        let text = "private attribute zeroDegreeCelsiusInKelvin: ThermodynamicTemperatureValue = 273.15 [K];";
        let (_, node) = attribute_usage(input(text)).expect("attribute usage");
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Private)
        );
        assert_eq!(
            node.value.membership.kind,
            crate::ast::MembershipKind::FeatureMembership
        );
    }

    #[test]
    fn attribute_usage_without_visibility_prefix_has_no_membership_visibility() {
        let text = "attribute mass: Real;";
        let (_, node) = attribute_usage(input(text)).expect("attribute usage");
        assert_eq!(node.value.membership.visibility, None);
        assert_eq!(
            node.value.membership.kind,
            crate::ast::MembershipKind::FeatureMembership
        );
    }

    #[test]
    fn attribute_def_visibility_prefix_is_captured_on_membership() {
        let text = "protected attribute def Samples: Real;";
        let (rest, node) = attribute_def(input(text)).expect("attribute def");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Protected)
        );
        assert_eq!(
            node.value.membership.kind,
            crate::ast::MembershipKind::OwningMembership
        );
    }

    #[test]
    fn attribute_def_public_visibility_prefix_is_captured_on_membership() {
        let text = "public attribute def Samples: Real;";
        let (rest, node) = attribute_def(input(text)).expect("attribute def");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Public)
        );
    }

    #[test]
    fn attribute_body_element_dispatches_visibility_prefixed_declaration_to_usage_not_def() {
        let text = "private attribute zeroDegreeCelsiusInKelvin: ThermodynamicTemperatureValue = 273.15 [K];";
        let source = input(text);
        let (_, node) = attribute_body_element(source).expect("attribute body element");
        match node.value {
            AttributeBodyElement::AttributeUsage(usage) => {
                assert_eq!(
                    usage
                        .value
                        .name
                        .map(|n| crate::parser::lex::name_bytes(source, n)),
                    Some(&b"zeroDegreeCelsiusInKelvin"[..])
                );
            }
            other => panic!("expected AttributeUsage, got {other:?}"),
        }
    }

    // --- PAR-003b item 1: ordered/nonunique/derived/constant retained as typed fields ---

    #[test]
    fn attribute_usage_retains_ordered_modifier() {
        let text = "attribute readings: Real[0..*] ordered;";
        let (rest, node) = attribute_usage(input(text)).expect("attribute usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(node.value.multiplicity_modifiers.is_ordered());
        assert!(node.value.multiplicity_modifiers.is_unique());
        let multiplicity = node.value.multiplicity.expect("multiplicity retained");
        assert!(matches!(
            multiplicity.value.lower.as_deref().map(|node| &node.value),
            Some(Expression::LiteralInteger(0))
        ));
        assert!(matches!(
            multiplicity.value.upper.value,
            Expression::LiteralInfinity
        ));
    }

    #[test]
    fn attribute_usage_retains_nonunique_modifier() {
        let text = "attribute tags: String[0..*] nonunique;";
        let (rest, node) = attribute_usage(input(text)).expect("attribute usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(!node.value.multiplicity_modifiers.is_unique());
        assert!(!node.value.multiplicity_modifiers.is_ordered());
        let multiplicity = node.value.multiplicity.expect("multiplicity retained");
        assert!(matches!(
            multiplicity.value.lower.as_deref().map(|node| &node.value),
            Some(Expression::LiteralInteger(0))
        ));
        assert!(matches!(
            multiplicity.value.upper.value,
            Expression::LiteralInfinity
        ));
    }

    #[test]
    fn attribute_usage_retains_multiplicity_without_type() {
        let text = "attribute a [0..1] ordered;";
        let (rest, node) = attribute_usage(input(text)).expect("attribute usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(node.value.multiplicity_modifiers.is_ordered());
        let multiplicity = node.value.multiplicity.expect("multiplicity retained");
        assert!(matches!(
            multiplicity.value.lower.as_deref().map(|node| &node.value),
            Some(Expression::LiteralInteger(0))
        ));
        assert!(matches!(
            multiplicity.value.upper.value,
            Expression::LiteralInteger(1)
        ));
    }

    #[test]
    fn attribute_def_retains_ordered_and_nonunique_modifiers() {
        let text = "attribute def Samples :> Real[0..*] ordered nonunique;";
        let (rest, node) = attribute_def(input(text)).expect("attribute def");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(node.value.multiplicity_modifiers.is_ordered());
        assert!(!node.value.multiplicity_modifiers.is_unique());
    }

    #[test]
    fn attribute_usage_retains_derived_prefix() {
        let text = "derived attribute total: Real = a + b;";
        let source = input(text);
        let (rest, node) = attribute_usage(source).expect("attribute usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(node.value.is_derived);
        assert!(!node.value.is_constant);
        assert_eq!(
            node.value
                .name
                .map(|n| crate::parser::lex::name_bytes(source, n)),
            Some(&b"total"[..])
        );
    }

    #[test]
    fn attribute_usage_retains_constant_prefix() {
        let text = "constant attribute pi: Real = 3.14159;";
        let source = input(text);
        let (rest, node) = attribute_usage(source).expect("attribute usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(node.value.is_constant);
        assert!(!node.value.is_derived);
        assert_eq!(
            node.value
                .name
                .map(|n| crate::parser::lex::name_bytes(source, n)),
            Some(&b"pi"[..])
        );
    }

    #[test]
    fn attribute_usage_without_modifiers_defaults_to_false() {
        let text = "attribute mass: Real;";
        let (rest, node) = attribute_usage(input(text)).expect("attribute usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(node.value.multiplicity.is_none());
        assert!(!node.value.multiplicity_modifiers.is_ordered());
        assert!(node.value.multiplicity_modifiers.is_unique());
        assert!(!node.value.is_derived);
        assert!(!node.value.is_constant);
    }

    // --- gaps-doc item 3: `end` (`EndUsagePrefix`) retained as a typed field ---

    #[test]
    fn attribute_usage_retains_end_prefix() {
        let text = "end attribute mass: Real;";
        let source = input(text);
        let (rest, node) = attribute_usage(source).expect("attribute usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(node.value.is_end);
        // `end` and `derived`/`constant` are mutually exclusive alternatives per BNF
        // `UnextendedUsagePrefix : Usage = EndUsagePrefix | BasicUsagePrefix`.
        assert!(!node.value.is_derived);
        assert!(!node.value.is_constant);
        assert_eq!(
            node.value
                .name
                .map(|n| crate::parser::lex::name_bytes(source, n)),
            Some(&b"mass"[..])
        );
    }

    #[test]
    fn attribute_usage_without_end_prefix_defaults_to_false() {
        let text = "attribute mass: Real;";
        let (rest, node) = attribute_usage(input(text)).expect("attribute usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(!node.value.is_end);
    }

    // --- short-name (`<shortName>`) support on `attribute_usage`, confirmed real-usage gap: the
    // OMG Geometry domain library's `VehicleGeometryAndCoordinateFrames.sysml` example contains
    // `attribute <wcf> wheelCoordinateFrame : CoordinateFrame;` and
    // `attribute <lbpr> lugBoltPlacementRadius :>> radius default 60 [mm];`, both of which
    // previously failed with `recovered_part_def_body_element` -- `attribute_usage` had no
    // `<shortName>` handling at all, unlike `attribute_def` (shared `Identification` BNF
    // production, §8.2.2.2).

    #[test]
    fn attribute_usage_captures_short_name() {
        let text = "attribute <wcf> wheelCoordinateFrame : CoordinateFrame;";
        let source = input(text);
        let (rest, node) = attribute_usage(source).expect("attribute usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value
                .short_name
                .map(|n| crate::parser::lex::name_bytes(source, n)),
            Some(&b"wcf"[..])
        );
        assert_eq!(
            node.value
                .name
                .map(|n| crate::parser::lex::name_bytes(source, n)),
            Some(&b"wheelCoordinateFrame"[..])
        );
        assert_eq!(
            node.value
                .typing
                .as_ref()
                .map(|n| target_texts(source, &n.value.target)),
            Some(vec!["CoordinateFrame".to_string()])
        );
    }

    #[test]
    fn attribute_usage_captures_short_name_with_redefines_and_value() {
        let text = "attribute <lbpr> lugBoltPlacementRadius :>> radius default 60 [mm];";
        let source = input(text);
        let (rest, node) = attribute_usage(source).expect("attribute usage");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value
                .short_name
                .map(|n| crate::parser::lex::name_bytes(source, n)),
            Some(&b"lbpr"[..])
        );
        assert_eq!(
            node.value
                .name
                .map(|n| crate::parser::lex::name_bytes(source, n)),
            Some(&b"lugBoltPlacementRadius"[..])
        );
        assert_eq!(
            node.value
                .redefines
                .as_ref()
                .map(|n| target_texts(source, &n.value.target)),
            Some(vec!["radius".to_string()])
        );
        assert!(node.value.value.is_some());
    }

    #[test]
    fn attribute_usage_without_short_name_has_none() {
        let text = "attribute mass: Real;";
        let (_, node) = attribute_usage(input(text)).expect("attribute usage");
        assert_eq!(node.value.short_name, None);
    }

    /// `AttributeBody` is shared with `item def`/`item` usage bodies (OMG spec Annex
    /// `14c-Language Extensions.sysml`'s FMEA library example uses both `connect a to b;` and
    /// `#tag`-prefixed members extensively inside `item def` bodies) -- previously neither was
    /// recognized here at all.
    #[test]
    fn attribute_body_accepts_standalone_connect() {
        let (rest, node) =
            attribute_body_element(input("connect a to b;")).expect("standalone connect");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(matches!(node.value, AttributeBodyElement::Connect(_)));
    }

    #[test]
    fn attribute_body_accepts_bare_metadata_tag() {
        let (rest, node) = attribute_body_element(input("#Tag;")).expect("bare metadata tag");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(matches!(
            node.value,
            AttributeBodyElement::MetadataKeywordUsage(_)
        ));
    }

    #[test]
    fn attribute_body_accepts_metadata_tag_prefixing_a_connect() {
        let (rest, node) = attribute_body_element(input("#prevention connect a to b;"))
            .expect("standalone connection with prefix metadata");
        assert!(rest.fragment().is_empty());
        let AttributeBodyElement::Connect(connect) = node.value else {
            panic!("expected standalone connection");
        };
        assert_eq!(connect.value.prefix.extension_keywords.len(), 1);
    }

    #[test]
    fn attribute_body_accepts_assert_constraint() {
        let (rest, node) = attribute_body_element(input(
            "assert constraint { round(e * 1E20) == 271828182845904523536.0 }",
        ))
        .expect("assert constraint in attribute body");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(matches!(
            node.value,
            AttributeBodyElement::AssertConstraint(_)
        ));
    }

    /// Attribute / item bodies own `ref part` members (validation 15_11 / 17a).
    ///
    /// `ref part …` is a `PartUsage` whose `OccurrenceUsagePrefix` authored `ref`, not a
    /// `ReferenceUsage`: `ReferenceUsage = ( EndUsagePrefix | RefPrefix ) 'ref' Usage` and
    /// `Usage` opens with `Identification`, whose name is a `NAME` -- and `part` is a reserved
    /// keyword, so it can never be one. This scope used to reach `connector::ref_decl` first,
    /// which models the shape as a `RefDecl` carrying `RefDeclKind::Part`; the migrated
    /// `PartUsage` now gets first refusal here as it already did in part, occurrence and action
    /// bodies, so the same source is the same node in every scope.
    #[test]
    fn attribute_body_reads_ref_part_redefines_as_a_part_usage() {
        let (rest, node) =
            attribute_body_element(input("ref part :>> elements: Person;")).expect("ref part :>>");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        match &node.value {
            AttributeBodyElement::PartUsage(part) => {
                assert!(part
                    .value
                    .prefix
                    .basic()
                    .expect("basic head")
                    .reference_span
                    .is_some());
                assert!(part.value.name.is_none());
                assert!(part.value.redefines.is_some());
                assert!(part.value.typing.is_some());
            }
            other => panic!("expected PartUsage, got {other:?}"),
        }
    }

    #[test]
    fn attribute_body_reads_ref_part_name_as_a_part_usage() {
        let source = input("ref part subscriber;");
        let (rest, node) = attribute_body_element(source).expect("ref part name");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        match &node.value {
            AttributeBodyElement::PartUsage(part) => {
                assert!(part
                    .value
                    .prefix
                    .basic()
                    .expect("basic head")
                    .reference_span
                    .is_some());
                assert_eq!(
                    part.value
                        .name
                        .map(|n| crate::parser::lex::name_bytes(source, n)),
                    Some(&b"subscriber"[..])
                );
            }
            other => panic!("expected PartUsage, got {other:?}"),
        }
    }

    /// The sibling shapes `connector::ref_decl` still owns are untouched: a bare `ref` with no
    /// kind keyword, and a kinded `ref` for a family that has not migrated.
    #[test]
    fn attribute_body_still_reads_a_bare_ref_as_a_ref_declaration() {
        let source = input("ref subscriber : Person;");
        let (rest, node) = attribute_body_element(source).expect("bare ref");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        match &node.value {
            AttributeBodyElement::RefDecl(decl) => {
                assert_eq!(
                    decl.value
                        .name
                        .map(|n| crate::parser::lex::name_bytes(source, n)),
                    Some(&b"subscriber"[..])
                )
            }
            other => panic!("expected RefDecl, got {other:?}"),
        }
    }
}

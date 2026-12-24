use crate::ast::{
    ActorDecl, ActorUsage, CaseReturnDecl, DeclarationName, IncludeUseCase, Membership, Node,
    Objective, ParseErrorNode, RefRedefinition, ReturnRef, ReturnRefBody, ReturnRefBodyElement,
    SubjectRef, ThenIncludeUseCase, ThenUseCaseUsage, UseCaseDef, UseCaseDefBody,
    UseCaseDefBodyElement, UseCaseUsage, Visibility,
};
use crate::parser::attribute::attribute_def;
use crate::parser::body::parse_structured_brace_members;
use crate::parser::constraint::return_expression_stmt;
use crate::parser::definition_prefix::{parse_definition_prefix, DefinitionPrefixOptions};
use crate::parser::lex::{
    identification, name, qualified_reference, skip_statement_or_block, visibility_prefix, ws1,
    ws_and_notes, USE_CASE_BODY_STARTERS,
};
use crate::parser::node_from_to;
use crate::parser::requirement::{parse_requirement_usage_payload, subject_decl};
use crate::parser::usage::multiplicity_node;
use crate::parser::Input;
use crate::parser::{build_recovery_error_node, build_recovery_error_node_from_span};
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::combinator::{map, opt};
use nom::sequence::preceded;
use nom::{IResult, Parser};

#[cfg(test)]
mod use_case_member_tests {
    use super::*;

    fn input(text: &str) -> Input<'_> {
        crate::parser::span::test_input(text)
    }

    /// Spec42 Gap 46: the typing on an actor declaration is optional (`actor environment;`,
    /// `actor passenger [0..4];`, OMG spec Annex A).
    #[test]
    fn actor_usage_accepts_the_untyped_form() {
        let src = input("actor environment;");
        let (rest, node) = actor_usage(src).expect("bare actor");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value
                .name
                .map(|n| crate::parser::lex::name_bytes(src, n)),
            Some(&b"environment"[..])
        );
        assert!(node.value.type_name.is_none());

        let (_, node) = actor_usage(input("actor passenger [0..4];")).expect("actor with mult");
        assert!(node.value.type_name.is_none());
        assert!(node.value.multiplicity.is_some());

        assert!(
            actor_usage(input("actor ;")).is_ok(),
            "Identification and specialization are optional in ActorUsage's Usage declaration"
        );
    }

    /// Spec42 Gap 45: the directed parameter shorthand dispatches inside use-case-family
    /// bodies (`in scenario = cityScenario;`).
    #[test]
    fn use_case_body_dispatches_directed_parameters() {
        let (rest, node) =
            use_case_def_body_element(input("in scenario = cityScenario;")).expect("in shorthand");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(matches!(node.value, UseCaseDefBodyElement::InOutDecl(_)));
    }
}

fn subject_ref(input: Input<'_>) -> IResult<Input<'_>, Node<SubjectRef>> {
    let start = input;
    let (input, _) = preceded(ws_and_notes, tag(&b"subject"[..])).parse(input)?;
    let (input, _) = preceded(ws_and_notes, tag(&b";"[..])).parse(input)?;
    Ok((input, node_from_to(start, input, SubjectRef {})))
}

pub(crate) fn include_use_case(input: Input<'_>) -> IResult<Input<'_>, Node<IncludeUseCase>> {
    // Speculated at member starts it does not own; refuse unless one of this production's
    // leading words follows the trivia, before entering an arena transaction.
    {
        let (cursor, _) = crate::parser::lex::ws_and_notes(input)?;
        if !crate::parser::lex::starts_with_keyword(cursor.fragment(), b"include") {
            return Err(nom::Err::Error(nom::error::Error::new(
                input,
                nom::error::ErrorKind::Tag,
            )));
        }
    }
    crate::parser::span::reference_transaction(input, include_use_case_inner)
}

fn include_use_case_inner(input: Input<'_>) -> IResult<Input<'_>, Node<IncludeUseCase>> {
    let start = input;
    let (input, _) = preceded(ws_and_notes, tag(&b"include"[..])).parse(input)?;
    let (input, _) = ws1(input)?;
    // `'include' ( OwnedReferenceSubsetting FeatureSpecializationPart? | UseCaseUsageKeyword
    // UsageDeclaration? )` (SysML BNF 2300-2306) is a choice. The `use case` keyword pair selects
    // the second alternative, whose declaration *declares* a usage rather than referencing one.
    let use_case_keyword: IResult<Input<'_>, (crate::ast::Span, ())> =
        crate::parser::span::with_span(|i| {
            let (i, _) = tag(&b"use"[..]).parse(i)?;
            let (i, _) = ws1(i)?;
            let (i, _) = tag(&b"case"[..]).parse(i)?;
            Ok((i, ()))
        })
        .parse(input);
    let (input, use_case_keyword_span) = match use_case_keyword {
        Ok((rest, (span, ()))) => (rest, Some(span)),
        Err(_) => (input, None),
    };
    let (input, declaration, target, multiplicity) = if use_case_keyword_span.is_some() {
        let (input, _) = ws_and_notes(input)?;
        let (input, declaration) = crate::parser::usage::usage_declaration(input)?;
        (input, Some(declaration), None, None)
    } else {
        // `OwnedReferenceSubsetting` is a qualified name or a feature chain.
        let (input, reference) = crate::parser::lex::reference_path(input)?;
        let (input, multiplicity) = opt(multiplicity_node).parse(input)?;
        (input, None, Some(reference), multiplicity)
    };
    let (input, _) = ws_and_notes(input)?;
    let (input, body) = use_case_def_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            IncludeUseCase {
                use_case_keyword_span,
                declaration,
                target,
                multiplicity,
                body,
            },
        ),
    ))
}

fn then_include_use_case(input: Input<'_>) -> IResult<Input<'_>, Node<ThenIncludeUseCase>> {
    let start = input;
    let (input, _) = preceded(ws_and_notes, tag(&b"then"[..])).parse(input)?;
    let (input, _) = ws1(input)?;
    let (input, include) = include_use_case(input)?;
    Ok((
        input,
        node_from_to(start, input, ThenIncludeUseCase { include }),
    ))
}

fn use_case_usage_tail(
    input: Input<'_>,
    ident: Option<DeclarationName>,
    short_name: Option<DeclarationName>,
    is_abstract: bool,
    membership: crate::ast::Membership,
) -> IResult<Input<'_>, UseCaseUsage> {
    // `parse_feature_usage_header` rather than `usage_header` + `take_until_terminator`: the
    // latter skipped whatever stood between the typing and the body, so `abstract case subcases :
    // Case[0..*] :> cases, subcalculations { ... }` (Systems Library `Cases.sysml:56`) lost its
    // multiplicity and both subsets targets without a diagnostic.
    let (input, header) = crate::parser::definition_header::parse_feature_usage_header(input)?;
    let (input, body) = use_case_def_body(input)?;
    Ok((
        input,
        UseCaseUsage {
            name: ident,
            short_name,
            typing: header.typing,
            is_abstract,
            is_variation: false,
            multiplicity: header.multiplicity,
            subsets: header.subsets,
            redefines: header.redefines,
            body,
            membership,
        },
    ))
}

fn use_case_usage_in_body(input: Input<'_>) -> IResult<Input<'_>, Node<UseCaseUsage>> {
    let start = input;
    let (input, _) = preceded(ws_and_notes, tag(&b"use"[..])).parse(input)?;
    let (input, _) = ws1(input)?;
    let (input, _) = tag(&b"case"[..]).parse(input)?;
    let (input, _) = ws1(input)?;
    let (input, ident) = name(input)?;
    // No visibility grammar at this "then use case ..." control-flow position; only the
    // member-position `use_case_usage` parser below captures real visibility. Same for the short
    // name: this control-flow continuation names an existing usage inline, not a fresh
    // declaration, so there is no `Identification` short-name slot here either.
    let (input, usage) = use_case_usage_tail(
        input,
        Some(ident),
        None,
        false,
        crate::ast::Membership::feature(None, crate::ast::Span::dummy()),
    )?;
    Ok((input, node_from_to(start, input, usage)))
}

fn then_use_case_usage(input: Input<'_>) -> IResult<Input<'_>, Node<ThenUseCaseUsage>> {
    let start = input;
    let (input, _) = preceded(ws_and_notes, tag(&b"then"[..])).parse(input)?;
    let (input, _) = ws1(input)?;
    let (input, use_case) = use_case_usage_in_body(input)?;
    Ok((
        input,
        node_from_to(start, input, ThenUseCaseUsage { use_case }),
    ))
}

fn ref_redefinition(input: Input<'_>) -> IResult<Input<'_>, Node<RefRedefinition>> {
    // Speculated at member starts it does not own; refuse unless one of this production's
    // leading words follows the trivia, before entering an arena transaction.
    {
        let (cursor, _) = ws_and_notes(input)?;
        if !crate::parser::lex::starts_with_keyword(cursor.fragment(), b"ref") {
            return Err(nom::Err::Error(nom::error::Error::new(
                input,
                nom::error::ErrorKind::Tag,
            )));
        }
    }
    crate::parser::span::reference_transaction(input, ref_redefinition_inner)
}

fn ref_redefinition_inner(input: Input<'_>) -> IResult<Input<'_>, Node<RefRedefinition>> {
    let start = input;
    let (input, _) = preceded(ws_and_notes, tag(&b"ref"[..])).parse(input)?;
    let (input, _) = ws_and_notes(input)?;
    let (input, _) = tag(&b":>>"[..]).parse(input)?;
    let (input, _) = ws_and_notes(input)?;
    let (input, target) = qualified_reference(input)?;
    let (body_start, _) = ws_and_notes(input)?;
    let (input, body) = use_case_def_body(body_start)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            RefRedefinition {
                target,
                body: node_from_to(body_start, input, body),
            },
        ),
    ))
}

/// Parses `return [attribute|part]? [:>>]? <name>? [:|:> <type>] [mult]? [=|:= <expr>] ;`
/// or anonymous `return : Type [= expr];`.
///
/// Handles the common verification/analysis case body forms where `return` declares
/// the output parameter (e.g. `return verdict : VerdictKind = ...`).
/// This is tried before `return_ref` so that `return ref` forms still reach `return_ref`.
fn case_return_decl(input: Input<'_>) -> IResult<Input<'_>, Node<CaseReturnDecl>> {
    crate::parser::span::reference_transaction(input, case_return_decl_inner)
}

fn case_return_decl_inner(input: Input<'_>) -> IResult<Input<'_>, Node<CaseReturnDecl>> {
    let start = input;
    let (input, _) = preceded(ws_and_notes, tag(&b"return"[..])).parse(input)?;
    let (input, _) = ws1(input)?;
    // Reject `return ref ...` — that's handled by return_ref.
    let (after_ws, _) = ws_and_notes(input)?;
    if crate::parser::lex::starts_with_keyword(after_ws.fragment(), b"ref") {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    }
    // Optional `attribute` / `part` keywords (`return part :>> selectedAlternative : Engine;`).
    let (input, _) = ws_and_notes(input)?;
    let (input, feature_kind) = opt(alt((
        map(nom::bytes::complete::tag(&b"attribute"[..]), |_| {
            crate::ast::CaseReturnFeatureKind::Attribute
        }),
        map(nom::bytes::complete::tag(&b"part"[..]), |_| {
            crate::ast::CaseReturnFeatureKind::Part
        }),
    )))
    .parse(input)?;
    let (input, _) = ws_and_notes(input)?;
    // Optional `:>>` redefine — may appear before or after the feature-kind keyword; we already
    // consumed the keyword above, so only the post-keyword form remains here.
    let (input, is_redefine) = if input.fragment().starts_with(b":>>") {
        let (input, _) = tag(&b":>>"[..]).parse(input)?;
        (input, true)
    } else {
        (input, false)
    };
    let (input, _) = ws_and_notes(input)?;
    // A `:>>` form carries a semantic target, not a declaration name. Ordinary and anonymous
    // return declarations keep those grammar alternatives structurally distinct.
    let (input, (declaration_name, target)) = if is_redefine {
        let (input, target) = qualified_reference(input)?;
        (input, (None, Some(target)))
    } else if input.fragment().starts_with(b":") && !input.fragment().starts_with(b":>") {
        (input, (None, None))
    } else {
        let (input, declaration_name) = name(input)?;
        (input, (Some(declaration_name), None))
    };
    // Optional `: type` or `:> type`.
    let (input, _) = ws_and_notes(input)?;
    let (input, (is_subsetting, type_name)) = if input.fragment().starts_with(b":>>") {
        (input, (false, None))
    } else if input.fragment().starts_with(b":>") {
        let (input, _) = tag(&b":>"[..]).parse(input)?;
        let (input, _) = ws_and_notes(input)?;
        let (input, tn) = crate::parser::lex::qualified_reference(input)?;
        (input, (true, Some(tn)))
    } else if input.fragment().starts_with(b":") {
        let (input, _) = tag(&b":"[..]).parse(input)?;
        let (input, _) = ws_and_notes(input)?;
        let (input, tn) = crate::parser::lex::qualified_reference(input)?;
        (input, (false, Some(tn)))
    } else {
        (input, (false, None))
    };
    let (input, multiplicity) = opt(crate::parser::usage::multiplicity_node).parse(input)?;
    // Trailing `:>>` on a named declaration: `return verdict : VerdictKind :>> result;`
    // (Systems Library `VerificationCases.sysml:22`). The leading form is handled above, where
    // the target stands in for the declaration name; here a name was already written.
    let (input, redefines) =
        opt(preceded(ws_and_notes, crate::parser::usage::redefinition)).parse(input)?;
    let (input, value) = opt(preceded(
        ws_and_notes,
        crate::parser::feature_value::feature_value_part,
    ))
    .parse(input)?;
    let (input, _) = preceded(ws_and_notes, tag(&b";"[..])).parse(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            CaseReturnDecl {
                declaration_name,
                target,
                type_name,
                value,
                is_subsetting,
                feature_kind,
                multiplicity,
                redefines,
            },
        ),
    ))
}

fn return_ref_body_element(input: Input<'_>) -> IResult<Input<'_>, Node<ReturnRefBodyElement>> {
    if let Ok((next, member)) = crate::parser::metadata_annotation::extended_definition(input) {
        return Ok((
            next,
            crate::parser::node_from_to(
                input,
                next,
                ReturnRefBodyElement::ExtendedDefinition(Box::new(member)),
            ),
        ));
    }
    if let Ok((next, member)) = crate::parser::metadata_annotation::extended_usage(input) {
        return Ok((
            next,
            crate::parser::node_from_to(
                input,
                next,
                ReturnRefBodyElement::ExtendedUsage(Box::new(member)),
            ),
        ));
    }

    let start = input;
    // Member boundary: `ws_and_notes` leaves a bare `/* ... */` for this scope's
    // annotating member, which is the `Comment` production's keyword-less spelling.
    let (input, _) = crate::parser::lex::ws_and_notes(input)?;
    let (input, element) = alt((
        map(
            crate::parser::body::annotating_member,
            ReturnRefBodyElement::Annotating,
        ),
        map(return_expression_stmt, ReturnRefBodyElement::Result),
    ))
    .parse(input)?;
    Ok((input, node_from_to(start, input, element)))
}

fn return_ref_body(input: Input<'_>) -> IResult<Input<'_>, Node<ReturnRefBody>> {
    let (input, _) = ws_and_notes(input)?;
    let start = input;
    if input.fragment().starts_with(b";") {
        let semicolon_start = input;
        let (input, _) = tag(&b";"[..]).parse(semicolon_start)?;
        return Ok((
            input,
            node_from_to(
                start,
                input,
                ReturnRefBody::Semicolon {
                    semicolon_span: crate::parser::span::span_from_to(semicolon_start, input),
                },
            ),
        ));
    }
    let starters: &[&[u8]] = &[b"doc", b"return"];
    let (input, members) = parse_structured_brace_members(
        input,
        starters,
        "return reference body",
        "recovered_return_ref_body_element",
        return_ref_body_element,
        |start, end| {
            let recovery = build_recovery_error_node_from_span(
                start,
                end,
                starters,
                "return reference body",
                "recovered_return_ref_body_element",
            );
            let error = node_from_to(start, end, recovery);
            node_from_to(start, end, ReturnRefBodyElement::Error(error))
        },
    )?;
    Ok((input, node_from_to(start, input, members.into_body())))
}

fn return_ref(input: Input<'_>) -> IResult<Input<'_>, Node<ReturnRef>> {
    crate::parser::span::reference_transaction(input, return_ref_inner)
}

fn return_ref_inner(input: Input<'_>) -> IResult<Input<'_>, Node<ReturnRef>> {
    let start = input;
    let (input, _) = preceded(ws_and_notes, tag(&b"return"[..])).parse(input)?;
    let (input, _) = ws1(input)?;
    let (input, _) = tag(&b"ref"[..]).parse(input)?;
    let (input, _) = ws1(input)?;
    // `'ref' UsageDeclaration`: a full `Identification`, either half optional.
    let (
        input,
        crate::ast::Identification {
            short_name,
            name: n,
        },
    ) = crate::parser::lex::identification(input)?;
    let (input, mult) = opt(preceded(ws_and_notes, multiplicity_node)).parse(input)?;
    let (input, _) = ws_and_notes(input)?;
    let (input, body) = return_ref_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            ReturnRef {
                name: n,
                short_name,
                multiplicity: mult,
                body,
            },
        ),
    ))
}

fn map_use_case_body_recovery(start: Input<'_>, end: Input<'_>) -> UseCaseDefBodyElement {
    let recovery = build_recovery_error_node_from_span(
        start,
        end,
        USE_CASE_BODY_STARTERS,
        "use case body",
        "recovered_use_case_body_element",
    );
    let node: Node<ParseErrorNode> = node_from_to(start, end, recovery);
    UseCaseDefBodyElement::Error(node)
}

fn other_use_case_body_element(input: Input<'_>) -> IResult<Input<'_>, UseCaseDefBodyElement> {
    // Member boundary: `ws_and_notes` leaves a bare `/* ... */` for this scope's
    // annotating member, which is the `Comment` production's keyword-less spelling.
    let (input, _) = crate::parser::lex::ws_and_notes(input)?;
    let start_after_ws = input;

    // If this looks like a genuine syntax error we have a targeted diagnostic for (e.g. `actor: User;`),
    // let the body recovery path create an `Error` element so `parse_with_diagnostics` surfaces it.
    let trimmed = start_after_ws.fragment();
    let is_redefinition = trimmed.windows(3).any(|w| w == b":>>");
    let diag = build_recovery_error_node(
        start_after_ws,
        USE_CASE_BODY_STARTERS,
        "use case body",
        "recovered_use_case_body_element",
    );
    if matches!(
        diag.code.as_str(),
        "missing_type_reference"
            | "unexpected_keyword_in_scope"
            | "unrecognized_declaration_in_scope"
            | "missing_expression_after_operator"
            | "unsupported_annotation_syntax"
            | "malformed_annotation_head"
    ) && !is_redefinition
    {
        return Err(nom::Err::Error(nom::error::Error::new(
            start_after_ws,
            nom::error::ErrorKind::Tag,
        )));
    }

    let (input, _) = skip_statement_or_block(input)?;
    if input.location_offset() == start_after_ws.location_offset() {
        return Err(nom::Err::Error(nom::error::Error::new(
            start_after_ws,
            nom::error::ErrorKind::Many0,
        )));
    }
    let recovery = build_recovery_error_node_from_span(
        start_after_ws,
        input,
        USE_CASE_BODY_STARTERS,
        "use case body",
        "recovered_use_case_body_element",
    );
    Ok((
        input,
        UseCaseDefBodyElement::Error(node_from_to(start_after_ws, input, recovery)),
    ))
}

pub(crate) fn actor_decl(input: Input<'_>) -> IResult<Input<'_>, Node<ActorDecl>> {
    let start = input;
    let (input, _) = tag(&b"actor"[..]).parse(input)?;
    let (input, _) = ws1(input)?;
    let (input, ident) = identification(input)?;
    let (input, _) = preceded(ws_and_notes, tag(&b";"[..])).parse(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            ActorDecl {
                identification: ident,
            },
        ),
    ))
}

/// use case name ( : type )? CaseBody
pub(crate) fn use_case_usage(input: Input<'_>) -> IResult<Input<'_>, Node<UseCaseUsage>> {
    let start = input;
    let (input, _) = ws_and_notes(input)?;
    let (input, (visibility_span, visibility)) = crate::parser::lex::visibility_prefix(input)?;
    let (input, abstract_kw) =
        nom::combinator::opt(preceded(tag(&b"abstract"[..]), ws1)).parse(input)?;
    let (input, variation_kw) = if abstract_kw.is_none() {
        nom::combinator::opt(preceded(tag(&b"variation"[..]), ws1)).parse(input)?
    } else {
        (input, None)
    };
    let (input, _) = tag(&b"use"[..]).parse(input)?;
    let (input, _) = ws1(input)?;
    let (input, _) = tag(&b"case"[..]).parse(input)?;
    // `UseCaseUsage = ... 'use' 'case' ConstraintUsageDeclaration`, whose `Identification` makes
    // both the short name and the name optional: `use case <'S-01'> prepare { ... }`,
    // `use case <'S-01'> : Prepare;` and the anonymous `use case : Prepare;` all declare one.
    let (
        input,
        crate::ast::Identification {
            short_name,
            name: ident,
        },
    ) = crate::parser::lex::identification(input)?;
    let (input, mut usage) = use_case_usage_tail(
        input,
        ident,
        short_name,
        abstract_kw.is_some(),
        crate::ast::Membership::feature(visibility, visibility_span),
    )?;
    usage.is_variation = variation_kw.is_some();
    Ok((input, node_from_to(start, input, usage)))
}

pub(crate) fn use_case_def(input: Input<'_>) -> IResult<Input<'_>, Node<UseCaseDef>> {
    let start = input;
    let (input, prefix) = parse_definition_prefix(
        input,
        DefinitionPrefixOptions::new(b"use")
            .with_second_keyword(b"case")
            .def_required()
            .individual_allowed()
            .with_captured_visibility(),
    )?;
    let (input, body) = use_case_def_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            UseCaseDef {
                is_individual: prefix.is_individual,
                identification: prefix.identification,
                specializes: prefix.specializes,
                definition_prefix: prefix.basic_prefix,
                body,
                membership: crate::ast::Membership::owning(
                    prefix.visibility,
                    prefix.visibility_span,
                ),
            },
        ),
    ))
}

pub(crate) fn use_case_def_body(input: Input<'_>) -> IResult<Input<'_>, UseCaseDefBody> {
    alt((crate::parser::body::semicolon_body, use_case_def_body_brace)).parse(input)
}

fn use_case_def_body_brace(input: Input<'_>) -> IResult<Input<'_>, UseCaseDefBody> {
    let (input, members) = parse_structured_brace_members(
        input,
        USE_CASE_BODY_STARTERS,
        "use case body",
        "recovered_use_case_body_element",
        use_case_def_body_element,
        |start, end| node_from_to(start, end, map_use_case_body_recovery(start, end)),
    )?;
    Ok((input, members.into_body()))
}

pub(crate) fn use_case_def_body_element(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<UseCaseDefBodyElement>> {
    if let Ok((next, member)) = crate::parser::metadata_annotation::extended_definition(input) {
        return Ok((
            next,
            crate::parser::node_from_to(
                input,
                next,
                UseCaseDefBodyElement::ExtendedDefinition(Box::new(member)),
            ),
        ));
    }
    if let Ok((next, member)) = crate::parser::metadata_annotation::extended_usage(input) {
        return Ok((
            next,
            crate::parser::node_from_to(
                input,
                next,
                UseCaseDefBodyElement::ExtendedUsage(Box::new(member)),
            ),
        ));
    }

    // Member boundary: `ws_and_notes` leaves a bare `/* ... */` for this scope's
    // annotating member, which is the `Comment` production's keyword-less spelling.
    let (input, _) = crate::parser::lex::ws_and_notes(input)?;
    let start = input;
    // `dependency` is reserved, so a leading one can only start a `Dependency`. Dispatch it here
    // and let a failure reach the body's structured recovery, which also rolls back the
    // references the failed attempt allocated: the expression and skip fallbacks below would
    // otherwise run past a missing `;` into the next member.
    if crate::parser::lex::starts_with_keyword(start.fragment(), b"dependency") {
        let (next, dependency) = crate::parser::dependency::dependency(start)?;
        return Ok((
            next,
            node_from_to(start, next, UseCaseDefBodyElement::Dependency(dependency)),
        ));
    }
    if !crate::parser::body::starts_bare_comment(start) {
        if let Ok((next, usage)) = crate::parser::part::variant_usage(start) {
            return Ok((
                next,
                node_from_to(start, next, UseCaseDefBodyElement::VariantUsage(usage)),
            ));
        }
    }
    // A `#tag` run and a leading `ref` are both `OccurrenceUsagePrefix` slots that a sibling
    // production in this scope would otherwise claim first; see
    // `occurrence_prefix::starts_contended_prefix`. `connector::ref_decl` reads `ref part …` as a
    // `RefDecl` and `metadata_keyword_prefix` reads `#Tag` as a standalone member, and neither
    // knows about the kind keyword that follows, so each migrated occurrence-usage family gets
    // first refusal. A failed AnalysisCaseUsage attempt preserves the established `ref case` and
    // `ref verification` RefDecl paths below.
    if crate::parser::occurrence_prefix::starts_contended_prefix(start) {
        if let Ok((next, usage)) = crate::parser::case::analysis_case_usage(start) {
            let elem = UseCaseDefBodyElement::AnalysisCaseUsage(Box::new(usage));
            return Ok((next, node_from_to(start, next, elem)));
        }
        if let Ok((next, usage)) = crate::parser::part::part_usage(start) {
            let elem = UseCaseDefBodyElement::PartUsage(Box::new(usage));
            return Ok((next, node_from_to(start, next, elem)));
        }
        // `CalculationUsage` owns its `#Tag` too (#180); it refuses by lookahead unless `calc`
        // follows the prefix.
        if let Ok((next, usage)) = crate::parser::constraint::calc_usage(start) {
            let elem = UseCaseDefBodyElement::CalcUsage(Box::new(usage));
            return Ok((next, node_from_to(start, next, elem)));
        }
    }
    // `CaseBodyItem : ActionBodyItem`. These have no arm below, and each keyword would otherwise
    // fall through to the expression arm and become a stray feature reference. Transactional:
    // when the action parser declines (`if a ? b else c` is a result expression), the references
    // it allocated must not stay in the arena.
    if starts_case_body_action_member(start) {
        if let Ok((next, member)) = crate::parser::span::reference_transaction(
            start,
            crate::parser::action::action_def_body_element,
        ) {
            let elem = UseCaseDefBodyElement::ActionMember(Box::new(member));
            return Ok((next, node_from_to(start, next, elem)));
        }
    }
    let (input, elem) = alt((
        alt((
            map(
                crate::parser::body::annotating_member,
                UseCaseDefBodyElement::Annotating,
            ),
            map(
                crate::parser::metadata_annotation::metadata_keyword_usage,
                UseCaseDefBodyElement::MetadataKeywordUsage,
            ),
            map(
                crate::parser::metadata_annotation::metadata_keyword_prefix,
                UseCaseDefBodyElement::MetadataKeywordUsage,
            ),
            map(
                crate::parser::import::import_,
                UseCaseDefBodyElement::Import,
            ),
            map(attribute_def, UseCaseDefBodyElement::AttributeDef),
            map(
                crate::parser::attribute::directed_attribute_usage,
                UseCaseDefBodyElement::AttributeUsage,
            ),
            map(
                crate::parser::attribute::attribute_usage,
                UseCaseDefBodyElement::AttributeUsage,
            ),
            map(subject_decl, UseCaseDefBodyElement::SubjectDecl),
            map(subject_ref, UseCaseDefBodyElement::SubjectRef),
            map(actor_usage, UseCaseDefBodyElement::ActorUsage),
            map(objective, UseCaseDefBodyElement::Objective),
            // A case body is a SysML `ActionBody` (`CaseBodyItem : ActionBodyItem`), so
            // `first <node>;` / `then <target>;` use the shared action-flow parsers exactly as
            // `entry`/`do`/`exit` state bodies do. `then done;` reaches `then_action` lower in
            // the list as a `ThenTarget::Feature` reference to `done`.
            map(
                crate::parser::action::first_stmt,
                UseCaseDefBodyElement::FirstStmt,
            ),
        )),
        alt((
            map(
                then_include_use_case,
                UseCaseDefBodyElement::ThenIncludeUseCase,
            ),
            // Nested in a sub-alt to stay under nom's 21-branch limit. The plain nested case
            // usage comes after the `then ...` form, which owns the control-flow spelling of the
            // same keywords.
            nom::branch::alt((
                map(then_use_case_usage, UseCaseDefBodyElement::ThenUseCaseUsage),
                map(use_case_usage, |n| {
                    UseCaseDefBodyElement::UseCaseUsage(Box::new(n))
                }),
                map(crate::parser::case::verification_case_usage, |n| {
                    UseCaseDefBodyElement::VerificationCaseUsage(Box::new(n))
                }),
                // Last of the three: `case` is a prefix of nothing here, but keeping it after
                // `use case` and `verification` matches the order the keywords are written.
                map(crate::parser::case::case_usage, |n| {
                    UseCaseDefBodyElement::CaseUsage(Box::new(n))
                }),
            )),
            map(include_use_case, UseCaseDefBodyElement::IncludeUseCase),
            // Full `ref` declarations (`ref use case self : UseCase :>> Case::self;`, Systems
            // Library `UseCases.sysml`; spec42 Gap 34). `ref_redefinition` first so the bare
            // `ref :>> target { ... }` shorthand keeps its dedicated node; nested in a sub-alt
            // to stay under nom's 21-branch limit. The directed parameter-member shorthand
            // (`in scenario = cityScenario;`, `out voltage :> ... = ...;`; spec42 Gap 45)
            // rides in the same sub-alt, mirroring `CalcDefBodyElement`'s wiring.
            nom::branch::alt((
                map(ref_redefinition, UseCaseDefBodyElement::RefRedefinition),
                map(crate::parser::connector::ref_decl, |n| {
                    UseCaseDefBodyElement::Ref(Box::new(n))
                }),
                map(crate::parser::action::in_out_decl, |n| {
                    UseCaseDefBodyElement::InOutDecl(Box::new(n))
                }),
            )),
            map(
                crate::parser::occurrence_body::assert_constraint_member,
                UseCaseDefBodyElement::AssertConstraint,
            ),
            map(case_return_decl, UseCaseDefBodyElement::CaseReturnDecl),
            map(return_ref, UseCaseDefBodyElement::ReturnRef),
            map(
                crate::parser::action::assign_stmt,
                UseCaseDefBodyElement::Assign,
            ),
            map(
                crate::parser::action::for_loop,
                UseCaseDefBodyElement::ForLoop,
            ),
            map(
                crate::parser::action::then_action,
                UseCaseDefBodyElement::ThenAction,
            ),
            map(crate::parser::action::action_usage, |n| {
                UseCaseDefBodyElement::ActionUsage(Box::new(n))
            }),
            map(crate::parser::case::analysis_case_usage, |n| {
                UseCaseDefBodyElement::AnalysisCaseUsage(Box::new(n))
            }),
            // `calc_usage` owns the whole `OccurrenceUsagePrefix`, direction included, so
            // `in calc eval : F;` and `calc c : T;` are one arm.
            map(crate::parser::constraint::calc_usage, |n| {
                UseCaseDefBodyElement::CalcUsage(Box::new(n))
            }),
            map(directed_requirement_usage, |n| {
                UseCaseDefBodyElement::RequirementUsage(Box::new(n))
            }),
            map(crate::parser::requirement::requirement_usage, |n| {
                UseCaseDefBodyElement::RequirementUsage(Box::new(n))
            }),
            map(crate::parser::part::part_usage, |n| {
                UseCaseDefBodyElement::PartUsage(Box::new(n))
            }),
            map(
                crate::parser::flow::flow_usage_member,
                UseCaseDefBodyElement::FlowUsage,
            ),
            // Nested in a sub-alt to stay under nom's 21-branch limit.
            nom::branch::alt((
                // Keyword-less feature usage with an explicit typing / redefinition / value
                // (`launchVehicle : SaturnV = ...;`, Apollo 11 `analysis` body; official Vehicle
                // Analysis Demo), and a bare `name;`. Ordered before the expression arm so the
                // name is not consumed as a lone `FeatureRef` expression.
                map(crate::parser::constraint::calc_named_binding, |n| {
                    UseCaseDefBodyElement::DefaultReferenceUsage(Box::new(n))
                }),
                |i| {
                    let (i, _) = ws_and_notes(i)?;
                    // Don't steal declaration keywords as FeatureRef expressions.
                    if is_use_case_statement_keyword(i.fragment()) {
                        return Err(nom::Err::Error(nom::error::Error::new(
                            i,
                            nom::error::ErrorKind::Tag,
                        )));
                    }
                    let (i, result) = crate::parser::constraint::result_expression_member(i)?;
                    Ok((
                        i,
                        match result {
                            Ok(expression) => UseCaseDefBodyElement::Expression(expression),
                            Err(error) => UseCaseDefBodyElement::Error(error),
                        },
                    ))
                },
            )),
            other_use_case_body_element,
        )),
    ))
    .parse(input)?;
    Ok((input, node_from_to(start, input, elem)))
}

/// Whether `input`, after its visibility, starts an `ActionBodyItem` the case body has no arm for.
fn starts_case_body_action_member(input: Input<'_>) -> bool {
    const STARTERS: &[&[u8]] = &[
        b"accept",
        b"decide",
        b"exhibit",
        b"fork",
        b"if",
        b"item",
        b"join",
        b"loop",
        b"merge",
        b"perform",
        b"send",
        b"state",
        b"terminate",
        b"view",
        b"while",
    ];
    STARTERS
        .iter()
        .any(|keyword| crate::parser::occurrence_prefix::kind_keyword_follows(input, keyword))
}

fn is_use_case_statement_keyword(frag: &[u8]) -> bool {
    crate::parser::lex::starts_with_keyword(frag, b"in")
        || crate::parser::lex::starts_with_keyword(frag, b"out")
        || crate::parser::lex::starts_with_keyword(frag, b"inout")
        || crate::parser::lex::starts_with_keyword(frag, b"return")
        || crate::parser::lex::starts_with_keyword(frag, b"calc")
        || crate::parser::lex::starts_with_keyword(frag, b"requirement")
        || crate::parser::lex::starts_with_keyword(frag, b"attribute")
        || crate::parser::lex::starts_with_keyword(frag, b"part")
        || crate::parser::lex::starts_with_keyword(frag, b"private")
        || crate::parser::lex::starts_with_keyword(frag, b"protected")
        || crate::parser::lex::starts_with_keyword(frag, b"public")
        || crate::parser::lex::starts_with_keyword(frag, b"action")
        || crate::parser::lex::starts_with_keyword(frag, b"analysis")
        || crate::parser::lex::starts_with_keyword(frag, b"for")
        || crate::parser::lex::starts_with_keyword(frag, b"assign")
        || crate::parser::lex::starts_with_keyword(frag, b"perform")
        || crate::parser::lex::starts_with_keyword(frag, b"subject")
        || crate::parser::lex::starts_with_keyword(frag, b"actor")
        || crate::parser::lex::starts_with_keyword(frag, b"objective")
        || crate::parser::lex::starts_with_keyword(frag, b"flow")
}

fn directed_requirement_usage(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<crate::ast::RequirementUsage>> {
    let (input, direction) = crate::parser::attribute::direction_prefix(input)?;
    let (input, mut usage) = crate::parser::requirement::requirement_usage(input)?;
    usage.value.direction = Some(direction);
    Ok((input, usage))
}

pub(crate) fn actor_usage(input: Input<'_>) -> IResult<Input<'_>, Node<ActorUsage>> {
    // Speculated at member starts it does not own; refuse by lookahead before entering an
    // arena transaction. See [`kind_keyword_follows`](crate::parser::occurrence_prefix::kind_keyword_follows).
    if !crate::parser::occurrence_prefix::kind_keyword_follows(input, b"actor") {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Tag,
        )));
    }
    crate::parser::span::reference_transaction(input, actor_usage_inner)
}

fn actor_usage_inner(input: Input<'_>) -> IResult<Input<'_>, Node<ActorUsage>> {
    let start = input;
    let (input, (visibility_span, visibility)) =
        preceded(ws_and_notes, visibility_prefix).parse(input)?;
    let (input, _) = preceded(ws_and_notes, tag(&b"actor"[..])).parse(input)?;
    // `Identification = ( '<' declaredShortName '>' )? ( declaredName )?` (SysML BNF 42), reached
    // through `ActorUsage : PartUsage = 'actor' Usage`, so both halves are optional and either
    // may be written alone.
    let (input, identity) = crate::parser::lex::identification_before(input, &[b"redefines"])?;
    let short_name = identity.short_name;
    let n = identity.name;
    let (input, leading_redefines) = crate::parser::usage::optional_redefinition(input)?;
    // The typing is optional: `actor environment;` / `actor passenger [0..4];` (OMG spec
    // Annex A; spec42 Gap 46). Identification may also be empty.
    let (input, type_name) = opt(preceded(
        preceded(ws_and_notes, tag(&b":"[..])),
        preceded(ws_and_notes, qualified_reference),
    ))
    .parse(input)?;
    let (input, multiplicity) = opt(multiplicity_node).parse(input)?;
    let (input, trailing_redefines) = if leading_redefines.is_none() {
        crate::parser::usage::optional_redefinition(input)?
    } else {
        (input, None)
    };
    let redefines = leading_redefines.or(trailing_redefines);
    // `ActorUsage : PartUsage = 'actor' Usage`, whose `UsageDeclaration ValuePart?` gives an
    // actor a value: `actor user = UseSystem::user;`.
    let (input, value) = opt(preceded(
        ws_and_notes,
        crate::parser::feature_value::feature_value_part,
    ))
    .parse(input)?;
    let (input, _) = preceded(ws_and_notes, tag(&b";"[..])).parse(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            ActorUsage {
                name: n,
                short_name,
                type_name,
                redefines,
                multiplicity,
                value: value.map(Box::new),
                membership: Membership::actor(visibility, visibility_span),
            },
        ),
    ))
}

pub(crate) fn objective(input: Input<'_>) -> IResult<Input<'_>, Node<Objective>> {
    let start = input;
    let (input, _) = ws_and_notes(input)?;
    let (input, visibility) = opt(alt((
        map(preceded(tag(&b"private"[..]), ws1), |_| Visibility::Private),
        map(preceded(tag(&b"protected"[..]), ws1), |_| {
            Visibility::Protected
        }),
        map(preceded(tag(&b"public"[..]), ws1), |_| Visibility::Public),
    )))
    .parse(input)?;
    let (input, _) = tag(&b"objective"[..]).parse(input)?;
    let (input, requirement) = parse_requirement_usage_payload(input)?;
    let requirement = node_from_to(start, input, requirement);
    Ok((
        input,
        node_from_to(
            start,
            input,
            Objective {
                visibility,
                requirement,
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

    // --- parser work item 4b (continuation): Membership on UseCaseDef/UseCaseUsage ---

    #[test]
    fn use_case_def_visibility_prefix_is_captured_on_membership() {
        let (rest, node) = use_case_def(input("private use case def U1;")).expect("use case def");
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
    fn use_case_def_without_visibility_prefix_has_no_membership_visibility() {
        let (rest, node) = use_case_def(input("use case def U1;")).expect("use case def");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(node.value.membership.visibility, None);
    }

    #[test]
    fn use_case_usage_visibility_prefix_is_captured_on_membership() {
        let (_, node) = use_case_usage(input("public use case u1 : U1;")).expect("use case usage");
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Public)
        );
        assert_eq!(
            node.value.membership.kind,
            crate::ast::MembershipKind::FeatureMembership
        );
    }

    #[test]
    fn use_case_usage_without_visibility_prefix_has_no_membership_visibility() {
        let (_, node) = use_case_usage(input("use case u1 : U1;")).expect("use case usage");
        assert_eq!(node.value.membership.visibility, None);
    }

    // --- parser work item 4b (final sweep): ActorMembership on ActorUsage, confirmed against
    // the BNF's `ActorMember : ActorMembership = MemberPrefix ownedRelatedElement += ActorUsage`.

    #[test]
    fn actor_usage_visibility_prefix_is_captured_on_membership() {
        let (_, node) = actor_usage(input("private actor a1 : A1;")).expect("actor usage");
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Private)
        );
        assert_eq!(
            node.value.membership.kind,
            crate::ast::MembershipKind::ActorMembership
        );
    }

    #[test]
    fn actor_usage_without_visibility_prefix_has_no_membership_visibility() {
        let (_, node) = actor_usage(input("actor a1 : A1;")).expect("actor usage");
        assert_eq!(node.value.membership.visibility, None);
    }

    #[test]
    fn actor_usage_accepts_multiplicity() {
        let src = input("actor passengers : Person[0..4];");
        let (rest, node) = actor_usage(src).expect("actor with multiplicity");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value
                .name
                .map(|n| crate::parser::lex::name_bytes(src, n)),
            Some(&b"passengers"[..])
        );
        let _type_reference = node.value.type_name;
        assert!(node.value.multiplicity.is_some());
    }

    #[test]
    fn failed_return_ref_rolls_back_nested_expression_references() {
        let context = crate::parser::span::ParseContext::new();
        let parsed = return_ref(context.input(b"return ref result [Ghost::value] return"));
        assert!(parsed.is_err());
        assert!(context.finish().is_empty());
    }
}

#[cfg(test)]
mod redefines_field_tests {
    use super::*;

    fn input(text: &str) -> Input<'_> {
        crate::parser::span::test_input(text)
    }

    /// Review comment 4: `UseCaseUsage` had no `redefines` field (same bug class as
    /// `VerificationCaseUsage`, review comment 3), so `header.redefines` -- already parsed by the
    /// shared `use_case_usage_tail`/`parse_feature_usage_header` -- was computed and then dropped.
    /// Covers both call sites that share `use_case_usage_tail`: the plain member-position `use
    /// case` (`use_case_usage`) and the `then use case ...` succession form
    /// (`use_case_usage_in_body`).
    #[test]
    fn use_case_usage_keeps_its_redefines_clause() {
        let (rest, node) = use_case_usage(input("use case uc :>> BaseUC;")).expect("use case uc");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(
            node.value.redefines.is_some(),
            "the :>> redefines clause must not be discarded"
        );
    }

    #[test]
    fn then_use_case_usage_keeps_its_redefines_clause() {
        let (rest, node) =
            use_case_usage_in_body(input("use case uc :>> BaseUC;")).expect("then use case");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert!(
            node.value.redefines.is_some(),
            "the :>> redefines clause must not be discarded"
        );
    }

    /// The full defect the review comment reported: `use case uc :>> BaseUC;` used to re-emit as
    /// `use case uc;`, silently losing the redefinition on a parse/emit round trip. See
    /// `case::redefines_field_tests::verification_case_usage_round_trips_its_redefines_clause`
    /// for the shared BNF grounding (`CaseUsage`, `VerificationCaseUsage` and `UseCaseUsage` all
    /// derive from the same `ConstraintUsageDeclaration` chain, so all three admit `:>>`
    /// identically).
    #[test]
    fn use_case_usage_round_trips_its_redefines_clause() {
        let source = "use case def UC {\n\tuse case uc :>> BaseUC;\n}\n";
        let document = crate::parse(source).expect("parse use case def");
        let emitted = crate::emit_sysml(&document).expect("emit use case def");
        assert!(
            emitted.contains(":>> BaseUC"),
            "redefines clause lost on round trip, emitted:\n{emitted}"
        );
    }

    /// `UseCaseUsage` previously had no `short_name` field at all, so `<'S-01'>` on a `use case`
    /// (legal per the same `Identification` production `requirement`/`part`/`item` already
    /// support it on) fell through to opaque body-element recovery.
    #[test]
    fn use_case_usage_accepts_a_short_name() {
        let src = input("use case <'S-01'> prepareEquipment;");
        let (rest, node) = use_case_usage(src).expect("use case");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value
                .short_name
                .map(|n| crate::parser::lex::name_bytes(src, n)),
            Some(&b"'S-01'"[..])
        );
        assert_eq!(
            node.value
                .name
                .map(|n| crate::parser::lex::name_bytes(src, n)),
            Some(&b"prepareEquipment"[..])
        );
    }

    #[test]
    fn use_case_usage_round_trips_its_short_name() {
        let source = "use case def UC {\n\tuse case <'S-01'> prepareEquipment;\n}\n";
        let document = crate::parse(source).expect("parse use case def");
        let emitted = crate::emit_sysml(&document).expect("emit use case def");
        assert!(
            emitted.contains("<'S-01'>"),
            "short name lost on round trip, emitted:\n{emitted}"
        );
    }
}

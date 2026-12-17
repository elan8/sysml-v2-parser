//! Deserialization-time validation of the facts a serialized document cannot be trusted to carry.
//!
//! A wire document arrives as data, so accepting it is validation rather than reconstruction: every
//! qualified-reference identity has to resolve in the arena that travelled with it, and every AST
//! position that owns exact delimiter provenance has to still agree with the source it claims to
//! index. Both checks run in one pass over the [owning traversal boundary](crate::ast::visit), so a
//! new AST position that carries an identity or a delimiter span is covered the moment the
//! traversal knows about it -- there is no separate list here to keep in step.

use super::visit::{
    walk_comment_annotation, walk_expression, walk_feature_specialization, walk_first_merge_body,
    walk_flow_payload_clause, walk_import_target, walk_in_out_decl, walk_interface_end,
    walk_interface_part, walk_kerml_binding_end_pair, walk_kerml_binding_member,
    walk_metadata_annotation, walk_metadata_body_usage, walk_metadata_keyword_usage,
    walk_occurrence_usage_prefix, walk_satisfy_requirement_usage, walk_single_target_subsetting,
    walk_succession_usage, walk_usage_extension_keyword, walk_view_source_succession, Visitor,
};
use super::*;

fn span_end(span: &Span) -> usize {
    span.offset.saturating_add(span.len)
}

/// A span that belongs to one node rather than merely to the enclosing declaration.
///
/// [`ProvenanceValidator::owned`] checks against the innermost node the traversal is *inside*,
/// which for a node's own fields is its parent. This checks against the node itself, so
/// "the `@` of *this* annotation" is a stronger claim than "somewhere in this part def".
fn sigil_within(span: &Span, node: &Span, role: &str) -> Result<(), String> {
    if span.offset < node.offset || span_end(span) > span_end(node) {
        return Err(format!(
            "{role} at {} lies outside the node that owns it, {}..{}",
            span.offset,
            node.offset,
            span_end(node)
        ));
    }
    Ok(())
}

pub(super) fn validate_ast_provenance(document: &ParsedDocument) -> Result<(), String> {
    let mut validator = ProvenanceValidator {
        document,
        error: None,
        owners: Vec::new(),
    };
    validator.visit_root_namespace(&document.root);
    match validator.error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

struct ProvenanceValidator<'a> {
    document: &'a ParsedDocument,
    /// The first failure wins; later checks are skipped so validation reports one stable reason.
    error: Option<String>,
    /// Spans of the nodes currently being walked, outermost first. A body's delimiters have to
    /// sit inside the declaration that owns them, and only the traversal knows which that is.
    owners: Vec<Span>,
}

/// Skips ASCII whitespace, line comments (`//...\n`), and block comments/notes (`/*...*/`,
/// `//*...*/`). Returns `None` if an unclosed block comment is encountered.
fn strip_leading_trivia(mut bytes: &[u8]) -> Option<&[u8]> {
    loop {
        while let Some((&b, rest)) = bytes.split_first() {
            if b.is_ascii_whitespace() {
                bytes = rest;
            } else {
                break;
            }
        }
        if let Some(rest) = bytes.strip_prefix(b"//*") {
            let end = rest.windows(2).position(|w| w == b"*/")?;
            bytes = &rest[end + 2..];
            continue;
        }
        if let Some(rest) = bytes.strip_prefix(b"/*") {
            let end = rest.windows(2).position(|w| w == b"*/")?;
            bytes = &rest[end + 2..];
            continue;
        }
        if let Some(rest) = bytes.strip_prefix(b"//") {
            if let Some(nl) = rest.iter().position(|&b| b == b'\n') {
                bytes = &rest[nl + 1..];
            } else {
                bytes = b"";
            }
            continue;
        }
        return Some(bytes);
    }
}

/// Checks that `between` consists of optional trivia, the exact `operator` (`"@"` or `"@@"`),
/// and optional trivia. When `require_leading_operator` is true (operand-less `@M`), no leading
/// trivia is allowed before the operator.
fn slice_is_operator_between(
    between: &str,
    operator: &str,
    require_leading_operator: bool,
) -> bool {
    let bytes = between.as_bytes();
    let after_leading = if require_leading_operator {
        bytes
    } else {
        let Some(rest) = strip_leading_trivia(bytes) else {
            return false;
        };
        rest
    };
    let Some(after_op) = after_leading.strip_prefix(operator.as_bytes()) else {
        return false;
    };
    if operator == "@" && after_op.starts_with(b"@") {
        return false;
    }
    strip_leading_trivia(after_op).is_some_and(|rest| rest.is_empty())
}

impl ProvenanceValidator<'_> {
    fn check(&mut self, result: Result<(), String>) {
        if self.error.is_none() {
            self.error = result.err();
        }
    }

    /// A delimiter must lie within the declaration that owns it, which is the innermost node the
    /// traversal is inside.
    fn owned(&self, span: &Span, role: &str) -> Result<(), String> {
        let Some(owner) = self.owners.last() else {
            return Ok(());
        };
        if span.offset < owner.offset || span_end(span) > span_end(owner) {
            return Err(format!(
                "{role} at {} lies outside the declaration that owns it, {}..{}",
                span.offset,
                owner.offset,
                span_end(owner)
            ));
        }
        Ok(())
    }

    /// `typed by` is two keywords with authored whitespace between them, so its span cannot be
    /// compared byte-for-byte against a fixed spelling the way a single-token delimiter can.
    fn declaration_separator(&self, span: &Span, token: &str, role: &str) -> Result<(), String> {
        let Some(text) = self.document.source.slice(span) else {
            return Err(format!(
                "{role} span at offset {} is not a valid slice of the document source",
                span.offset
            ));
        };
        let normalized: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if normalized == token {
            Ok(())
        } else {
            Err(format!("{role} span covers {text:?} rather than {token:?}"))
        }
    }

    /// A delimiter span must lie inside the source, land on character boundaries, and contain
    /// exactly the token it claims.
    fn delimiter(&self, span: &Span, token: &str, role: &str) -> Result<(), String> {
        match self.document.source.slice(span) {
            Some(text) if text == token => Ok(()),
            Some(text) => Err(format!("{role} span covers {text:?} rather than {token:?}")),
            None => Err(format!(
                "{role} span at offset {} is not a valid slice of the document source",
                span.offset
            )),
        }
    }

    /// A classification operand or test target (`x @@ M`, `x @ T`, `@T`) is a `QualifiedName`
    /// (BNF 979-1001). The reference must resolve, lie inside the expression that owns it, use only
    /// `::` separators, and leave no unquoted segment that is reserved in the document's language.
    /// The parser enforces the same rules, so a serialized document that breaks them is rejected.
    fn classification_target(
        &self,
        reference: &QualifiedReferenceId,
        owner: &Span,
        role: &str,
    ) -> Result<(), String> {
        let Some(view) = self
            .document
            .qualified_references
            .get(&self.document.source, *reference)
        else {
            return Err(format!(
                "{role} does not resolve in the serialized reference arena"
            ));
        };
        sigil_within(&view.metadata.span, owner, role)?;
        if view.segments.iter().any(|segment| {
            segment.separator_before == Some(qualified_reference::ReferenceSeparator::Dot)
        }) {
            return Err(format!(
                "{role} is a dotted feature chain, not a QualifiedName"
            ));
        }
        for index in 0..view.segments.len() {
            let Some(authored) = view.segment_authored_text(index) else {
                return Err(format!(
                    "{role} segment {index} is not a valid source slice"
                ));
            };
            if !authored.starts_with('\'') && self.document.name_language.is_reserved(authored) {
                return Err(format!(
                    "{role} has an unquoted reserved segment {authored:?}"
                ));
            }
        }
        Ok(())
    }

    /// The span of a recorded reference, for ordering checks.
    fn reference_span(&self, reference: &QualifiedReferenceId) -> Option<Span> {
        self.document
            .qualified_references
            .get(&self.document.source, *reference)
            .map(|view| view.metadata.span)
    }

    /// In `operand @ target`, `@target`, and `operand @@ target`, the operand (if present) starts
    /// the test, the target ends the test, and the source between them contains only the exact
    /// operator token surrounded by legal trivia.
    fn test_order(
        &self,
        operand: Option<&Span>,
        target: &QualifiedReferenceId,
        owner: &Span,
        operator: &str,
        role: &str,
    ) -> Result<(), String> {
        let Some(target_span) = self.reference_span(target) else {
            return Err(format!(
                "{role} target does not resolve in the serialized reference arena"
            ));
        };
        let owner_end = owner.offset.saturating_add(owner.len);
        if target_span.offset.saturating_add(target_span.len) != owner_end {
            return Err(format!("{role} target does not end the test"));
        }
        let (between_start, require_leading_operator) = if let Some(operand) = operand {
            let operand_end = operand.offset.saturating_add(operand.len);
            if operand.offset != owner.offset || operand_end > target_span.offset {
                return Err(format!("{role} operand is not before the target"));
            }
            (operand_end, false)
        } else {
            if owner.offset > target_span.offset {
                return Err(format!("{role} target starts before the test"));
            }
            (owner.offset, true)
        };
        let Some(between) = self
            .document
            .source
            .as_str()
            .get(between_start..target_span.offset)
        else {
            return Err(format!("{role} operator span is out of bounds"));
        };
        if !slice_is_operator_between(between, operator, require_leading_operator) {
            return Err(format!(
                "{role} source between operand and target is not {operator:?}"
            ));
        }
        Ok(())
    }

    /// A position recorded as end of input must be the zero-width span at the end of the source.
    fn end_of_input(&self, span: &Span, role: &str) -> Result<(), String> {
        let end = self.document.source.len();
        if span.len == 0 && span.offset == end {
            Ok(())
        } else {
            Err(format!(
                "{role} at offset {} (length {}) is not the end of the source at {end}",
                span.offset, span.len
            ))
        }
    }
}

impl Visitor for ProvenanceValidator<'_> {
    fn visit_expression(&mut self, node: &Node<Expression>) {
        if self.error.is_none() {
            match &node.value {
                Expression::MetaClassification { operand, metaclass } => {
                    self.check(self.classification_target(
                        operand,
                        &node.span,
                        "metaclassification operand",
                    ));
                    self.check(self.classification_target(
                        metaclass,
                        &node.span,
                        "metaclassification target",
                    ));
                    let operand_span = self.reference_span(operand);
                    self.check(self.test_order(
                        operand_span.as_ref(),
                        metaclass,
                        &node.span,
                        "@@",
                        "metaclassification",
                    ));
                }
                Expression::TypeCheck {
                    kind,
                    operand,
                    type_name,
                } => match kind {
                    TypeCheckKind::At => {
                        self.check(self.classification_target(
                            type_name,
                            &node.span,
                            "classification target",
                        ));
                        let operand_span = operand.as_ref().map(|operand| operand.span);
                        self.check(self.test_order(
                            operand_span.as_ref(),
                            type_name,
                            &node.span,
                            "@",
                            "classification",
                        ));
                    }
                    // Legacy `istype`, `hastype`, and `as` keep permissive targets (documented gap).
                    TypeCheckKind::Istype | TypeCheckKind::Hastype | TypeCheckKind::As => {}
                },
                // Other expression variants have no classification-target provenance constraints.
                Expression::LiteralInteger(_)
                | Expression::LiteralReal(_)
                | Expression::LiteralString(_)
                | Expression::LiteralBoolean(_)
                | Expression::LiteralInfinity
                | Expression::FeatureRef(_)
                | Expression::MemberAccess { .. }
                | Expression::Index { .. }
                | Expression::Bracket { .. }
                | Expression::BinaryOp { .. }
                | Expression::UnaryOp { .. }
                | Expression::Invocation { .. }
                | Expression::MetaCast { .. }
                | Expression::Select { .. }
                | Expression::Collect { .. }
                | Expression::Null
                | Expression::Sequence { .. }
                | Expression::Constructor { .. }
                | Expression::FeatureChainRef(_)
                | Expression::CollectionOp { .. }
                | Expression::MetadataAccess(_)
                | Expression::Conditional { .. }
                | Expression::Extent { .. }
                | Expression::BodyExpr(_) => {}
            }
        }
        walk_expression(self, node);
    }

    fn visit_declaration_name(&mut self, name: &DeclarationName) {
        let span = name.span();
        if span.len == 0 || !self.document.source.validates_span(span) {
            self.check(Err(
                "declaration name requires a nonempty valid source span".to_owned(),
            ));
            return;
        }
        self.check(self.owned(span, "declaration name"));
        if let Some(authored) = self.document.source.slice(span) {
            let reserved = self.document.name_language.is_reserved(authored);
            let agrees = match name.state() {
                DeclarationNameState::Parsed => !reserved,
                DeclarationNameState::ReservedKeyword => reserved,
            };
            if !agrees {
                self.check(Err(
                    "declaration name state disagrees with the document name language".to_owned(),
                ));
            }
        }
    }

    fn visit_import(&mut self, node: &Node<Import>) {
        let (span, keyword, role) = match &node.value.visibility {
            ImportVisibility::Authored { visibility, span } => {
                let keyword = match visibility {
                    Visibility::Private => "private",
                    Visibility::Protected => "protected",
                    Visibility::Public => "public",
                };
                (span, keyword, "import visibility")
            }
            ImportVisibility::Missing {
                import_keyword_span,
            } => (import_keyword_span, "import", "import keyword"),
        };
        if !self.document.source.validates_span(span) {
            self.check(Err(format!("{role} is not a valid source span")));
        }
        self.check(self.delimiter(span, keyword, role));
        self.check(sigil_within(span, &node.span, role));
        super::visit::walk_import(self, node);
    }
    fn visit_parse_error_node_value(&mut self, error: &ParseErrorNode) {
        if let Some(span) = &error.diagnostic_span {
            if !self.document.source.validates_span(span) || span.len == 0 {
                self.check(Err(
                    "recovery diagnostic span is not a nonempty source span".to_owned(),
                ));
            }
            self.check(self.owned(span, "recovery diagnostic"));
        }
        super::visit::walk_parse_error_node_value(self, error);
    }

    fn visit_succession_usage(&mut self, node: &Node<SuccessionUsage>) {
        if let Some(span) = &node.value.succession_keyword_span {
            self.check(self.delimiter(span, "succession", "succession usage keyword"));
            if self.error.is_none() {
                self.check(sigil_within(span, &node.span, "succession usage keyword"));
            }
        }
        if self.error.is_none() {
            walk_succession_usage(self, node);
        }
    }

    fn visit_kerml_binding_member(&mut self, node: &Node<KermlBindingMember>) {
        if self.error.is_some() {
            return;
        }
        if let Some(all_span) = &node.value.all_span {
            self.check(self.delimiter(all_span, "all", "binding connector `all` keyword"));
            self.check(sigil_within(
                all_span,
                &node.span,
                "binding connector `all` keyword",
            ));
            if node.value.name.is_some() || node.value.multiplicity.is_some() {
                self.error = Some(
                    "binding connector `all` alternative also contains a declared feature head"
                        .to_owned(),
                );
                return;
            }
        }
        if node.value.multiplicity.is_some() && node.value.name.is_none() {
            self.error =
                Some("binding connector declaration multiplicity has no declared name".to_owned());
            return;
        }
        if node.value.name.is_some()
            && node
                .value
                .inline_ends
                .as_ref()
                .is_some_and(|pair| pair.value.of_span.is_none())
        {
            self.error =
                Some("declared binding connector inline ends have no `of` introducer".to_owned());
            return;
        }
        walk_kerml_binding_member(self, node);
    }

    fn visit_kerml_binding_end_pair(&mut self, node: &Node<KermlBindingEndPair>) {
        if self.error.is_some() {
            return;
        }
        if let Some(of_span) = &node.value.of_span {
            self.check(self.delimiter(of_span, "of", "binding connector `of` introducer"));
            self.check(sigil_within(
                of_span,
                &node.span,
                "binding connector `of` introducer",
            ));
        }
        self.check(self.delimiter(
            &node.value.equals_span,
            "=",
            "binding connector equals delimiter",
        ));
        self.check(sigil_within(
            &node.value.equals_span,
            &node.span,
            "binding connector equals delimiter",
        ));
        walk_kerml_binding_end_pair(self, node);
    }

    fn visit_feature_specialization(&mut self, node: &FeatureSpecialization) {
        if self.error.is_some() {
            return;
        }
        let relationship = match node {
            FeatureSpecialization::Typing(_)
            | FeatureSpecialization::ReferenceSubsetting(_)
            | FeatureSpecialization::CrossSubsetting(_) => None,
            FeatureSpecialization::Subsetting { relationship, .. } => {
                Some((relationship, SubsettingKind::Subsets, "subsetting"))
            }
            FeatureSpecialization::Redefinition(relationship) => {
                Some((relationship, SubsettingKind::Redefines, "redefinition"))
            }
        };
        if let Some((relationship, expected, role)) = relationship {
            if relationship.value.kind != expected {
                self.error = Some(format!(
                    "feature specialization {role} contains {:?} relationship",
                    relationship.value.kind
                ));
                return;
            }
        }
        walk_feature_specialization(self, node);
    }

    fn visit_single_target_subsetting(&mut self, node: &Node<SingleTargetSubsetting>) {
        if self.error.is_some() {
            return;
        }
        if node.span.len == 0 || !self.document.source.validates_span(&node.span) {
            self.check(Err(
                "reference or cross subsetting requires a nonempty valid source span".to_owned(),
            ));
            return;
        }
        self.check(self.owned(&node.span, "reference or cross subsetting"));
        if let Some(target) = self.document.qualified_reference(node.value.target) {
            self.check(sigil_within(
                &target.metadata.span,
                &node.span,
                "reference or cross subsetting target",
            ));
        }
        walk_single_target_subsetting(self, node);
    }

    fn visit_view_source_succession(&mut self, node: &ViewSourceSuccession) {
        if !is_view_occurrence_usage(&node.usage().value) {
            self.check(Err(
                "view source succession requires an occurrence usage".to_owned()
            ));
            return;
        }
        self.check(self.delimiter(&node.then_span, "then", "view source succession keyword"));
        self.check(self.owned(&node.then_span, "view source succession keyword"));
        walk_view_source_succession(self, node);
    }

    fn visit_flow_payload_clause(&mut self, node: &Node<FlowPayloadClause>) {
        if self.error.is_some() {
            return;
        }
        self.check(self.delimiter(
            &node.value.of_span,
            "of",
            "flow payload clause `of` keyword",
        ));
        if self.error.is_none() {
            self.check(sigil_within(
                &node.value.of_span,
                &node.span,
                "flow payload clause `of` keyword",
            ));
        }
        walk_flow_payload_clause(self, node);
    }

    fn visit_in_out_decl(&mut self, node: &Node<InOutDecl>) {
        if self.error.is_some() {
            return;
        }
        if let Some(kind) = &node.value.kind {
            let (token, role) = match kind.value {
                InOutDeclKind::Action => ("action", "directed parameter `action` keyword"),
            };
            self.check(self.delimiter(&kind.span, token, role));
            if self.error.is_none() {
                self.check(sigil_within(&kind.span, &node.span, role));
            }
        }
        walk_in_out_decl(self, node);
    }

    /// An identity is meaningful only against the arena it was serialized with.
    fn visit_qualified_reference(&mut self, reference: &QualifiedReferenceId) {
        if self.error.is_some() {
            return;
        }
        if !self.document.qualified_references.contains(*reference) {
            self.error = Some(
                qualified_reference::QualifiedReferenceValidationError::DanglingReference {
                    id: *reference,
                }
                .to_string(),
            );
        }
    }

    fn visit_interface_part(&mut self, node: &Node<InterfacePart>) {
        if self.error.is_some() {
            return;
        }
        match &node.value {
            InterfacePart::Binary { to_span, .. } => {
                self.check(self.delimiter(to_span, "to", "interface-part to keyword"));
            }
            InterfacePart::Nary {
                open_span,
                ends,
                close_span,
            } => {
                self.check(self.delimiter(open_span, "(", "interface-part open parenthesis"));
                self.check(self.delimiter(close_span, ")", "interface-part close parenthesis"));
                for member in ends.iter().skip(1) {
                    if let Some(comma_span) = &member.comma_span {
                        self.check(self.delimiter(comma_span, ",", "interface-part comma"));
                    } else {
                        self.error =
                            Some("non-first interface endpoint has no comma span".to_owned());
                        return;
                    }
                }
            }
        }
        walk_interface_part(self, node);
    }

    fn visit_interface_end(&mut self, node: &Node<InterfaceEnd>) {
        if self.error.is_some() {
            return;
        }
        if let InterfaceEndTarget::Named { name, operator, .. } = &node.value.target {
            self.check(sigil_within(&name.span, &node.span, "interface end name"));
            let (span, token) = match operator {
                InterfaceEndReferenceOperator::Symbol { span } => (span, "::>"),
                InterfaceEndReferenceOperator::Keyword { span } => (span, "references"),
            };
            self.check(self.delimiter(span, token, "interface end reference operator"));
        }
        walk_interface_end(self, node);
    }

    fn enter_node(&mut self, span: &Span) {
        self.owners.push(*span);
    }

    fn leave_node(&mut self, _span: &Span) {
        self.owners.pop();
    }

    /// A brace body claims two delimiter tokens, and claiming them is not enough: a wire document
    /// could point both at any other `{ ... }` pair and still spell them correctly. The pair has
    /// to be the one belonging to this body -- inside the declaration that owns it, in order, and
    /// wrapped around its own members.
    ///
    /// A body that ran to end of input has no `}` to claim; its zero-width close must sit exactly
    /// at the end of the source, so a wire document cannot use it to hide an unclosed body
    /// anywhere else.
    fn visit_body_braces<E>(&mut self, open: &Span, elements: &[Node<E>], close: &BodyClose) {
        if self.error.is_some() {
            return;
        }
        self.check(self.delimiter(open, "{", "body open brace"));
        self.check(self.owned(open, "body open brace"));
        let close = match close {
            BodyClose::Authored { span } => {
                self.check(self.delimiter(span, "}", "body close brace"));
                self.check(self.owned(span, "body close brace"));
                span
            }
            BodyClose::MissingAtEndOfInput { at } => {
                self.check(self.end_of_input(at, "unterminated body close"));
                at
            }
        };
        if self.error.is_some() {
            return;
        }
        if span_end(open) > close.offset {
            self.error = Some(format!(
                "body open brace at {} does not precede its close brace at {}",
                open.offset, close.offset
            ));
            return;
        }
        for element in elements {
            if element.span.offset < span_end(open) || span_end(&element.span) > close.offset {
                self.error = Some(format!(
                    "body member at {} lies outside its own delimiters {}..{}",
                    element.span.offset,
                    open.offset,
                    span_end(close)
                ));
                return;
            }
        }
    }

    /// The semicolon form claims one token; the same reasoning applies.
    fn visit_body_semicolon(&mut self, semicolon: &Span) {
        if self.error.is_some() {
            return;
        }
        self.check(self.delimiter(semicolon, ";", "body semicolon"));
        self.check(self.owned(semicolon, "body semicolon"));
    }

    /// Import targets own ordered separator, wildcard, and recursion spans that must still line up
    /// with the source text and with the reference they name.
    fn visit_import_target(&mut self, target: &ImportTarget) {
        if self.error.is_some() {
            return;
        }
        let result = target
            .validate_provenance(&self.document.source, &self.document.qualified_references)
            .map_err(|error| error.to_string());
        self.check(result);
        walk_import_target(self, target);
    }

    /// A comment's keyword span is a delimiter in everything but name. `comment` is optional in
    /// the production, and its presence is the only thing separating a member from a bare block
    /// comment, which reparses as trivia and disappears -- so emission reads this span and a wire
    /// document that points it at other text silently changes what the document says. It is
    /// checked against its own node rather than the enclosing declaration, which is what makes
    /// "the keyword of *this* comment" a stronger claim than "somewhere in this part def".
    fn visit_comment_annotation(&mut self, node: &Node<CommentAnnotation>) {
        if self.error.is_some() {
            return;
        }
        if let Some(keyword) = &node.value.keyword_span {
            self.check(self.delimiter(keyword, "comment", "comment keyword"));
            if self.error.is_none()
                && (keyword.offset < node.span.offset || span_end(keyword) > span_end(&node.span))
            {
                self.error = Some(format!(
                    "comment keyword at {} lies outside the comment that owns it, {}..{}",
                    keyword.offset,
                    node.span.offset,
                    span_end(&node.span)
                ));
                return;
            }
        }
        walk_comment_annotation(self, node);
    }

    /// The `#` sigil is syntax, not part of the reference behind it. Emission writes the sigil
    /// from this span, so a wire document that points it at other text -- or at a `#` belonging
    /// to a different member -- would change what the document says while every reference in it
    /// still resolved.
    fn visit_metadata_keyword_usage(&mut self, node: &Node<MetadataKeywordUsage>) {
        if self.error.is_some() {
            return;
        }
        self.check(self.delimiter(&node.value.hash_span, "#", "metadata keyword sigil"));
        if self.error.is_none() {
            self.check(sigil_within(
                &node.value.hash_span,
                &node.span,
                "metadata keyword sigil",
            ));
        }
        walk_metadata_keyword_usage(self, node);
    }

    /// The authored introducer and the two halves of `MetadataFeatureDeclaration`.
    ///
    /// `( ':' | 'typed' 'by' )` is an authored choice emission reproduces, so its span has to
    /// spell the keyword the variant claims; and the `OwnedFeatureTyping` span has to sit inside
    /// the annotation that owns it rather than pointing at an unrelated name elsewhere.
    fn visit_metadata_annotation(&mut self, node: &Node<MetadataAnnotation>) {
        if self.error.is_some() {
            return;
        }
        let (introducer_span, token) = match &node.value.introducer {
            crate::ast::MetadataFeatureIntroducer::At { span } => (span, "@"),
            crate::ast::MetadataFeatureIntroducer::Metadata { span } => (span, "metadata"),
        };
        self.check(self.delimiter(introducer_span, token, "metadata feature introducer"));
        if self.error.is_none() {
            self.check(sigil_within(
                introducer_span,
                &node.span,
                "metadata feature introducer",
            ));
        }
        if self.error.is_none() {
            self.check(sigil_within(
                &node.value.type_span,
                &node.span,
                "metadata annotation typing",
            ));
        }
        if let Some(declared) = &node.value.declared_name {
            if self.error.is_none() {
                let token = match declared.value.typed_by {
                    MetadataTypedBy::Colon => ":",
                    MetadataTypedBy::TypedBy => "typed by",
                };
                self.check(self.declaration_separator(
                    &declared.value.typed_by_span,
                    token,
                    "metadata declaration separator",
                ));
            }
        }
        walk_metadata_annotation(self, node);
    }

    fn visit_metadata_body_usage(&mut self, node: &Node<MetadataBodyUsage>) {
        if self.error.is_some() {
            return;
        }
        if let Some(span) = &node.value.ref_span {
            self.check(self.delimiter(span, "ref", "metadata body reference keyword"));
        }
        if let Some(operator) = &node.value.operator {
            let (span, token) = match operator {
                MetadataBodyRedefinitionOperator::ColonGreaterGreater { span } => (span, ":>>"),
                MetadataBodyRedefinitionOperator::Redefines { span } => (span, "redefines"),
            };
            self.check(self.delimiter(span, token, "metadata body redefinition operator"));
        }
        walk_metadata_body_usage(self, node);
    }

    /// `SatisfyRequirementUsage` records every keyword whose presence is a grammatical choice.
    ///
    /// `assert`, `not`, `by`, and the `requirement` keyword that selects the inline-declaration
    /// alternative are all written back from these spans, so a wire document that points one of
    /// them at other text -- or at a keyword belonging to a different member -- would change what
    /// the document says while every reference in it still resolved. `satisfy` itself is checked
    /// too: it is the token the whole usage is anchored on.
    ///
    /// The alternative/field consistency the enum cannot express is checked here as well: the
    /// declaration alternative may not carry a `by` subject identity in place of its declared
    /// name, and the ordering of the keywords has to match the production.
    fn visit_satisfy_requirement_usage(&mut self, node: &Node<SatisfyRequirementUsage>) {
        if self.error.is_some() {
            return;
        }
        let usage = &node.value;
        for (span, token, role) in [
            (
                usage.assert_span.as_ref(),
                "assert",
                "satisfy assert keyword",
            ),
            (usage.not_span.as_ref(), "not", "satisfy negation keyword"),
            (Some(&usage.satisfy_span), "satisfy", "satisfy keyword"),
        ] {
            let Some(span) = span else { continue };
            if self.error.is_none() {
                self.check(self.delimiter(span, token, role));
            }
            if self.error.is_none() {
                self.check(sigil_within(span, &node.span, role));
            }
        }
        if self.error.is_none() {
            // `OccurrenceUsagePrefix 'assert' ( isNegated ?= 'not' ) 'satisfy'` fixes the order,
            // so a document that reorders the prefixes is not a document this parser produced.
            let mut previous = node.span.offset;
            for (span, role) in [
                (usage.assert_span.as_ref(), "satisfy assert keyword"),
                (usage.not_span.as_ref(), "satisfy negation keyword"),
                (Some(&usage.satisfy_span), "satisfy keyword"),
            ] {
                let Some(span) = span else { continue };
                if span.offset < previous {
                    self.error = Some(format!(
                        "{role} at {} does not follow the prefix before it at {previous}",
                        span.offset
                    ));
                    return;
                }
                previous = span_end(span);
            }
        }
        if self.error.is_none() {
            if let SatisfiedRequirement::Declaration(declaration) = &usage.requirement {
                self.check(self.delimiter(
                    &declaration.value.keyword_span,
                    "requirement",
                    "satisfy requirement keyword",
                ));
                if self.error.is_none() {
                    self.check(sigil_within(
                        &declaration.value.keyword_span,
                        &declaration.span,
                        "satisfy requirement keyword",
                    ));
                }
            }
        }
        if self.error.is_none() {
            if let Some(subject) = &usage.subject {
                self.check(self.delimiter(&subject.value.by_span, "by", "satisfy by keyword"));
                if self.error.is_none() {
                    self.check(sigil_within(
                        &subject.value.by_span,
                        &subject.span,
                        "satisfy by keyword",
                    ));
                }
                if self.error.is_none() && subject.span.offset < span_end(&usage.satisfy_span) {
                    self.error = Some(format!(
                        "satisfy by clause at {} precedes the satisfy keyword at {}",
                        subject.span.offset, usage.satisfy_span.offset
                    ));
                    return;
                }
            }
        }
        walk_satisfy_requirement_usage(self, node);
    }

    /// `OccurrenceUsagePrefix` records one span per authored keyword, and the production fixes
    /// their order.
    ///
    /// Every component is written back from its own span, so a wire document that points one at
    /// other text -- or reorders two of them -- would change what the document says while every
    /// reference in it still resolved. The type already makes the three mutually exclusive slots
    /// (`in`/`out`/`inout`, `abstract`/`variation`, `snapshot`/`timeslice`) unrepresentable in
    /// combination; what a type cannot express, and this checks, is that each span covers the
    /// keyword its slot claims, that each lies inside the declaration that owns it, and that the
    /// authored order is
    /// `[direction] [derived] [abstract|variation] [constant] [ref] [individual] [portion] ('#' Ref)*`.
    fn visit_occurrence_usage_prefix(&mut self, prefix: &OccurrenceUsagePrefix) {
        if self.error.is_some() {
            return;
        }
        // In production order, so the same slice drives both the token check and the ordering
        // check below and the two cannot disagree about what the order is. The head is a choice:
        // `end` (then its cross feature) or the basic slots, never both.
        let mut slots: Vec<(&Span, &str, &str)> = Vec::new();
        match &prefix.head {
            OccurrenceUsagePrefixHead::End(end) => {
                slots.push((&end.end_span, "end", "occurrence prefix `end` keyword"));
                if let Some(cross) = &end.cross {
                    slots.push((&cross.span, "", "owned cross feature"));
                }
            }
            OccurrenceUsagePrefixHead::Basic {
                basic,
                individual_span,
                portion,
            } => {
                let ref_prefix = &basic.ref_prefix;
                if let Some(direction) = ref_prefix.direction.as_ref() {
                    slots.push((
                        &direction.span,
                        match direction.value {
                            InOut::In => "in",
                            InOut::Out => "out",
                            InOut::InOut => "inout",
                        },
                        "usage prefix direction keyword",
                    ));
                }
                if let Some(span) = ref_prefix.derived_span.as_ref() {
                    slots.push((span, "derived", "usage prefix `derived` keyword"));
                }
                if let Some(variance) = ref_prefix.variance.as_ref() {
                    slots.push((
                        &variance.span,
                        match variance.value {
                            DefinitionPrefix::Abstract => "abstract",
                            DefinitionPrefix::Variation => "variation",
                        },
                        "usage prefix variance keyword",
                    ));
                }
                if let Some(span) = ref_prefix.constant_span.as_ref() {
                    slots.push((span, "constant", "usage prefix `constant` keyword"));
                }
                if let Some(span) = basic.reference_span.as_ref() {
                    slots.push((span, "ref", "usage prefix `ref` keyword"));
                }
                if let Some(span) = individual_span.as_ref() {
                    slots.push((span, "individual", "occurrence prefix `individual` keyword"));
                }
                if let Some(portion) = portion.as_ref() {
                    slots.push((
                        &portion.span,
                        match portion.value {
                            OccurrencePortionKind::Snapshot => "snapshot",
                            OccurrencePortionKind::Timeslice => "timeslice",
                        },
                        "occurrence prefix portion keyword",
                    ));
                }
            }
        }
        for (span, token, role) in &slots {
            // A cross feature is a declaration, not a keyword: it is checked for ownership and
            // order here and for its own tokens when walked below.
            if !token.is_empty() && self.error.is_none() {
                self.check(self.delimiter(span, token, role));
            }
            if self.error.is_none() {
                self.check(self.owned(span, role));
            }
        }
        if self.error.is_none() {
            let mut previous: Option<(usize, &str)> = None;
            let ordered = slots.iter().map(|(span, _, role)| (*span, *role)).chain(
                prefix
                    .extension_keywords
                    .iter()
                    .map(|keyword| (&keyword.value.hash_span, "usage extension keyword")),
            );
            for (span, role) in ordered {
                if let Some((end, before)) = previous {
                    if span.offset < end {
                        self.error = Some(format!(
                            "{role} at {} does not follow the {before} before it, which ends at {end}",
                            span.offset
                        ));
                        return;
                    }
                }
                previous = Some((span_end(span), role));
            }
        }
        walk_occurrence_usage_prefix(self, prefix);
    }

    /// The `#` of a `UsageExtensionKeyword` is syntax, not part of the reference behind it.
    fn visit_usage_extension_keyword(&mut self, node: &Node<UsageExtensionKeyword>) {
        if self.error.is_some() {
            return;
        }
        self.check(self.delimiter(&node.value.hash_span, "#", "usage extension keyword sigil"));
        if self.error.is_none() {
            self.check(sigil_within(
                &node.value.hash_span,
                &node.span,
                "usage extension keyword sigil",
            ));
        }
        walk_usage_extension_keyword(self, node);
    }

    /// A `first`/`merge`/`decide`/`join`/`fork` body carries stricter rules than the delimiter
    /// checks `visit_body_braces` applies to every body; see
    /// [`validate_first_merge_body_provenance`].
    fn visit_first_merge_body(&mut self, node: &FirstMergeBody) {
        if self.error.is_some() {
            return;
        }
        let result =
            crate::ast::behavior::validate_first_merge_body_provenance(node, &self.document.source);
        self.check(result);
        walk_first_merge_body(self, node);
    }
}

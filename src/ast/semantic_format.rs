//! Semantic S-expression formatting for parsed documents.
//!
//! This module owns the projection policy used by semantic AST snapshots. Keeping the traversal
//! beside the AST makes changes to AST enums fail at compile time: every enum match below is
//! exhaustive and intentionally contains no catch-all arm.
//! The projection is a review/debugging format, not a versioned serialization format.

use std::collections::HashMap;
use std::io;
use std::io::Write as _;

use super::{
    ActionDefBodyElement, Argument, BodyClose, CaseReturnFeatureKind, CollectionOperator,
    ConnectionDefBody, ConnectionDefBodyElement, DeclarationName, EndDeclIntroducer, EndIdentity,
    Expression, FeatureValue, FeatureValueKind, FirstMergeBody, FirstMergeBodyElement, ImportShape,
    ImportSuffixSpans, ImportTarget, InOut, InterfaceDefBody, InterfaceDefBodyElement, Node,
    PackageBody, PackageBodyElement, ParsedDocument, PartDefBody, PartDefBodyElement, PerformBody,
    PerformBodyElement, PortDefBody, PortDefBodyElement, QualifiedReferenceId, ReferenceSeparator,
    RequirementDefBody, RequirementDefBodyElement, RootElement, Span, StateDefBody,
    StateDefBodyElement, StringLiteral, SubsettingKind, SubsettingRelationship, TypeCheckKind,
    TypingKind, TypingRelationship, UseCaseDefBody, UseCaseDefBodyElement, ViewBody,
    ViewBodyElement, Visibility,
};

/// Stream a semantic AST projection to an [`io::Write`] sink.
///
/// The projection is intentionally about language-level roles rather than Rust field paths. A
/// caller can write directly to a file or use a `Vec<u8>`/`Cursor<Vec<u8>>` memory destination.
/// Qualified references are assigned document-local `rN` labels in semantic traversal order and
/// described structurally by scope, ordered tokens, decoded names, separators, and spans.
pub trait WriteSemanticAst {
    /// Write the canonical semantic S-expression.
    ///
    /// Returns an I/O error if the destination rejects a write or if the AST contains a dangling
    /// qualified-reference identity.
    fn write_semantic_ast<W: io::Write + ?Sized>(&self, writer: &mut W) -> io::Result<()>;
}

impl WriteSemanticAst for ParsedDocument {
    fn write_semantic_ast<W: io::Write + ?Sized>(&self, writer: &mut W) -> io::Result<()> {
        self.write_semantic_ast_with_span_policy(writer, true)
    }
}

impl ParsedDocument {
    /// Write the exhaustive semantic projection with source coordinates normalized away.
    ///
    /// This is the cross-document comparison boundary for equivalent parses of different source
    /// text. Reference IDs are resolved through each document's arena, so callers never compare
    /// document-local IDs.
    pub fn write_semantic_ast_for_comparison<W: io::Write + ?Sized>(
        &self,
        writer: &mut W,
    ) -> io::Result<()> {
        self.write_semantic_ast_with_span_policy(writer, false)
    }

    fn write_semantic_ast_with_span_policy<W: io::Write + ?Sized>(
        &self,
        writer: &mut W,
        include_source_spans: bool,
    ) -> io::Result<()> {
        let mut output = SemanticOutput {
            writer,
            include_source_spans,
        };
        // References precede the root in the wire view. Discover their stable semantic order with
        // the same streaming traversal, using a sink rather than allocating an intermediate tree.
        let mut labels = ReferenceLabels::default();
        {
            let mut sink = Sink;
            let mut sink_output = SemanticOutput {
                writer: &mut sink,
                include_source_spans,
            };
            SemanticWriter::new(self, &mut sink_output, &mut labels).write_root()?;
        }

        output.write_str("(parsed-document\n  (name-language ")?;
        output.write_str(match self.name_language {
            super::NameLanguage::Sysml => "sysml",
            super::NameLanguage::Kerml => "kerml",
        })?;
        output.write_str(")\n  (references")?;
        for (index, id) in labels.in_order.iter().copied().enumerate() {
            write_reference_definition(self, &mut output, index, id)?;
        }
        output.write_str("\n  )\n  ")?;
        SemanticWriter::new(self, &mut output, &mut labels).write_root()?;
        output.write_str("\n)")
    }
}

struct SemanticOutput<'writer, W: io::Write + ?Sized> {
    writer: &'writer mut W,
    include_source_spans: bool,
}

impl<W: io::Write + ?Sized> io::Write for SemanticOutput<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writer.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }

    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.writer.write_all(bytes)
    }
}

struct Sink;

impl io::Write for Sink {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

trait WriteText: io::Write {
    fn write_str(&mut self, text: &str) -> io::Result<()> {
        self.write_all(text.as_bytes())
    }

    fn write_char(&mut self, character: char) -> io::Result<()> {
        let mut bytes = [0; 4];
        self.write_all(character.encode_utf8(&mut bytes).as_bytes())
    }
}

impl<W: io::Write + ?Sized> WriteText for W {}

#[derive(Default)]
struct ReferenceLabels {
    by_id: HashMap<QualifiedReferenceId, usize>,
    in_order: Vec<QualifiedReferenceId>,
}

impl ReferenceLabels {
    fn label(&mut self, reference: QualifiedReferenceId) -> usize {
        if let Some(index) = self.by_id.get(&reference) {
            return *index;
        }
        let index = self.in_order.len();
        self.by_id.insert(reference, index);
        self.in_order.push(reference);
        index
    }
}

struct SemanticWriter<'document, 'labels, 'output, 'writer, W: io::Write + ?Sized> {
    document: &'document ParsedDocument,
    labels: &'labels mut ReferenceLabels,
    writer: &'output mut SemanticOutput<'writer, W>,
}

impl<'document, 'labels, 'output, 'writer, W: io::Write + ?Sized>
    SemanticWriter<'document, 'labels, 'output, 'writer, W>
{
    fn new(
        document: &'document ParsedDocument,
        writer: &'output mut SemanticOutput<'writer, W>,
        labels: &'labels mut ReferenceLabels,
    ) -> Self {
        Self {
            document,
            labels,
            writer,
        }
    }

    /// A declaration name or short name, projected as its decoded `NAME` value so a quoted
    /// spelling and its bare equivalent project identically; authored quoting is emitter
    /// provenance, not semantics.
    fn write_name(&mut self, name: DeclarationName) -> io::Result<()> {
        match name.state() {
            super::DeclarationNameState::Parsed => {
                match self.document.decoded_declaration_name(name) {
                    Some(decoded) => write_quoted(self.writer, &decoded),
                    None => Err(invalid_span("declaration name", name.span())),
                }
            }
            super::DeclarationNameState::ReservedKeyword => {
                self.writer
                    .write_str("(invalid-name (reason reserved-keyword) (token ")?;
                let authored = self
                    .document
                    .source
                    .slice(name.span())
                    .ok_or_else(|| invalid_span("declaration name", name.span()))?;
                write_quoted(self.writer, authored)?;
                self.writer.write_str(") ")?;
                write_span(self.writer, name.span())?;
                self.writer.write_str(")")
            }
        }
    }

    fn write_optional_name(&mut self, name: Option<DeclarationName>) -> io::Result<()> {
        match name {
            Some(name) => self.write_name(name),
            None => self.writer.write_str("none"),
        }
    }

    fn write_reference(&mut self, reference: QualifiedReferenceId) -> io::Result<()> {
        let index = self.labels.label(reference);
        write!(self.writer, "(ref r{index})")
    }

    /// Opens a brace body's projection and returns the `first` state its members expect.
    ///
    /// `(body brace)` with no members is an element whose body was authored `{}`; `(body
    /// semicolon)` is an element that owns no body at all. They are different authored syntax, so
    /// the projection names the form rather than leaving the difference to a trailing space --
    /// an empty brace body used to read `(body )`, which is indistinguishable from a typo.
    ///
    /// A body that ran to end of input reads `(body brace (unterminated) ...)`: its members are
    /// real, but no `}` was authored.
    fn open_brace_body(&mut self, close: Option<&BodyClose>) -> io::Result<bool> {
        self.writer.write_str("(body brace")?;
        match close {
            Some(BodyClose::MissingAtEndOfInput { .. }) => {
                self.writer.write_str(" (unterminated)")?
            }
            Some(BodyClose::Authored { .. }) | None => {}
        }
        // Members are appended through `write_item_prefix`, which emits a separator for every
        // item after the first. `false` makes it emit one for the first too, because the keyword
        // above ends without a space.
        Ok(false)
    }

    fn write_item_prefix(&mut self, first: &mut bool) -> io::Result<()> {
        if *first {
            *first = false;
            Ok(())
        } else {
            self.writer.write_char(' ')
        }
    }

    /// `ItemUsage`, projected with the shared `OccurrenceUsagePrefix` it now carries.
    ///
    /// Was a contentless `(item-usage)` marker in every scope, so a snapshot could not tell
    /// `ref individual item i;` from a bare `item i;`.
    fn write_item_usage(&mut self, usage: &super::ItemUsage) -> io::Result<()> {
        self.writer.write_str("(item-usage ")?;
        self.write_occurrence_usage_prefix(&usage.prefix)?;
        self.writer.write_str(" (declaration ")?;
        self.write_optional_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        self.writer.write_str(") (type ")?;
        match &usage.typing {
            Some(typing) => self.write_typing(&typing.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&usage.multiplicity_modifiers)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        if !usage.references.is_empty() {
            self.writer.write_char(' ')?;
            self.write_single_target_subsettings("references", &usage.references)?;
        }
        self.writer.write_str(" (value ")?;
        match &usage.value {
            Some(value) => self.write_feature_value(&value.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_attribute_body(&usage.body)?;
        self.writer.write_char(')')
    }

    fn write_item_usage_member(
        &mut self,
        first: &mut bool,
        usage: &super::ItemUsage,
    ) -> io::Result<()> {
        self.write_item_prefix(first)?;
        self.write_item_usage(usage)
    }

    fn write_marker(&mut self, first: &mut bool, kind: &str) -> io::Result<()> {
        self.write_item_prefix(first)?;
        write!(self.writer, "({kind})")
    }

    /// Project the Identification owned by a usage even where its remaining syntax is a marker.
    fn write_identified_usage_marker(
        &mut self,
        first: &mut bool,
        kind: &str,
        name: Option<DeclarationName>,
        short_name: Option<DeclarationName>,
    ) -> io::Result<()> {
        self.write_item_prefix(first)?;
        write!(self.writer, "({kind} (name ")?;
        self.write_optional_name(name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(short_name)?;
        self.writer.write_str("))")
    }

    fn write_expression(&mut self, expression: &Node<Expression>) -> io::Result<()> {
        self.writer.write_str("(expression ")?;
        write_span(self.writer, &expression.span)?;
        self.writer.write_char(' ')?;
        match &expression.value {
            Expression::LiteralInteger(value) => write!(self.writer, "(integer {value})"),
            Expression::LiteralReal(literal) => {
                self.writer.write_str("(real ")?;
                let spelling = self
                    .document
                    .real_literal(*literal)
                    .ok_or_else(|| invalid_span("real literal", literal.span()))?;
                write_quoted(self.writer, spelling)?;
                self.writer.write_char(')')
            }
            Expression::LiteralString(literal) => {
                self.writer.write_str("(string ")?;
                let decoded = self
                    .document
                    .decoded_string_literal(*literal)
                    .ok_or_else(|| invalid_span("string literal", literal.span()))?;
                write_quoted(self.writer, &decoded)?;
                self.writer.write_char(')')
            }
            Expression::LiteralBoolean(value) => write!(self.writer, "(boolean {value})"),
            Expression::FeatureRef(reference) | Expression::FeatureChainRef(reference) => {
                self.write_reference(*reference)
            }
            Expression::MemberAccess {
                base,
                member,
                separator,
            } => {
                self.writer.write_str("(member-access (base ")?;
                self.write_expression(base)?;
                self.writer.write_str(") (separator ")?;
                self.writer.write_str(separator_name(*separator))?;
                self.writer.write_str(") (member ")?;
                self.write_reference(*member)?;
                self.writer.write_str("))")
            }
            Expression::Index { base, operands, .. } => {
                self.writer.write_str("(index (base ")?;
                self.write_expression(base)?;
                self.writer.write_str(") (operands ")?;
                self.write_sequence_expression_list(operands)?;
                self.writer.write_str("))")
            }
            Expression::Bracket { base, operands, .. } => {
                self.writer.write_str("(bracket (base ")?;
                self.write_expression(base)?;
                self.writer.write_str(") (operands ")?;
                self.write_sequence_expression_list(operands)?;
                self.writer.write_str("))")
            }
            Expression::BinaryOp { op, left, right } => {
                self.writer.write_str("(binary (operator ")?;
                write_quoted(self.writer, op.as_str())?;
                self.writer.write_str(") (left ")?;
                self.write_expression(left)?;
                self.writer.write_str(") (right ")?;
                self.write_expression(right)?;
                self.writer.write_str("))")
            }
            Expression::UnaryOp { op, operand } => {
                self.writer.write_str("(unary (operator ")?;
                write_quoted(self.writer, op.as_str())?;
                self.writer.write_str(") (operand ")?;
                self.write_expression(operand)?;
                self.writer.write_str("))")
            }
            Expression::Invocation { callee, args } => {
                self.writer.write_str("(invocation (callee ")?;
                self.write_expression(callee)?;
                self.writer.write_str(") (arguments")?;
                self.write_arguments(args)?;
                self.writer.write_str("))")
            }
            Expression::Sequence { operands, .. } => {
                self.writer.write_str("(sequence ")?;
                self.write_sequence_expression_list(operands)?;
                self.writer.write_char(')')
            }
            Expression::MetaCast { base, metaclass } => {
                self.writer.write_str("(meta-cast (base ")?;
                self.write_expression(base)?;
                self.writer.write_str(") (metaclass ")?;
                self.write_reference(*metaclass)?;
                self.writer.write_str("))")
            }
            Expression::MetaClassification { operand, metaclass } => {
                self.writer.write_str("(meta-classification (operand ")?;
                self.write_reference(*operand)?;
                self.writer.write_str(") (metaclass ")?;
                self.write_reference(*metaclass)?;
                self.writer.write_str("))")
            }
            Expression::TypeCheck {
                kind,
                operand,
                type_name,
            } => {
                self.writer.write_str("(type-check (kind ")?;
                self.writer.write_str(type_check_name(kind))?;
                self.writer.write_str(") (operand ")?;
                if let Some(operand) = operand {
                    self.write_expression(operand)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str(") (type ")?;
                self.write_reference(*type_name)?;
                self.writer.write_str("))")
            }
            Expression::Select { base, selector } => {
                self.writer.write_str("(select (base ")?;
                self.write_expression(base)?;
                self.writer.write_str(") (selector ")?;
                self.write_reference(*selector)?;
                self.writer.write_str("))")
            }
            Expression::Collect { base, selector } => {
                self.writer.write_str("(collect (base ")?;
                self.write_expression(base)?;
                self.writer.write_str(") (selector ")?;
                self.write_reference(*selector)?;
                self.writer.write_str("))")
            }
            Expression::Null => self.writer.write_str("(null)"),
            Expression::LiteralInfinity => self.writer.write_str("(infinity)"),
            Expression::Constructor { type_name, args } => {
                self.writer.write_str("(constructor (type ")?;
                self.write_reference(*type_name)?;
                self.writer.write_str(") (arguments")?;
                self.write_arguments(args)?;
                self.writer.write_str("))")
            }
            Expression::CollectionOp {
                op,
                base,
                args,
                brace_body,
                dot_shorthand: _,
            } => {
                self.writer.write_str("(collection-op (operator ")?;
                match op.classified_name() {
                    Some(name) => write_quoted(self.writer, name)?,
                    None => {
                        let CollectionOperator::Other(spelling) = op else {
                            unreachable!("only `Other` has no classified name");
                        };
                        let authored = self
                            .document
                            .operator_spelling(*spelling)
                            .ok_or_else(|| invalid_span("operator spelling", spelling.span()))?;
                        write_quoted(self.writer, authored)?;
                    }
                }
                self.writer.write_str(") (base ")?;
                self.write_expression(base)?;
                self.writer.write_str(") (arguments")?;
                self.write_arguments(args)?;
                self.writer.write_str(") (brace-body ")?;
                if let Some(body) = brace_body {
                    self.write_collection_operator_body(body)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str("))")
            }
            Expression::MetadataAccess(base) => {
                self.writer.write_str("(metadata-access ")?;
                self.write_expression(base)?;
                self.writer.write_char(')')
            }
            Expression::Conditional {
                test,
                then_expr,
                else_expr,
            } => {
                self.writer.write_str("(conditional (test ")?;
                self.write_expression(test)?;
                self.writer.write_str(") (then ")?;
                self.write_expression(then_expr)?;
                self.writer.write_str(") (else ")?;
                self.write_expression(else_expr)?;
                self.writer.write_str("))")
            }
            Expression::Extent { target } => {
                self.writer.write_str("(extent (target ")?;
                self.write_reference(*target)?;
                self.writer.write_str("))")
            }
            Expression::BodyExpr(body) => {
                self.writer.write_str("(body-expr ")?;
                self.write_collection_operator_body(body)?;
                self.writer.write_char(')')
            }
        }?;
        self.writer.write_char(')')
    }

    fn write_collection_operator_body(
        &mut self,
        body: &Node<super::CollectionOperatorBody>,
    ) -> io::Result<()> {
        self.writer.write_str("(body ")?;
        write_span(self.writer, &body.span)?;
        self.writer.write_str(" (open-brace ")?;
        write_span(self.writer, &body.value.open_brace_span)?;
        self.writer.write_str(") (parameters")?;
        for parameter in &body.value.parameters {
            self.writer.write_str(" (parameter ")?;
            write_span(self.writer, &parameter.span)?;
            self.writer.write_str(" (direction ")?;
            if let Some(direction) = &parameter.value.direction {
                self.writer.write_str(match direction.value {
                    InOut::In => "in",
                    InOut::Out => "out",
                    InOut::InOut => "inout",
                })?;
                self.writer.write_char(' ')?;
                write_span(self.writer, &direction.span)?;
            } else {
                self.writer.write_str("none")?;
            }
            self.writer.write_str(") (reference-keyword ")?;
            if let Some(span) = &parameter.value.reference_keyword_span {
                write_span(self.writer, span)?;
            } else {
                self.writer.write_str("none")?;
            }
            let declaration = &parameter.value.declaration.value;
            self.writer.write_str(") (declaration (name ")?;
            self.write_optional_name(declaration.identification.name)?;
            self.writer.write_str(") (short-name ")?;
            self.write_optional_name(declaration.identification.short_name)?;
            self.writer.write_str(") (typing ")?;
            if let Some(typing) = &declaration.typing {
                self.write_typing(&typing.value)?;
            } else {
                self.writer.write_str("none")?;
            }
            self.writer.write_str(") (multiplicity ")?;
            self.write_multiplicity_clause(declaration.multiplicity.as_ref())?;
            self.writer.write_str(") ")?;
            self.write_multiplicity_modifiers(&declaration.multiplicity_modifiers)?;
            self.writer.write_str(" (subsets ")?;
            if let Some((relationship, value)) = &declaration.subsets {
                self.write_subsetting(&relationship.value)?;
                self.writer.write_str(" (value ")?;
                if let Some(value) = value {
                    self.write_expression(value)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_char(')')?;
            } else {
                self.writer.write_str("none")?;
            }
            self.writer.write_str(") ")?;
            self.write_optional_subsetting("redefines", declaration.redefines.as_ref())?;
            self.writer.write_char(' ')?;
            self.write_single_target_subsettings("references", &declaration.references)?;
            self.writer.write_char(' ')?;
            self.write_single_target_subsettings("crosses", &declaration.crosses)?;
            self.writer.write_char(' ')?;
            self.write_optional_subsetting("intersects", declaration.intersects.as_ref())?;
            self.writer.write_char(')')?;
            self.writer.write_str(" (terminator ")?;
            match &parameter.value.terminator {
                crate::ast::CollectionOperatorParameterTerminator::Semicolon { span } => {
                    self.writer.write_str("(semicolon ")?;
                    write_span(self.writer, span)?;
                    self.writer.write_str(")")?;
                }
                crate::ast::CollectionOperatorParameterTerminator::Body {
                    open_brace_span,
                    doc,
                    close_brace_span,
                } => {
                    self.writer.write_str("(body (open-brace ")?;
                    write_span(self.writer, open_brace_span)?;
                    self.writer.write_str(") (doc ")?;
                    self.writer
                        .write_str(if doc.is_some() { "present" } else { "none" })?;
                    self.writer.write_str(") (close-brace ")?;
                    write_span(self.writer, close_brace_span)?;
                    self.writer.write_str("))")?;
                }
            }
            self.writer.write_str("))")?;
        }
        self.writer.write_char(')')?;
        // Written only when present, so bodies without members keep their projection.
        if !body.value.members.is_empty() {
            self.writer.write_str(" (members ")?;
            self.write_calc_body_elements(&body.value.members, None)?;
            self.writer.write_char(')')?;
        }
        self.writer.write_str(" (result ")?;
        if let Some(result) = &body.value.result {
            self.write_expression(result)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (close-brace ")?;
        write_span(self.writer, &body.value.close_brace_span)?;
        self.writer.write_str("))")
    }

    fn write_sequence_expression_list(
        &mut self,
        operands: &Node<crate::ast::SequenceExpressionList>,
    ) -> io::Result<()> {
        self.writer.write_str("(sequence-list")?;
        for element in &operands.value.elements {
            self.writer.write_str(" (element ")?;
            if element.comma_before.is_some() {
                self.writer.write_str("comma ")?;
            } else {
                self.writer.write_str("first ")?;
            }
            self.write_expression(&element.expression)?;
            self.writer.write_char(')')?;
        }
        if operands.value.trailing_comma_span.is_some() {
            self.writer.write_str(" (trailing-comma)")?;
        }
        self.writer.write_char(')')
    }

    fn write_arguments(&mut self, args: &[Argument]) -> io::Result<()> {
        for argument in args {
            self.writer.write_str(" (argument (parameter ")?;
            if let Some(reference) = argument.parameter {
                self.write_reference(reference)?;
            } else {
                self.writer.write_str("none")?;
            }
            self.writer.write_str(") (value ")?;
            self.write_expression(&argument.value)?;
            self.writer.write_str("))")?;
        }
        Ok(())
    }

    fn write_import(&mut self, import: &super::Import) -> io::Result<()> {
        self.writer.write_str("(import (visibility ")?;
        match import.visibility {
            super::ImportVisibility::Authored { visibility, .. } => {
                self.writer.write_str(visibility_name(Some(visibility)))?
            }
            super::ImportVisibility::Missing { .. } => self.writer.write_str("missing")?,
        }
        self.writer.write_str(") ")?;
        self.write_import_target(&import.target)?;
        self.writer.write_char(' ')?;
        self.write_relationship_body(&import.body)?;
        self.writer.write_char(')')
    }

    fn write_import_target(&mut self, target: &ImportTarget) -> io::Result<()> {
        self.writer.write_str("(target (span ")?;
        write_span(self.writer, &target.span)?;
        self.writer.write_str(") (all ")?;
        if let Some(span) = &target.all_span {
            write_span(self.writer, span)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_reference(target.reference)?;
        self.writer.write_str(" (shape ")?;
        match &target.shape {
            ImportShape::Membership { recursive_suffix } => {
                self.writer.write_str("(membership ")?;
                self.write_optional_import_suffix("recursive-suffix", recursive_suffix.as_ref())?;
                self.writer.write_char(')')?;
            }
            ImportShape::Namespace {
                wildcard_suffix,
                recursive_suffix,
                combined_recursive_suffix_span,
            } => {
                self.writer.write_str("(namespace ")?;
                self.write_import_suffix("wildcard-suffix", wildcard_suffix)?;
                self.writer.write_char(' ')?;
                self.write_optional_import_suffix("recursive-suffix", recursive_suffix.as_ref())?;
                self.writer.write_str(" (combined-recursive-suffix-span ")?;
                if let Some(span) = combined_recursive_suffix_span {
                    write_span(self.writer, span)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str("))")?;
            }
            ImportShape::Filter {
                recursive_suffix,
                members,
            } => {
                self.writer.write_str("(filter ")?;
                self.write_optional_import_suffix("recursive-suffix", recursive_suffix.as_ref())?;
                self.writer.write_str(" (members")?;
                for member in members {
                    self.writer.write_str(" (filter-member (span ")?;
                    write_span(self.writer, &member.span)?;
                    self.writer.write_str(") (open ")?;
                    write_span(self.writer, &member.value.open_bracket_span)?;
                    self.writer.write_str(") (expression ")?;
                    self.write_expression(&member.value.expression)?;
                    self.writer.write_str(") (close ")?;
                    write_span(self.writer, &member.value.close_bracket_span)?;
                    self.writer.write_str("))")?;
                }
                self.writer.write_str("))")?;
            }
        }
        self.writer.write_str("))")
    }

    fn write_import_suffix(&mut self, role: &str, suffix: &ImportSuffixSpans) -> io::Result<()> {
        write!(self.writer, "({role} (span ")?;
        write_span(self.writer, &suffix.span)?;
        self.writer.write_str(") (separator ")?;
        write_span(self.writer, &suffix.separator_span)?;
        self.writer.write_str(") (marker ")?;
        write_span(self.writer, &suffix.marker_span)?;
        self.writer.write_str("))")
    }

    fn write_optional_import_suffix(
        &mut self,
        role: &str,
        suffix: Option<&ImportSuffixSpans>,
    ) -> io::Result<()> {
        if let Some(suffix) = suffix {
            self.write_import_suffix(role, suffix)
        } else {
            write!(self.writer, "({role} none)")
        }
    }

    fn write_malformed(&mut self, error: &super::ParseErrorNode, span: &Span) -> io::Result<()> {
        self.writer.write_str("(malformed (code ")?;
        write_quoted(self.writer, &error.code)?;
        self.writer.write_str(") (found ")?;
        write_optional_quoted(self.writer, error.found.as_deref())?;
        self.writer.write_str(") ")?;
        write_span(self.writer, span)?;
        if let Some(diagnostic_span) = &error.diagnostic_span {
            self.writer.write_str(" (diagnostic-span ")?;
            write_span(self.writer, diagnostic_span)?;
            self.writer.write_char(')')?;
        }
        self.writer.write_char(')')
    }

    fn write_unsupported(
        &mut self,
        unsupported: &super::UnsupportedGrammarNode,
        span: &Span,
    ) -> io::Result<()> {
        self.writer.write_str("(unsupported (production ")?;
        self.writer.write_str(match unsupported.production {
            super::UnsupportedProduction::BindingConnectorAsUsage => "binding-connector-as-usage",
            super::UnsupportedProduction::Message => "message",
            super::UnsupportedProduction::SuccessionAsUsage => "succession-as-usage",
            super::UnsupportedProduction::PerformActionUsage => "perform-action-usage",
            super::UnsupportedProduction::ExhibitStateUsage => "exhibit-state-usage",
            super::UnsupportedProduction::IncludeUseCaseUsage => "include-use-case-usage",
            super::UnsupportedProduction::ReferenceConnectionUsage => "reference-connection-usage",
            super::UnsupportedProduction::ConnectionUsageInPartDefinition => {
                "connection-usage-in-part-definition"
            }
            super::UnsupportedProduction::ActionBodyMember => "action-body-member",
            super::UnsupportedProduction::UnmodelledBodyMember => "unmodelled-body-member",
        })?;
        self.writer.write_str(") (code ")?;
        write_quoted(self.writer, &unsupported.diagnostic.code)?;
        self.writer.write_str(") (found ")?;
        write_optional_quoted(self.writer, unsupported.diagnostic.found.as_deref())?;
        self.writer.write_str(") ")?;
        write_span(self.writer, span)?;
        self.writer.write_char(')')
    }

    /// One projection for `SatisfyRequirementUsage`, shared by every scope that owns one.
    ///
    /// This was a contentless `(satisfy)` marker in five scopes and a viewpoint-only
    /// `(satisfy (viewpoint …) (body …))` in view bodies, so a snapshot could show neither the
    /// `assert`/`not` prefixes, which of the two requirement alternatives was authored, whether a
    /// `by` clause existed, nor a single member of the requirement body.
    fn write_satisfy_requirement_usage(
        &mut self,
        usage: &super::SatisfyRequirementUsage,
    ) -> io::Result<()> {
        self.writer.write_str("(satisfy ")?;
        self.write_occurrence_usage_prefix(&usage.prefix)?;
        write!(
            self.writer,
            " (visibility {}) (assert {}) (negated {}) (requirement ",
            visibility_name(usage.membership.visibility),
            usage.assert_span.is_some(),
            usage.not_span.is_some()
        )?;
        match &usage.requirement {
            super::SatisfiedRequirement::Reference { reference } => {
                self.writer.write_str("(reference ")?;
                self.write_reference(*reference)?;
                self.writer.write_char(')')?;
            }
            super::SatisfiedRequirement::Declaration(declaration) => {
                self.writer.write_str("(declaration (name ")?;
                self.write_optional_name(declaration.value.identification.name)?;
                self.writer.write_str(") (short-name ")?;
                self.write_optional_name(declaration.value.identification.short_name)?;
                self.writer.write_str("))")?;
            }
        }
        self.writer.write_str(") (typing ")?;
        match &usage.typing {
            Some(typing) => self.write_typing(&typing.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&usage.multiplicity_modifiers)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("references", &usage.references)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("crosses", &usage.crosses)?;
        self.writer.write_str(" (value ")?;
        match &usage.value {
            Some(value) => self.write_feature_value(&value.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (by ")?;
        match &usage.subject {
            Some(subject) => self.write_reference(subject.value.reference)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_requirement_body(&usage.body)?;
        self.writer.write_char(')')
    }

    /// `MultiplicityPart`'s `OwnedMultiplicity`, or `none` when the clause was not authored.
    fn write_multiplicity_clause(
        &mut self,
        multiplicity: Option<&Node<super::Multiplicity>>,
    ) -> io::Result<()> {
        let Some(multiplicity) = multiplicity else {
            return self.writer.write_str("none");
        };
        self.writer.write_str("(lower ")?;
        match &multiplicity.value.lower {
            Some(lower) => self.write_expression(lower)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (upper ")?;
        self.write_expression(&multiplicity.value.upper)?;
        self.writer.write_char(')')
    }

    /// `MultiplicityPart`'s two keyword slots, each shown as the authored spelling or `none`.
    ///
    /// Distinguishing `none` from an authored default -- `unique`, `nonordered` -- is the whole
    /// point of the slots, so the projection names the spelling rather than the boolean the
    /// spelling implies.
    fn write_multiplicity_modifiers(
        &mut self,
        modifiers: &super::MultiplicityModifiers,
    ) -> io::Result<()> {
        self.writer
            .write_str("(multiplicity-modifiers (ordering ")?;
        match &modifiers.ordering {
            Some(ordering) => self.writer.write_str(ordering.value.keyword())?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (uniqueness ")?;
        match &modifiers.uniqueness {
            Some(uniqueness) => self.writer.write_str(uniqueness.value.keyword())?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str("))")
    }

    fn write_named_multiplicity(
        &mut self,
        kind: &str,
        name: Option<DeclarationName>,
        multiplicity: Option<&Node<super::Multiplicity>>,
    ) -> io::Result<()> {
        self.writer.write_char('(')?;
        self.writer.write_str(kind)?;
        self.writer.write_str(" (name ")?;
        self.write_optional_name(name)?;
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(multiplicity)?;
        self.writer.write_str("))")
    }

    fn write_requirement_body(&mut self, body: &RequirementDefBody) -> io::Result<()> {
        match body {
            RequirementDefBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            RequirementDefBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        RequirementDefBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        RequirementDefBodyElement::ExtendedUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_usage(&member.value)?;
                        }
                        RequirementDefBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        RequirementDefBodyElement::Satisfy(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_satisfy_requirement_usage(&usage.value)?;
                        }
                        RequirementDefBodyElement::Package(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_package(&member.value)?;
                        }
                        RequirementDefBodyElement::LibraryPackage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_library_package(&member.value)?;
                        }
                        RequirementDefBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        RequirementDefBodyElement::MetadataKeywordUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_keyword_usage(&usage.value)?;
                        }
                        RequirementDefBodyElement::Dependency(dependency) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_dependency(&dependency.value)?;
                        }
                        RequirementDefBodyElement::Import(import) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_import(&import.value)?;
                        }
                        RequirementDefBodyElement::SubjectDecl(subject) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_subject_decl(&subject.value)?;
                        }
                        RequirementDefBodyElement::SubjectRef(_subject) => {
                            self.write_marker(&mut first, "subject-ref")?;
                        }
                        RequirementDefBodyElement::RequirementActorDecl(actor) => {
                            self.write_item_prefix(&mut first)?;
                            self.writer.write_str("(actor (name ")?;
                            self.write_optional_name(actor.value.name)?;
                            self.writer.write_str(") (short-name ")?;
                            self.write_optional_name(actor.value.short_name)?;
                            self.writer.write_str(") (type ")?;
                            self.write_reference(actor.value.type_name)?;
                            self.writer.write_str(") (multiplicity ")?;
                            self.write_multiplicity_clause(actor.value.multiplicity.as_ref())?;
                            self.writer.write_str("))")?;
                        }
                        RequirementDefBodyElement::RequirementUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_requirement_usage(&usage.value)?;
                        }
                        RequirementDefBodyElement::Stakeholder(stakeholder) => {
                            self.write_item_prefix(&mut first)?;
                            self.writer.write_str("(stakeholder (declaration ")?;
                            self.write_optional_name(stakeholder.value.declaration_name)?;
                            self.writer.write_str(") (short-name ")?;
                            self.write_optional_name(stakeholder.value.short_name)?;
                            self.writer.write_str(") (target ")?;
                            if let Some(reference) = stakeholder.value.target {
                                self.write_reference(reference)?;
                            } else {
                                self.writer.write_str("none")?;
                            }
                            self.writer.write_str(") (type ")?;
                            if let Some(reference) = stakeholder.value.type_name {
                                self.write_reference(reference)?;
                            } else {
                                self.writer.write_str("none")?;
                            }
                            write!(
                                self.writer,
                                ") (redefinition {}))",
                                stakeholder.value.is_redefinition
                            )?;
                        }
                        RequirementDefBodyElement::Purpose(purpose) => {
                            self.write_item_prefix(&mut first)?;
                            self.writer.write_str("(purpose (target ")?;
                            self.write_reference(purpose.value.target)?;
                            self.writer.write_str("))")?;
                        }
                        RequirementDefBodyElement::AttributeDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_definition(&definition.value)?;
                        }
                        RequirementDefBodyElement::AttributeUsage(_usage) => {
                            self.write_marker(&mut first, "attribute-usage")?;
                        }
                        RequirementDefBodyElement::VariantUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_variant_usage(&usage.value)?;
                        }
                        RequirementDefBodyElement::VerifyRequirement(verify) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_verify_requirement(&verify.value)?;
                        }
                        RequirementDefBodyElement::RequireConstraint(constraint) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_require_constraint(&constraint.value)?;
                        }
                        RequirementDefBodyElement::Constraint(_constraint) => {
                            self.write_marker(&mut first, "constraint")?;
                        }
                        RequirementDefBodyElement::Frame(frame) => {
                            self.write_item_prefix(&mut first)?;
                            self.writer.write_str("(frame (concern-keyword ")?;
                            write!(self.writer, "{}", frame.value.has_concern_keyword)?;
                            self.writer.write_str(") (name ")?;
                            self.write_optional_name(frame.value.name)?;
                            self.writer.write_str(") (short-name ")?;
                            self.write_optional_name(frame.value.short_name)?;
                            self.writer.write_str(") (type ")?;
                            if let Some(typing) = &frame.value.typing {
                                self.write_typing(&typing.value)?;
                            } else {
                                self.writer.write_str("none")?;
                            }
                            self.writer.write_str(") (multiplicity ")?;
                            self.write_multiplicity_clause(frame.value.multiplicity.as_ref())?;
                            self.writer.write_str(") ")?;
                            self.write_optional_subsetting(
                                "subsets",
                                frame.value.subsets.as_ref(),
                            )?;
                            self.writer.write_char(' ')?;
                            self.write_optional_subsetting(
                                "redefines",
                                frame.value.redefines.as_ref(),
                            )?;
                            self.writer.write_str(" (value ")?;
                            match &frame.value.value {
                                Some(value) => self.write_feature_value(&value.value)?,
                                None => self.writer.write_str("none")?,
                            }
                            self.writer.write_str(") ")?;
                            self.write_requirement_body(&frame.value.body)?;
                            self.writer.write_char(')')?;
                        }
                        RequirementDefBodyElement::RequirementDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_requirement_definition(&definition.value)?;
                        }
                        RequirementDefBodyElement::PortUsage(usage) => {
                            self.write_port_usage_member(&mut first, &usage.value)?;
                        }
                        RequirementDefBodyElement::AllocationUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_allocation_usage(&usage.value)?;
                        }
                        RequirementDefBodyElement::ConcernUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_concern_usage(&usage.value)?;
                        }
                        RequirementDefBodyElement::CalcUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_named_multiplicity(
                                "calc-usage",
                                usage.value.identification.name,
                                usage.value.multiplicity.as_ref(),
                            )?;
                        }
                        RequirementDefBodyElement::DefaultReferenceUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_default_reference_usage(&usage.value)?;
                        }
                        RequirementDefBodyElement::RefDecl(declaration) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_ref_declaration(&declaration.value)?;
                        }
                        // The general usage families `RequirementBodyItem` inherits from
                        // `DefinitionBodyItem`. Each is projected exactly as the sibling scopes
                        // that already own it project it, so a member reads the same wherever it
                        // is written.
                        RequirementDefBodyElement::ActionUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_action_usage(&usage.value)?;
                        }
                        RequirementDefBodyElement::SuccessionUsage(_usage) => {
                            self.write_marker(&mut first, "succession-usage")?;
                        }
                        RequirementDefBodyElement::Perform(_perform) => {
                            self.write_marker(&mut first, "perform")?;
                        }
                        RequirementDefBodyElement::StateUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_state_usage(&usage.value)?;
                        }
                        RequirementDefBodyElement::ItemUsage(usage) => {
                            self.write_item_usage_member(&mut first, &usage.value)?;
                        }
                        RequirementDefBodyElement::PartUsage(usage) => {
                            self.write_part_usage_member(&mut first, &usage.value)?;
                        }
                        RequirementDefBodyElement::Connect(_connect) => {
                            self.write_marker(&mut first, "connect")?;
                        }
                        RequirementDefBodyElement::ConnectionUsage(_usage) => {
                            self.write_marker(&mut first, "connection")?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_view_body(&mut self, body: &ViewBody) -> io::Result<()> {
        match body {
            ViewBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            ViewBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        ViewBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        ViewBodyElement::AttributeUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_usage(&usage.value)?;
                        }
                        ViewBodyElement::ExtendedUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_usage(&member.value)?;
                        }
                        ViewBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        ViewBodyElement::PartUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_part_usage(&member.value)?;
                        }
                        ViewBodyElement::ItemUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_item_usage(&member.value)?;
                        }
                        ViewBodyElement::DefaultReferenceUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_default_reference_usage(&member.value)?;
                        }
                        ViewBodyElement::SharedDefinitionBodyItem(member) => {
                            self.write_package_element(member.member(), &mut first)?;
                        }
                        ViewBodyElement::SourceSuccession(succession) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_view_source_succession(succession)?;
                        }
                        ViewBodyElement::VariantUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_variant_usage(&member.value)?;
                        }
                        ViewBodyElement::ViewpointUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_viewpoint_usage(&member.value)?;
                        }
                        ViewBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        ViewBodyElement::AliasDef(alias) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_alias_definition(&alias.value)?;
                        }
                        ViewBodyElement::RefDecl(declaration) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_ref_declaration(&declaration.value)?;
                        }
                        ViewBodyElement::Filter(_filter) => {
                            self.write_marker(&mut first, "filter")?;
                        }
                        ViewBodyElement::ViewRendering(rendering) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_view_rendering(&rendering.value)?;
                        }
                        ViewBodyElement::RenderingUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_rendering_usage(&usage.value)?;
                        }
                        ViewBodyElement::Expose(expose) => {
                            self.write_item_prefix(&mut first)?;
                            self.writer.write_str("(expose ")?;
                            self.write_import_target(&expose.value.target)?;
                            self.writer.write_char(' ')?;
                            self.write_relationship_body(&expose.value.body)?;
                            self.writer.write_char(')')?;
                        }
                        ViewBodyElement::ViewUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_view_usage(&usage.value)?;
                        }
                        ViewBodyElement::Satisfy(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_satisfy_requirement_usage(&usage.value)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_use_case_body(&mut self, body: &UseCaseDefBody) -> io::Result<()> {
        match body {
            UseCaseDefBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            UseCaseDefBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        UseCaseDefBodyElement::VariantUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_variant_usage(&member.value)?;
                        }
                        UseCaseDefBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        UseCaseDefBodyElement::ExtendedUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_usage(&member.value)?;
                        }
                        UseCaseDefBodyElement::Dependency(dependency) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_dependency(&dependency.value)?;
                        }
                        UseCaseDefBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        UseCaseDefBodyElement::Import(import) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_import(&import.value)?;
                        }
                        UseCaseDefBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        UseCaseDefBodyElement::MetadataKeywordUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_keyword_usage(&usage.value)?;
                        }
                        UseCaseDefBodyElement::AttributeDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_definition(&definition.value)?;
                        }
                        UseCaseDefBodyElement::SubjectDecl(subject) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_subject_decl(&subject.value)?;
                        }
                        UseCaseDefBodyElement::SubjectRef(_subject) => {
                            self.write_marker(&mut first, "subject-ref")?;
                        }
                        UseCaseDefBodyElement::ActorUsage(actor) => {
                            self.write_item_prefix(&mut first)?;
                            self.writer.write_str("(actor (name ")?;
                            self.write_optional_name(actor.value.name)?;
                            self.writer.write_str(") (short-name ")?;
                            self.write_optional_name(actor.value.short_name)?;
                            self.writer.write_str(") (type ")?;
                            match actor.value.type_name {
                                Some(reference) => self.write_reference(reference)?,
                                None => self.writer.write_str("none")?,
                            }
                            self.writer.write_str(") ")?;
                            self.write_optional_subsetting(
                                "redefines",
                                actor.value.redefines.as_ref(),
                            )?;
                            self.writer.write_str(" (multiplicity ")?;
                            self.write_multiplicity_clause(actor.value.multiplicity.as_ref())?;
                            self.writer.write_char(')')?;
                            // Written only when present, so actors without a value keep
                            // their projection.
                            if let Some(value) = &actor.value.value {
                                self.writer.write_str(" (value ")?;
                                self.write_feature_value(&value.value)?;
                                self.writer.write_char(')')?;
                            }
                            self.writer.write_char(')')?;
                        }
                        UseCaseDefBodyElement::Objective(objective) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_objective(&objective.value)?;
                        }
                        UseCaseDefBodyElement::FirstStmt(first_stmt) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_first_statement(&first_stmt.value)?;
                        }
                        UseCaseDefBodyElement::ThenIncludeUseCase(include) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_include_use_case(
                                "then-include",
                                &include.value.include.value,
                            )?;
                        }
                        UseCaseDefBodyElement::ThenUseCaseUsage(_usage) => {
                            self.write_marker(&mut first, "then-use-case")?;
                        }
                        UseCaseDefBodyElement::UseCaseUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_use_case_usage(&usage.value)?;
                        }
                        UseCaseDefBodyElement::CaseUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_case_usage(&usage.value)?;
                        }
                        UseCaseDefBodyElement::VerificationCaseUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_verification_case_usage(&usage.value)?;
                        }
                        UseCaseDefBodyElement::IncludeUseCase(include) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_include_use_case("include", &include.value)?;
                        }
                        UseCaseDefBodyElement::Ref(declaration) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_ref_declaration(&declaration.value)?;
                        }
                        UseCaseDefBodyElement::InOutDecl(_declaration) => {
                            self.write_marker(&mut first, "in-out")?;
                        }
                        UseCaseDefBodyElement::RefRedefinition(reference) => {
                            self.write_item_prefix(&mut first)?;
                            self.writer.write_str("(ref-redefinition (target ")?;
                            self.write_reference(reference.value.target)?;
                            self.writer.write_str(") (body-span ")?;
                            write_span(self.writer, &reference.value.body.span)?;
                            self.writer.write_str(") ")?;
                            self.write_use_case_body(&reference.value.body.value)?;
                            self.writer.write_char(')')?;
                        }
                        UseCaseDefBodyElement::AssertConstraint(constraint) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_assert_constraint(&constraint.value)?;
                        }
                        UseCaseDefBodyElement::ReturnRef(return_ref) => {
                            self.write_item_prefix(&mut first)?;
                            self.writer.write_str("(return-ref (name ")?;
                            self.write_optional_name(return_ref.value.name)?;
                            self.writer.write_str(") (short-name ")?;
                            self.write_optional_name(return_ref.value.short_name)?;
                            self.writer.write_str(") (body-span ")?;
                            write_span(self.writer, &return_ref.value.body.span)?;
                            self.writer.write_str(") ")?;
                            match &return_ref.value.body.value {
                                super::ReturnRefBody::Semicolon { .. } => {
                                    self.writer.write_str("(body semicolon)")?;
                                }
                                super::ReturnRefBody::Brace {
                                    elements, close, ..
                                } => {
                                    self.open_brace_body(Some(close))?;
                                    for element in elements {
                                        self.writer.write_char(' ')?;
                                        match &element.value {
                                            super::ReturnRefBodyElement::Annotating(member) => {
                                                self.write_annotating_member(member)?;
                                            }
                                            super::ReturnRefBodyElement::Result(expression) => {
                                                self.writer.write_str("(result ")?;
                                                self.write_expression(expression)?;
                                                self.writer.write_char(')')?;
                                            }
                                            super::ReturnRefBodyElement::ExtendedDefinition(
                                                member,
                                            ) => {
                                                self.write_extended_definition(&member.value)?;
                                            }
                                            super::ReturnRefBodyElement::ExtendedUsage(member) => {
                                                self.write_extended_usage(&member.value)?;
                                            }
                                            super::ReturnRefBodyElement::Error(error) => {
                                                self.write_malformed(&error.value, &element.span)?;
                                            }
                                        }
                                    }
                                    self.writer.write_char(')')?;
                                }
                            }
                            self.writer.write_char(')')?;
                        }
                        UseCaseDefBodyElement::CaseReturnDecl(return_decl) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_case_return(&return_decl.value)?;
                        }
                        UseCaseDefBodyElement::Assign(_assign) => {
                            self.write_marker(&mut first, "assign")?;
                        }
                        UseCaseDefBodyElement::ForLoop(for_loop) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_for_loop(&for_loop.value)?;
                        }
                        UseCaseDefBodyElement::ThenAction(action) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_then_action(&action.value)?;
                        }
                        UseCaseDefBodyElement::ActionMember(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_first_merge_member(&member.value, &member.span)?;
                        }
                        UseCaseDefBodyElement::ActionUsage(_usage) => {
                            self.write_marker(&mut first, "action-usage")?;
                        }
                        UseCaseDefBodyElement::AnalysisCaseUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_analysis_case_usage(&usage.value)?;
                        }
                        UseCaseDefBodyElement::CalcUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_calculation_usage(&usage.value)?;
                        }
                        UseCaseDefBodyElement::AttributeUsage(_usage) => {
                            self.write_marker(&mut first, "attribute-usage")?;
                        }
                        UseCaseDefBodyElement::RequirementUsage(_usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_requirement_usage(&_usage.value)?;
                        }
                        UseCaseDefBodyElement::PartUsage(usage) => {
                            self.write_part_usage_member(&mut first, &usage.value)?;
                        }
                        UseCaseDefBodyElement::Expression(expression) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_expression(expression)?;
                        }
                        UseCaseDefBodyElement::DefaultReferenceUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_default_reference_usage(&member.value)?;
                        }
                        UseCaseDefBodyElement::FlowUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_flow_usage(&usage.value)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_state_body(&mut self, body: &StateDefBody) -> io::Result<()> {
        match body {
            StateDefBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            StateDefBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        StateDefBodyElement::Dependency(dependency) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_dependency(&dependency.value)?;
                        }
                        StateDefBodyElement::VariantUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_variant_usage(&member.value)?;
                        }
                        StateDefBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        StateDefBodyElement::ExtendedUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_usage(&member.value)?;
                        }
                        StateDefBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        StateDefBodyElement::Package(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_package(&member.value)?;
                        }
                        StateDefBodyElement::LibraryPackage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_library_package(&member.value)?;
                        }
                        StateDefBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        StateDefBodyElement::MetadataKeywordUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_keyword_usage(&usage.value)?;
                        }
                        StateDefBodyElement::InOutDecl(_declaration) => {
                            self.write_marker(&mut first, "inout-declaration")?;
                        }
                        StateDefBodyElement::Entry(entry) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_state_behavior_action(
                                "entry",
                                &entry.value.action,
                                &entry.value.body,
                            )?;
                        }
                        StateDefBodyElement::Do(action) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_state_behavior_action(
                                "do",
                                &action.value.action,
                                &action.value.body,
                            )?;
                        }
                        StateDefBodyElement::Exit(exit) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_state_behavior_action(
                                "exit",
                                &exit.value.action,
                                &exit.value.body,
                            )?;
                        }
                        StateDefBodyElement::Then(then) => {
                            self.write_item_prefix(&mut first)?;
                            self.writer.write_str("(then (state ")?;
                            self.write_reference(then.value.state_reference)?;
                            self.writer.write_str("))")?;
                        }

                        StateDefBodyElement::Ref(declaration) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_ref_declaration(&declaration.value)?;
                        }
                        StateDefBodyElement::RequirementUsage(_usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_requirement_usage(&_usage.value)?;
                        }
                        StateDefBodyElement::StateUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_state_usage(&usage.value)?;
                        }
                        StateDefBodyElement::Transition(transition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_transition(&transition.value)?;
                        }
                        StateDefBodyElement::AttributeUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_usage(&usage.value)?;
                        }
                        StateDefBodyElement::ActionUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_action_usage(&usage.value)?;
                        }
                        StateDefBodyElement::SuccessionUsage(_usage) => {
                            self.write_marker(&mut first, "succession-usage")?;
                        }
                        StateDefBodyElement::AssertConstraint(constraint) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_assert_constraint(&constraint.value)?;
                        }
                        StateDefBodyElement::PartUsage(usage) => {
                            self.write_part_usage_member(&mut first, &usage.value)?;
                        }
                        StateDefBodyElement::PortUsage(usage) => {
                            self.write_port_usage_member(&mut first, &usage.value)?;
                        }
                        StateDefBodyElement::ItemUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_item_usage(&usage.value)?;
                        }
                        StateDefBodyElement::OccurrenceUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_occurrence(&usage.value)?;
                        }
                        StateDefBodyElement::ConnectionUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_connection_usage(&usage.value)?;
                        }
                        StateDefBodyElement::InterfaceUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_interface_usage(&usage.value)?;
                        }
                        StateDefBodyElement::AllocationUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_allocation_usage(&usage.value)?;
                        }
                        StateDefBodyElement::FlowUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_flow_usage(&usage.value)?;
                        }
                        StateDefBodyElement::ViewUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_view_usage(&usage.value)?;
                        }
                        StateDefBodyElement::RenderingUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_rendering_usage(&usage.value)?;
                        }
                        StateDefBodyElement::ConstraintUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_constraint_usage(&usage.value)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_state_behavior_action(
        &mut self,
        kind: &str,
        action: &super::StateActionUsage,
        body: &super::ActionDefBody,
    ) -> io::Result<()> {
        write!(self.writer, "({kind} (action ")?;
        match action {
            super::StateActionUsage::Empty => self.writer.write_str("empty")?,
            super::StateActionUsage::Perform { target, value } => {
                self.write_perform_target(target)?;
                self.writer.write_str(" (value ")?;
                match value {
                    Some(value) => self.write_feature_value(&value.value)?,
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_char(')')?;
            }
            super::StateActionUsage::Effect {
                declaration: None,
                effect,
            } => self.write_transition_effect(effect)?,
            super::StateActionUsage::Effect {
                declaration: Some(declaration),
                effect,
            } => {
                self.writer.write_str("(declared-effect ")?;
                self.write_action_node_declaration(Some(declaration))?;
                self.writer.write_char(' ')?;
                self.write_transition_effect(effect)?;
                self.writer.write_char(')')?;
            }
        }
        self.writer.write_str(") ")?;
        self.write_action_body(body)?;
        self.writer.write_char(')')
    }

    fn write_transition(&mut self, transition: &super::Transition) -> io::Result<()> {
        self.writer.write_str("(transition (name ")?;
        self.write_optional_name(transition.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(transition.short_name)?;
        self.writer.write_str(") (source ")?;
        if let Some(source) = &transition.source {
            self.write_expression(source)?;
        } else {
            self.writer.write_str("none")?;
        }
        write!(
            self.writer,
            ") (initial {}) (accept ",
            transition.is_initial
        )?;
        match &transition.accept {
            Some(accept) => self.write_transition_accept(accept)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (guard ")?;
        if let Some(guard) = &transition.guard {
            self.write_expression(guard)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (effect ")?;
        match &transition.effect {
            Some(effect) => self.write_transition_effect(effect)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (target ")?;
        self.write_expression(&transition.target)?;
        self.writer.write_str(") ")?;
        self.write_action_body(&transition.body)?;
        self.writer.write_char(')')
    }

    fn write_transition_accept(&mut self, accept: &super::TransitionAccept) -> io::Result<()> {
        match accept {
            super::TransitionAccept::Payload(payload, via) => {
                self.writer.write_str("(payload (name ")?;
                self.write_name(payload.name)?;
                self.writer.write_str(") (type ")?;
                match payload.type_name {
                    Some(reference) => self.write_reference(reference)?,
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_str(") (via ")?;
                if let Some(via) = via {
                    self.write_expression(via)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str("))")
            }
            super::TransitionAccept::Shorthand(expression, via) => {
                self.writer.write_str("(shorthand ")?;
                self.write_expression(expression)?;
                self.writer.write_str(" (via ")?;
                if let Some(via) = via {
                    self.write_expression(via)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str("))")
            }
            super::TransitionAccept::NamedTimeTrigger(name, kind, expression) => {
                self.writer.write_str("(named-time-trigger (name ")?;
                self.write_optional_name(Some(*name))?;
                self.writer.write_str(") ")?;
                self.writer.write_str(match kind {
                    super::TriggerKind::At => "at",
                    super::TriggerKind::When => "when",
                    super::TriggerKind::After => "after",
                })?;
                self.writer.write_char(' ')?;
                self.write_expression(expression)?;
                self.writer.write_char(')')
            }
            super::TransitionAccept::TimeTrigger(kind, expression) => {
                self.writer.write_str("(time-trigger ")?;
                self.writer.write_str(match kind {
                    super::TriggerKind::At => "at",
                    super::TriggerKind::When => "when",
                    super::TriggerKind::After => "after",
                })?;
                self.writer.write_char(' ')?;
                self.write_expression(expression)?;
                self.writer.write_char(')')
            }
        }
    }

    fn write_transition_effect(&mut self, effect: &super::TransitionEffect) -> io::Result<()> {
        match effect {
            super::TransitionEffect::Perform {
                name,
                type_name,
                body,
            } => {
                self.writer.write_str("(perform (name ")?;
                self.write_optional_name(*name)?;
                self.writer.write_str(") (type ")?;
                match type_name {
                    Some(reference) => self.write_reference(*reference)?,
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_str(") (body ")?;
                self.write_optional_transition_effect_body(body)?;
                self.writer.write_str("))")
            }
            super::TransitionEffect::Accept {
                payload,
                type_name,
                via,
                body,
            } => {
                self.writer.write_str("(accept (payload ")?;
                self.write_expression(payload)?;
                self.writer.write_str(") (type ")?;
                match type_name {
                    Some(reference) => self.write_reference(*reference)?,
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_str(") (via ")?;
                if let Some(via) = via {
                    self.write_expression(via)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str(") (body ")?;
                self.write_optional_transition_effect_body(body)?;
                self.writer.write_str("))")
            }
            super::TransitionEffect::Send {
                payload,
                type_name,
                via,
                to,
                body,
            } => {
                self.writer.write_str("(send (payload ")?;
                self.write_expression(payload)?;
                self.writer.write_str(") (type ")?;
                match type_name {
                    Some(reference) => self.write_reference(*reference)?,
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_str(") (via ")?;
                if let Some(via) = via {
                    self.write_expression(via)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str(") (to ")?;
                if let Some(to) = to {
                    self.write_expression(to)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str(") (body ")?;
                self.write_optional_transition_effect_body(body)?;
                self.writer.write_str("))")
            }
            super::TransitionEffect::Assign { lhs, rhs, body } => {
                self.writer.write_str("(assign (lhs ")?;
                self.write_expression(lhs)?;
                self.writer.write_str(") (rhs ")?;
                self.write_expression(rhs)?;
                self.writer.write_str(") (body ")?;
                self.write_optional_transition_effect_body(body)?;
                self.writer.write_str("))")
            }
            super::TransitionEffect::Expression(expression) => {
                self.writer.write_str("(expression ")?;
                self.write_expression(expression)?;
                self.writer.write_char(')')
            }
        }
    }

    fn write_optional_transition_effect_body(
        &mut self,
        body: &Option<super::ActionDefBody>,
    ) -> io::Result<()> {
        match body {
            Some(body) => self.write_action_body(body),
            None => self.writer.write_str("none"),
        }
    }

    fn write_part_body(&mut self, body: &PartDefBody) -> io::Result<()> {
        match body {
            PartDefBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            PartDefBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        PartDefBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        PartDefBodyElement::ExtendedUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_usage(&member.value)?;
                        }
                        PartDefBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        PartDefBodyElement::KermlClassifier(declaration) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_kerml_classifier(&declaration.value)?;
                        }
                        PartDefBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        PartDefBodyElement::Package(package) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_package(&package.value)?;
                        }
                        PartDefBodyElement::LibraryPackage(package) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_library_package(&package.value)?;
                        }
                        PartDefBodyElement::MetadataKeywordUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_keyword_usage(&usage.value)?;
                        }
                        PartDefBodyElement::Dependency(dependency) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_dependency(&dependency.value)?;
                        }
                        PartDefBodyElement::AttributeDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_definition(&definition.value)?;
                        }
                        PartDefBodyElement::AttributeUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_usage(&usage.value)?;
                        }
                        PartDefBodyElement::DefaultReferenceUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_default_reference_usage(&usage.value)?;
                        }
                        PartDefBodyElement::RequirementUsage(_usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_requirement_usage(&_usage.value)?;
                        }
                        PartDefBodyElement::ItemDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_item_definition(&definition.value)?;
                        }
                        PartDefBodyElement::ItemUsage(usage) => {
                            self.write_item_usage_member(&mut first, &usage.value)?;
                        }
                        PartDefBodyElement::Ref(declaration) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_ref_declaration(&declaration.value)?;
                        }
                        PartDefBodyElement::PortUsage(usage) => {
                            self.write_port_usage_member(&mut first, &usage.value)?;
                        }
                        PartDefBodyElement::PartUsage(usage) => {
                            self.write_part_usage_member(&mut first, &usage.value)?;
                        }
                        PartDefBodyElement::PartDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_part_definition(&definition.value)?;
                        }
                        PartDefBodyElement::OccurrenceUsage(occurrence) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_occurrence(&occurrence.value)?;
                        }
                        PartDefBodyElement::InterfaceDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_interface_definition(&definition.value)?;
                        }
                        PartDefBodyElement::InterfaceUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_interface_usage(&usage.value)?;
                        }
                        PartDefBodyElement::Connect(connect) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_connect(&connect.value)?;
                        }
                        PartDefBodyElement::FlowUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_flow_usage(&usage.value)?;
                        }
                        PartDefBodyElement::Connection(connection) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_connection_usage(&connection.value)?;
                        }
                        PartDefBodyElement::Perform(perform) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_perform(&perform.value)?;
                        }
                        PartDefBodyElement::Allocate(_allocate) => {
                            self.write_marker(&mut first, "allocate")?;
                        }
                        PartDefBodyElement::UnsupportedMember(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_unsupported(&member.value, &member.span)?;
                        }
                        PartDefBodyElement::ExhibitState(exhibit) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_exhibit_state(&exhibit.value)?;
                        }
                        PartDefBodyElement::CalcUsage(_usage) => {
                            self.write_marker(&mut first, "calc-usage")?;
                        }
                        PartDefBodyElement::ConstraintDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_constraint_definition(&definition.value)?;
                        }
                        PartDefBodyElement::ConstraintUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_constraint_usage(&usage.value)?;
                        }
                        PartDefBodyElement::RequireConstraint(constraint) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_require_constraint(&constraint.value)?;
                        }
                        PartDefBodyElement::Import(import) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_import(&import.value)?;
                        }
                        PartDefBodyElement::ActionUsage(_usage) => {
                            self.write_marker(&mut first, "action-usage")?;
                        }
                        PartDefBodyElement::ActionDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_action_definition(&definition.value)?;
                        }
                        PartDefBodyElement::StateUsage(_usage) => {
                            self.write_marker(&mut first, "state-usage")?;
                        }
                        PartDefBodyElement::EnumerationUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_enumeration_usage(&usage.value)?;
                        }
                        PartDefBodyElement::AssertConstraint(constraint) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_assert_constraint(&constraint.value)?;
                        }
                        PartDefBodyElement::Satisfy(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_satisfy_requirement_usage(&usage.value)?;
                        }
                        PartDefBodyElement::VariantUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_variant_usage(&usage.value)?;
                        }
                        PartDefBodyElement::StateDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_state_definition(&definition.value)?;
                        }
                        PartDefBodyElement::MetadataDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_definition(&definition.value)?;
                        }
                        PartDefBodyElement::MetadataUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_usage(&usage.value)?;
                        }
                        PartDefBodyElement::FlowDef(_definition) => {
                            self.write_marker(&mut first, "flow-def")?;
                        }
                        PartDefBodyElement::RequirementDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_requirement_definition(&definition.value)?;
                        }
                        PartDefBodyElement::OccurrenceDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_occurrence_definition(&definition.value)?;
                        }
                        PartDefBodyElement::ConnectionDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_connection_definition(&definition.value)?;
                        }
                        PartDefBodyElement::PortDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_port_definition(&definition.value)?;
                        }
                        PartDefBodyElement::CalcDef(_definition) => {
                            self.write_marker(&mut first, "calc-def")?;
                        }
                        PartDefBodyElement::EnumDef(_definition) => {
                            self.write_marker(&mut first, "enum-def")?;
                        }
                        PartDefBodyElement::AllocationDef(_definition) => {
                            self.write_marker(&mut first, "allocation-def")?;
                        }
                        PartDefBodyElement::AllocationUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_allocation_usage(&usage.value)?;
                        }
                        PartDefBodyElement::ViewDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_view_definition(&definition.value)?;
                        }
                        PartDefBodyElement::ViewUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_view_usage(&usage.value)?;
                        }
                        PartDefBodyElement::ViewpointDef(definition) => {
                            self.write_definition_prefix_marker(
                                &mut first,
                                "viewpoint-def",
                                definition.value.definition_prefix.as_ref(),
                            )?;
                        }
                        PartDefBodyElement::ViewpointUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_viewpoint_usage(&usage.value)?;
                        }
                        PartDefBodyElement::RenderingDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_rendering_definition(&definition.value)?;
                        }
                        PartDefBodyElement::RenderingUsage(_usage) => {
                            self.write_marker(&mut first, "rendering-usage")?;
                        }
                        PartDefBodyElement::ViewRendering(rendering) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_view_rendering(&rendering.value)?;
                        }
                        PartDefBodyElement::VerifyRequirement(verify) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_verify_requirement(&verify.value)?;
                        }
                        PartDefBodyElement::CaseDef(definition) => {
                            self.write_definition_prefix_marker(
                                &mut first,
                                "case-def",
                                definition.value.definition_prefix.as_ref(),
                            )?;
                        }
                        PartDefBodyElement::CaseUsage(usage) => {
                            self.write_identified_usage_marker(
                                &mut first,
                                "case-usage",
                                usage.value.name,
                                usage.value.short_name,
                            )?;
                        }
                        PartDefBodyElement::ConcernUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_concern_usage(&usage.value)?;
                        }
                        PartDefBodyElement::UseCaseDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_use_case_definition(&definition.value)?;
                        }
                        PartDefBodyElement::UseCaseUsage(_usage) => {
                            self.write_marker(&mut first, "use-case-usage")?;
                        }
                        PartDefBodyElement::AnalysisCaseDef(definition) => {
                            self.write_definition_prefix_marker(
                                &mut first,
                                "analysis-case-def",
                                definition.value.definition_prefix.as_ref(),
                            )?;
                        }
                        PartDefBodyElement::AnalysisCaseUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_analysis_case_usage(&usage.value)?;
                        }
                        PartDefBodyElement::VerificationCaseDef(_definition) => {
                            self.write_marker(&mut first, "verification-case-def")?;
                        }
                        PartDefBodyElement::VerificationCaseUsage(usage) => {
                            self.write_identified_usage_marker(
                                &mut first,
                                "verification-case-usage",
                                usage.value.name,
                                usage.value.short_name,
                            )?;
                        }
                        PartDefBodyElement::FirstStmt(statement) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_first_statement(&statement.value)?;
                        }
                        PartDefBodyElement::Bind(_bind) => {
                            self.write_marker(&mut first, "bind")?;
                        }
                        PartDefBodyElement::AliasDef(alias) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_alias_definition(&alias.value)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_dependency(&mut self, dependency: &super::Dependency) -> io::Result<()> {
        self.writer.write_str("(dependency (identification ")?;
        match &dependency.identification {
            Some(identification) => {
                self.writer.write_str("(short-name ")?;
                self.write_optional_name(identification.short_name)?;
                self.writer.write_str(") (name ")?;
                self.write_optional_name(identification.name)?;
                self.writer.write_char(')')?;
            }
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (clients")?;
        for reference in &dependency.clients {
            self.writer.write_char(' ')?;
            self.write_reference(*reference)?;
        }
        self.writer.write_str(") (suppliers")?;
        for reference in &dependency.suppliers {
            self.writer.write_char(' ')?;
            self.write_reference(*reference)?;
        }
        self.writer.write_str(") ")?;
        self.write_relationship_body(&dependency.body)?;
        self.writer.write_char(')')
    }

    /// A `RelationshipBody`'s members.
    ///
    /// The body owns the whole annotating production, so its members are named rather than
    /// counted: that is the only thing a relationship body can get wrong, and `expose` and the
    /// view-body `satisfy` used to discard theirs entirely.
    fn write_relationship_body(
        &mut self,
        body: &super::Body<super::RelationshipBodyElement>,
    ) -> io::Result<()> {
        match body {
            super::Body::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::Body::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    self.write_item_prefix(&mut first)?;
                    match &element.value {
                        super::RelationshipBodyElement::Annotating(member) => {
                            self.write_annotating_member(member)?
                        }
                        super::RelationshipBodyElement::Error(error) => {
                            self.write_malformed(&error.value, &element.span)?
                        }
                        super::RelationshipBodyElement::KermlFeature(member) => {
                            self.write_kerml_feature(&member.value)?
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_first_statement(&mut self, statement: &super::FirstStmt) -> io::Result<()> {
        self.writer.write_str("(first (source ")?;
        self.write_expression(&statement.first)?;
        self.writer.write_str(") (target ")?;
        if let Some(target) = &statement.then {
            self.write_expression(target)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_first_merge_body(&statement.body)?;
        self.writer.write_char(')')
    }

    /// Semantic projection of the action-only `GuardedSuccession` production. The optional
    /// declaration, feature-chain source, guard, and connector-end target remain distinct so
    /// snapshots cannot confuse this production with the older expression-based `FirstStmt`.
    fn write_guarded_succession(
        &mut self,
        succession: &super::GuardedSuccession,
    ) -> io::Result<()> {
        self.writer.write_str("(guarded-succession (succession ")?;
        if let Some(succession_declaration) = &succession.succession {
            let declaration = &succession_declaration.declaration.value;
            self.writer.write_str("(keyword ")?;
            write_span(self.writer, &succession_declaration.keyword_span)?;
            self.writer.write_str(") (declaration (name ")?;
            self.write_optional_name(declaration.identification.name)?;
            self.writer.write_str(") (short-name ")?;
            self.write_optional_name(declaration.identification.short_name)?;
            self.writer.write_str(") (typing ")?;
            if let Some(typing) = &declaration.typing {
                self.write_typing(&typing.value)?;
            } else {
                self.writer.write_str("none")?;
            }
            self.writer.write_str(") (multiplicity ")?;
            self.write_multiplicity_clause(declaration.multiplicity.as_ref())?;
            self.writer.write_str(") ")?;
            self.write_multiplicity_modifiers(&declaration.multiplicity_modifiers)?;
            self.writer.write_str(" (subsets ")?;
            if let Some((relationship, value)) = &declaration.subsets {
                self.write_subsetting(&relationship.value)?;
                self.writer.write_str(" (value ")?;
                if let Some(value) = value {
                    self.write_expression(value)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_char(')')?;
            } else {
                self.writer.write_str("none")?;
            }
            self.writer.write_str(") ")?;
            self.write_optional_subsetting("redefines", declaration.redefines.as_ref())?;
            self.writer.write_char(' ')?;
            self.write_single_target_subsettings("references", &declaration.references)?;
            self.writer.write_char(' ')?;
            self.write_single_target_subsettings("crosses", &declaration.crosses)?;
            self.writer.write_char(' ')?;
            self.write_optional_subsetting("intersects", declaration.intersects.as_ref())?;
            self.writer.write_char(')')?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (first ")?;
        self.write_reference(succession.first)?;
        self.writer.write_str(") (if ")?;
        write_span(self.writer, &succession.if_span)?;
        self.writer.write_str(") (guard ")?;
        self.write_expression(&succession.guard)?;
        self.writer.write_str(") (then ")?;
        write_span(self.writer, &succession.then_span)?;
        self.writer.write_str(") (target ")?;
        self.write_kerml_connector_end(&succession.target.value)?;
        self.writer.write_str(") ")?;
        self.write_definition_body(&succession.body)?;
        self.writer.write_char(')')
    }

    fn write_control_node_declaration(
        &mut self,
        declaration: Option<&Node<super::UsageDeclaration>>,
    ) -> io::Result<()> {
        match declaration {
            None => self.writer.write_str("none"),
            Some(declaration) => self.write_usage_declaration(&declaration.value),
        }
    }

    fn write_control_node(
        &mut self,
        keyword: &str,
        membership: &super::Membership,
        prefix: &super::ControlNodePrefix,
        declaration: Option<&Node<super::UsageDeclaration>>,
        body: &FirstMergeBody,
    ) -> io::Result<()> {
        self.writer.write_char('(')?;
        self.writer.write_str(keyword)?;
        if let Some(visibility) = membership.visibility {
            write!(
                self.writer,
                " (visibility {} ",
                visibility_name(Some(visibility))
            )?;
            write_span(self.writer, &membership.span)?;
            self.writer.write_char(')')?;
        }
        self.writer.write_char(' ')?;
        self.write_control_node_prefix(prefix)?;
        self.writer.write_str(" (declaration ")?;
        self.write_control_node_declaration(declaration)?;
        self.writer.write_str(") ")?;
        self.write_first_merge_body(body)?;
        self.writer.write_char(')')
    }

    fn write_then_action(&mut self, action: &super::ThenAction) -> io::Result<()> {
        match &action.target {
            super::ThenTarget::Merge(merge) => {
                self.writer.write_str("(then-control ")?;
                self.write_control_node(
                    "merge",
                    &merge.value.membership,
                    &merge.value.prefix,
                    merge.value.declaration.as_ref(),
                    &merge.value.body,
                )?;
                self.writer.write_char(')')
            }
            super::ThenTarget::Fork(fork) => {
                self.writer.write_str("(then-control ")?;
                self.write_control_node(
                    "fork",
                    &fork.value.membership,
                    &fork.value.prefix,
                    fork.value.declaration.as_ref(),
                    &fork.value.body,
                )?;
                self.writer.write_char(')')
            }
            super::ThenTarget::Decide(decision) => {
                self.writer.write_str("(then-control ")?;
                self.write_control_node(
                    "decide",
                    &decision.value.membership,
                    &decision.value.prefix,
                    decision.value.declaration.as_ref(),
                    &decision.value.body,
                )?;
                self.writer.write_char(')')
            }
            super::ThenTarget::Join(join) => {
                self.writer.write_str("(then-control ")?;
                self.write_control_node(
                    "join",
                    &join.value.membership,
                    &join.value.prefix,
                    join.value.declaration.as_ref(),
                    &join.value.body,
                )?;
                self.writer.write_char(')')
            }
            super::ThenTarget::If(if_stmt) => {
                self.writer.write_str("(then-if ")?;
                self.write_if_stmt(&if_stmt.value)?;
                self.writer.write_char(')')
            }
            super::ThenTarget::While(member) => {
                self.writer.write_str("(then-while ")?;
                self.write_loop_node(
                    "while-loop",
                    &member.value.prefix,
                    Some(&member.value.condition),
                    &member.value.body,
                    member.value.until.as_ref(),
                )?;
                self.writer.write_char(')')
            }
            super::ThenTarget::Loop(member) => {
                self.writer.write_str("(then-loop ")?;
                self.write_loop_node(
                    "loop",
                    &member.value.prefix,
                    None,
                    &member.value.body,
                    member.value.until.as_ref(),
                )?;
                self.writer.write_char(')')
            }
            super::ThenTarget::For(for_loop) => {
                self.writer.write_str("(then-for ")?;
                self.write_for_loop(&for_loop.value)?;
                self.writer.write_char(')')
            }
            // Retain the established compact projection for unrelated alternatives while matching
            // them explicitly: a new target variant must decide whether it is a control node.
            super::ThenTarget::Action(action) => {
                if action.value.accept.is_some() {
                    self.writer.write_str("(then-action ")?;
                    self.write_action_usage(&action.value)?;
                    self.writer.write_char(')')
                } else {
                    self.writer.write_str("(then-action)")
                }
            }
            super::ThenTarget::Perform(_)
            | super::ThenTarget::Accept(_)
            | super::ThenTarget::Send(_)
            | super::ThenTarget::Feature(_) => self.writer.write_str("(then-action)"),
        }
    }

    /// The complete semantic shape of `IfNode`, including the two distinct grammatical branch
    /// spellings. A `then if` succession owns this same node, so this writer is shared rather than
    /// maintaining a compact target-specific marker that would hide its condition or members.
    fn write_if_stmt(&mut self, if_stmt: &super::IfStmt) -> io::Result<()> {
        self.writer.write_str("(if (condition ")?;
        self.write_expression(&if_stmt.condition)?;
        self.writer.write_str(") (then ")?;
        self.write_action_branch_body(&if_stmt.then_body)?;
        self.writer.write_str(") (else ")?;
        if let Some(else_body) = &if_stmt.else_body {
            self.write_action_branch_body(else_body)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str("))")
    }

    fn write_action_branch_body(&mut self, branch: &super::ActionBranchBody) -> io::Result<()> {
        match branch {
            super::ActionBranchBody::Braced(body) => self.write_action_body(body),
            super::ActionBranchBody::Shorthand(member) => {
                self.writer.write_str("(body shorthand ")?;
                self.write_first_merge_member(&member.value, &member.span)?;
                self.writer.write_char(')')
            }
        }
    }

    fn write_for_loop(&mut self, for_loop: &super::ForLoop) -> io::Result<()> {
        self.writer.write_str("(for-loop (prefix ")?;
        self.write_action_node_prefix(&for_loop.prefix)?;
        self.writer.write_str(") (variable ")?;
        self.write_for_variable_declaration(&for_loop.variable.value)?;
        self.writer.write_str(") (in ")?;
        self.write_expression(&for_loop.in_parameter.expression)?;
        self.writer.write_str(") ")?;
        self.write_action_body_parameter(&for_loop.body)?;
        self.writer.write_char(')')
    }

    /// Projection of `ActionNodePrefix`, shared by loop/while now and intentionally ready for
    /// the sibling `ForLoopNode` migration. It names both the occurrence-prefix slots and the
    /// complete optional action usage declaration, so a snapshot can distinguish a bare loop
    /// from `ref action step : Step loop ...`.
    fn write_action_node_prefix(&mut self, prefix: &super::ActionNodePrefix) -> io::Result<()> {
        self.writer.write_str("(action-node-prefix ")?;
        self.write_occurrence_usage_prefix(&prefix.occurrence_prefix)?;
        self.writer.write_char(' ')?;
        self.write_action_node_declaration(prefix.action_declaration.as_ref())?;
        self.writer.write_char(')')
    }

    fn write_action_node_declaration(
        &mut self,
        declaration: Option<&Node<super::ActionNodeUsageDeclaration>>,
    ) -> io::Result<()> {
        self.writer.write_str("(action-declaration ")?;
        let Some(declaration) = declaration else {
            return self.writer.write_str("none)");
        };
        let Some(declaration) = declaration.value.declaration.as_ref() else {
            return self.writer.write_str("bare)");
        };
        self.write_usage_declaration(&declaration.value)?;
        self.writer.write_char(')')
    }

    /// Semantic projection for the grammar-owned `UsageDeclaration` header shared by action
    /// nodes and the declared-action branch of `PerformActionUsageDeclaration`.
    fn write_usage_declaration(&mut self, declaration: &super::UsageDeclaration) -> io::Result<()> {
        self.writer.write_str("(name ")?;
        self.write_optional_name(declaration.identification.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(declaration.identification.short_name)?;
        self.writer.write_str(") (typing ")?;
        if let Some(typing) = &declaration.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(declaration.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&declaration.multiplicity_modifiers)?;
        self.writer.write_str(" (subsets ")?;
        if let Some((subsets, value)) = &declaration.subsets {
            self.write_subsetting(&subsets.value)?;
            self.writer.write_str(" (value ")?;
            if let Some(value) = value {
                self.write_expression(value)?;
            } else {
                self.writer.write_str("none")?;
            }
            self.writer.write_char(')')?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_optional_subsetting("redefines", declaration.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("references", &declaration.references)?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("crosses", &declaration.crosses)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("intersects", declaration.intersects.as_ref())
    }

    fn write_for_variable_declaration(
        &mut self,
        declaration: &super::ForVariableDeclaration,
    ) -> io::Result<()> {
        self.writer.write_str("(for-variable (name ")?;
        self.write_optional_name(declaration.identification.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(declaration.identification.short_name)?;
        self.writer.write_str(") (typing ")?;
        if let Some(typing) = &declaration.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(declaration.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&declaration.multiplicity_modifiers)?;
        self.writer.write_str(" (subsets ")?;
        if let Some((subsets, value)) = &declaration.subsets {
            self.write_subsetting(&subsets.value)?;
            self.writer.write_str(" (value ")?;
            if let Some(value) = value {
                self.write_expression(value)?;
            } else {
                self.writer.write_str("none")?;
            }
            self.writer.write_char(')')?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_optional_subsetting("redefines", declaration.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("references", &declaration.references)?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("crosses", &declaration.crosses)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("intersects", declaration.intersects.as_ref())?;
        self.writer.write_char(')')
    }

    fn write_action_body_parameter(&mut self, body: &super::ActionBodyParameter) -> io::Result<()> {
        self.writer.write_str("(body-parameter ")?;
        self.write_action_node_declaration(body.action_declaration.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_action_body(&body.body)?;
        self.writer.write_char(')')
    }

    fn write_loop_node(
        &mut self,
        kind: &str,
        prefix: &super::ActionNodePrefix,
        condition: Option<&Node<Expression>>,
        body: &super::ActionBodyParameter,
        until: Option<&super::UntilParameter>,
    ) -> io::Result<()> {
        self.writer.write_char('(')?;
        self.writer.write_str(kind)?;
        self.writer.write_str(" (prefix ")?;
        self.write_action_node_prefix(prefix)?;
        self.writer.write_str(") (condition ")?;
        if let Some(condition) = condition {
            self.write_expression(condition)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_action_body_parameter(body)?;
        self.writer.write_str(" (until ")?;
        if let Some(until) = until {
            self.write_expression(&until.expression)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str("))")
    }

    fn write_extended_usage(&mut self, usage: &super::ExtendedUsage) -> io::Result<()> {
        self.writer.write_str("(extended-usage (visibility ")?;
        self.writer
            .write_str(visibility_name(usage.membership.visibility))?;
        self.writer.write_str(") (prefix ")?;
        match &usage.prefix {
            super::UnextendedUsagePrefix::End(end) => {
                self.writer.write_str("(end (cross ")?;
                match &end.cross {
                    Some(cross) => {
                        self.writer.write_char('(')?;
                        self.write_basic_usage_prefix(&cross.value.prefix)?;
                        self.writer.write_char(' ')?;
                        self.write_usage_declaration(&cross.value.declaration.value)?;
                        self.writer.write_char(')')?;
                    }
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_str("))")?;
            }
            super::UnextendedUsagePrefix::Basic(basic) => self.write_basic_usage_prefix(basic)?,
        }
        self.writer.write_str(") (extensions")?;
        for keyword in &usage.extension_keywords {
            self.writer.write_char(' ')?;
            self.write_reference(keyword.value.annotation)?;
        }
        self.writer.write_str(") (declaration ")?;
        self.write_usage_declaration(&usage.declaration.value)?;
        self.writer.write_str(") (value ")?;
        match &usage.value {
            Some(value) => self.write_feature_value(&value.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_ref_body(&usage.body)?;
        self.writer.write_char(')')
    }

    fn write_extended_definition(
        &mut self,
        definition: &super::ExtendedDefinition,
    ) -> io::Result<()> {
        self.writer.write_str("(extended-def (prefix-keywords (")?;
        let mut first_keyword = true;
        for keyword in &definition.prefix_keywords {
            if !first_keyword {
                self.writer.write_char(' ')?;
            }
            first_keyword = false;
            self.write_reference(keyword.value.reference)?;
        }
        self.writer.write_str(")) (definition-prefix ")?;
        match definition
            .definition_prefix
            .as_ref()
            .map(|prefix| prefix.value)
        {
            Some(super::DefinitionPrefix::Abstract) => self.writer.write_str("abstract")?,
            Some(super::DefinitionPrefix::Variation) => self.writer.write_str("variation")?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(definition.identification.short_name)?;
        write!(
            self.writer,
            ") (visibility {}) (specializes ",
            visibility_name(definition.membership.visibility)
        )?;
        if let Some(specializes) = &definition.specializes {
            self.write_typing(&specializes.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_package_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_action_definition(&mut self, definition: &super::ActionDef) -> io::Result<()> {
        self.writer.write_str("(action-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_definition_modifiers(definition.definition_prefix.as_ref())?;
        self.writer.write_str(") (specializes ")?;
        if let Some(specializes) = &definition.specializes {
            self.write_typing(&specializes.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_action_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_action_body(&mut self, body: &super::ActionDefBody) -> io::Result<()> {
        match body {
            super::ActionDefBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::ActionDefBody::Brace {
                elements, close, ..
            } => {
                self.open_brace_body(Some(close))?;
                for element in elements {
                    self.writer.write_char(' ')?;
                    self.write_first_merge_member(&element.value, &element.span)?;
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_first_merge_body(&mut self, body: &FirstMergeBody) -> io::Result<()> {
        match body {
            FirstMergeBody::Semicolon { semicolon_span } => {
                // The semicolon spelling had no span at all while this scope owned its own body
                // enum, so this projected a bare `(body semicolon)` and a consumer could not
                // locate the terminator. The shared `Body` keeps the token.
                self.writer.write_str("(body semicolon (span ")?;
                write_span(self.writer, semicolon_span)?;
                self.writer.write_str("))")
            }
            FirstMergeBody::Brace {
                open_span,
                elements,
                close,
            } => {
                // No `(span ...)` for the body as a whole: it was a second representation of the
                // extent the two delimiter spans already give, and it is gone with the `Node`
                // wrapper that carried it.
                self.writer.write_str("(body brace (open-brace ")?;
                write_span(self.writer, open_span)?;
                self.writer.write_str(") (members")?;
                for element in elements {
                    self.writer.write_char(' ')?;
                    match &element.value {
                        FirstMergeBodyElement::Member(member) => {
                            self.write_first_merge_member(&member.value, &member.span)?;
                        }
                        FirstMergeBodyElement::Unsupported(unsupported) => {
                            self.write_unsupported(&unsupported.value, &unsupported.span)?;
                        }
                        FirstMergeBodyElement::Error(error) => {
                            self.write_malformed(&error.value, &element.span)?;
                        }
                    }
                }
                match close {
                    BodyClose::Authored { span } => {
                        self.writer.write_str(") (close-brace ")?;
                        write_span(self.writer, span)?;
                    }
                    BodyClose::MissingAtEndOfInput { at } => {
                        self.writer
                            .write_str(") (close-brace (missing-at-end-of-input ")?;
                        write_span(self.writer, at)?;
                        self.writer.write_char(')')?;
                    }
                }
                self.writer.write_str("))")
            }
        }
    }

    fn write_calc_definition(&mut self, definition: &super::CalcDef) -> io::Result<()> {
        self.writer.write_str("(calc-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") ")?;
        self.write_calc_def_body(&definition.body)?;
        self.writer.write_char(')')
    }

    /// A calculation body's members.
    ///
    /// `CalculationBodyItem = ActionBodyItem | ReturnParameterMember`, and the action half used to
    /// be shredded into invented keyword-named features, so a marker for the definition as a whole
    /// could not show whether a member survived at all. Action members reuse the exhaustive
    /// `ActionDefBodyElement` writer rather than restating it.
    /// A KerML classifier declaration and its body.
    ///
    /// Spelled twice, in two different shapes, neither of which projected the body -- so every
    /// member of a `struct`/`classifier`/`datatype`/... was invisible, including a part usage,
    /// which this scope silently shredded into two bare expressions until it gained an arm.
    fn write_kerml_classifier(
        &mut self,
        declaration: &super::KermlClassifierDecl,
    ) -> io::Result<()> {
        self.writer.write_str("(kerml-classifier (keyword ")?;
        self.writer.write_str(declaration.keyword.as_str())?;
        write!(
            self.writer,
            ") (abstract {}) (name ",
            declaration.is_abstract
        )?;
        self.write_optional_name(declaration.identification.name)?;
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(declaration.multiplicity.as_ref())?;
        self.writer.write_str(") (specializes ")?;
        match &declaration.specializes {
            Some(typing) => self.write_typing(&typing.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (conjugates ")?;
        match &declaration.conjugates {
            Some(conjugation) => {
                self.writer.write_str(match conjugation.value.spelling {
                    super::ConjugationSpelling::Keyword => "(keyword ",
                    super::ConjugationSpelling::Operator => "(operator ",
                })?;
                self.write_reference(conjugation.value.target)?;
                self.writer.write_char(')')?;
            }
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_calc_def_body(&declaration.body)?;
        self.writer.write_char(')')
    }

    /// A KerML feature member with its ordered `FeatureRelationshipPart*` tail.
    ///
    /// This names each relationship alternative and streams targets in source
    /// order, making repeated and interleaved parts observable in snapshots.
    fn write_kerml_feature(&mut self, feature: &super::KermlFeature) -> io::Result<()> {
        self.writer.write_str("(kerml-feature ")?;
        self.write_kerml_feature_prefix(&feature.prefix)?;
        self.writer.write_str(" (kind ")?;
        match &feature.kind {
            Some(kind) => self.writer.write_str(kind.value.as_str())?,
            None => self.writer.write_str("none")?,
        }
        write!(
            self.writer,
            ") (member {}) (all {}) (name ",
            feature.is_member, feature.is_all
        )?;
        self.write_usage_declaration_name(feature.name)?;
        self.writer.write_str(") ")?;
        if let Some(short_name) = feature.short_name {
            self.writer.write_str("(short-name ")?;
            self.write_usage_declaration_name(Some(short_name))?;
            self.writer.write_str(") ")?;
        }
        self.write_feature_specializations(&feature.specializations)?;
        self.writer.write_str(" (multiplicity ")?;
        self.write_multiplicity_clause(feature.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&feature.multiplicity_modifiers)?;
        if let Some(conjugation) = &feature.conjugates {
            self.write_kerml_feature_conjugation(&conjugation.value)?;
        }
        self.write_kerml_feature_relationships(&feature.relationship_parts)?;
        self.writer.write_str(" (value ")?;
        if let Some(value) = &feature.value {
            self.write_feature_value(&value.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_calc_def_body(&feature.body)?;
        self.writer.write_char(')')
    }

    fn write_kerml_feature_conjugation(
        &mut self,
        conjugation: &super::Conjugation,
    ) -> io::Result<()> {
        self.writer.write_str(match conjugation.spelling {
            super::ConjugationSpelling::Keyword => " (conjugates (keyword ",
            super::ConjugationSpelling::Operator => " (conjugates (operator ",
        })?;
        self.write_reference(conjugation.target)?;
        self.writer.write_str("))")
    }

    fn write_kerml_feature_relationships(
        &mut self,
        parts: &[Node<super::FeatureRelationshipPart>],
    ) -> io::Result<()> {
        self.writer.write_str(" (relationships")?;
        for part in parts {
            self.writer.write_char(' ')?;
            match &part.value {
                super::FeatureRelationshipPart::TypeRelationship(relationship) => {
                    self.writer.write_str("(type-relationship (keyword ")?;
                    self.writer.write_str(relationship.value.keyword.as_str())?;
                    self.writer.write_str(") (targets")?;
                    for target in &relationship.value.targets {
                        self.writer.write_char(' ')?;
                        self.write_reference(*target)?;
                    }
                    self.writer.write_str("))")?;
                }
                super::FeatureRelationshipPart::Chaining { target } => {
                    self.writer.write_str("(chains ")?;
                    self.write_reference(*target)?;
                    self.writer.write_char(')')?;
                }
                super::FeatureRelationshipPart::Inverting { target } => {
                    self.writer.write_str("(inverse-of ")?;
                    self.write_reference(*target)?;
                    self.writer.write_char(')')?;
                }
                super::FeatureRelationshipPart::TypeFeaturing(featuring) => {
                    self.writer.write_str("(featured-by")?;
                    for target in &featuring.value.targets {
                        self.writer.write_char(' ')?;
                        self.write_reference(*target)?;
                    }
                    self.writer.write_char(')')?;
                }
            }
        }
        self.writer.write_char(')')
    }

    /// Ordered KerML `FeatureSpecialization` alternatives as `(specializations ...)`.
    fn write_feature_specializations(
        &mut self,
        specializations: &[super::FeatureSpecialization],
    ) -> io::Result<()> {
        self.writer.write_str("(specializations")?;
        for specialization in specializations {
            self.writer.write_char(' ')?;
            match specialization {
                super::FeatureSpecialization::Typing(typing) => {
                    self.writer.write_str("(typing ")?;
                    self.write_typing(&typing.value)?;
                    self.writer.write_char(')')?;
                }
                super::FeatureSpecialization::Subsetting {
                    relationship,
                    value,
                } => {
                    self.writer.write_str("(subsetting ")?;
                    self.write_subsetting(&relationship.value)?;
                    self.writer.write_str(" (value ")?;
                    if let Some(value) = value {
                        self.write_expression(value)?;
                    } else {
                        self.writer.write_str("none")?;
                    }
                    self.writer.write_str("))")?;
                }
                super::FeatureSpecialization::ReferenceSubsetting(relationship) => {
                    self.writer.write_str("(reference-subsetting ")?;
                    self.write_single_target_subsetting("references", relationship)?;
                    self.writer.write_char(')')?;
                }
                super::FeatureSpecialization::CrossSubsetting(relationship) => {
                    self.writer.write_str("(cross-subsetting ")?;
                    self.write_single_target_subsetting("crosses", relationship)?;
                    self.writer.write_char(')')?;
                }
                super::FeatureSpecialization::Redefinition(relationship) => {
                    self.writer.write_str("(redefinition ")?;
                    self.write_subsetting(&relationship.value)?;
                    self.writer.write_char(')')?;
                }
            }
        }
        self.writer.write_char(')')
    }

    fn write_kerml_connector(&mut self, connector: &super::KermlConnectorMember) -> io::Result<()> {
        use super::KermlConnectorForm;

        write!(
            self.writer,
            "(kerml-connector (visibility {}) (member {}) (all {}) ",
            visibility_name(connector.membership.visibility),
            connector.member_span.is_some(),
            connector.is_all,
        )?;
        self.write_kerml_feature_prefix(&connector.prefix)?;
        self.writer.write_str(" (name ")?;
        self.write_optional_name(connector.identification.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(connector.identification.short_name)?;
        self.writer.write_str(") ")?;
        self.write_feature_specializations(&connector.specializations)?;
        self.writer.write_str(" (multiplicity ")?;
        self.write_multiplicity_clause(connector.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&connector.multiplicity_modifiers)?;
        if let Some(conjugation) = &connector.conjugates {
            self.write_kerml_feature_conjugation(&conjugation.value)?;
        }
        self.write_kerml_feature_relationships(&connector.relationship_parts)?;
        match &connector.form {
            KermlConnectorForm::Feature { value } => {
                self.writer.write_str(" (feature (value ")?;
                if let Some(value) = value {
                    self.write_feature_value(&value.value)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str("))")?;
            }
            KermlConnectorForm::Binary {
                from_span,
                from,
                to,
                ..
            } => {
                write!(
                    self.writer,
                    " (binary (from-keyword {}) (from ",
                    from_span.is_some()
                )?;
                self.write_kerml_connector_end(&from.value)?;
                self.writer.write_str(") (to ")?;
                self.write_kerml_connector_end(&to.value)?;
                self.writer.write_str("))")?;
            }
            KermlConnectorForm::Nary {
                first,
                second,
                remaining,
                ..
            } => {
                self.writer.write_str(" (nary ")?;
                self.write_kerml_connector_end(&first.value)?;
                for member in std::iter::once(second).chain(remaining) {
                    self.writer.write_char(' ')?;
                    self.write_kerml_connector_end(&member.end.value)?;
                }
                self.writer.write_char(')')?;
            }
        }
        self.writer.write_char(' ')?;
        self.write_calc_def_body(&connector.body)?;
        self.writer.write_char(')')
    }

    /// The complete KerML `FeaturePrefix` in its grammar-owned shape. This makes a directed
    /// keyword-less Feature distinct from the SysML-only `InOutDecl` surface, while preserving
    /// every mutually-exclusive prefix slot in semantic snapshots.
    fn write_kerml_feature_prefix(&mut self, prefix: &super::FeaturePrefix) -> io::Result<()> {
        self.writer.write_str("(prefix (head ")?;
        match &prefix.head {
            super::FeaturePrefixHead::Basic(basic) => {
                self.writer.write_str("basic) (direction ")?;
                self.write_direction(basic.direction.as_ref().map(|direction| direction.value))?;
                write!(
                    self.writer,
                    ") (derived {}) (abstract {}) (portion ",
                    basic.derived_span.is_some(),
                    basic.abstract_span.is_some()
                )?;
                match basic.portioning.as_ref().map(|portion| portion.value) {
                    Some(super::FeaturePortionKind::Composite) => {
                        self.writer.write_str("composite")?
                    }
                    Some(super::FeaturePortionKind::Portion) => self.writer.write_str("portion")?,
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_str(") (variability ")?;
                match basic
                    .variability
                    .as_ref()
                    .map(|variability| variability.value)
                {
                    Some(super::FeatureVariability::Var) => self.writer.write_str("var")?,
                    Some(super::FeatureVariability::Const) => self.writer.write_str("const")?,
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_char(')')?;
            }
            super::FeaturePrefixHead::End { prefix, cross } => {
                write!(
                    self.writer,
                    "end) (constant {}) (cross {})",
                    prefix.constant_span.is_some(),
                    if cross.is_some() { "present" } else { "none" }
                )?;
            }
        }
        self.writer.write_str(" (metadata")?;
        for keyword in &prefix.metadata_keywords {
            self.writer.write_char(' ')?;
            self.write_reference(keyword.value.annotation)?;
        }
        self.writer.write_str("))")
    }

    /// `ConstraintDefBody`, with its members.
    ///
    /// `ConstraintDefinition` and `ConstraintUsage` own a `CalculationBody`, and no scope that
    /// owns one was projected here at all -- so a `constraint def` was a leaf however much it
    /// declared. Exhaustive, so a new member of this scope is a compile error here.
    fn write_constraint_def_body(&mut self, body: &super::ConstraintDefBody) -> io::Result<()> {
        match body {
            super::ConstraintDefBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::ConstraintDefBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        super::ConstraintDefBodyElement::Dependency(dependency) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_dependency(&dependency.value)?;
                        }
                        super::ConstraintDefBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        super::ConstraintDefBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        super::ConstraintDefBodyElement::MetadataKeywordUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_keyword_usage(&member.value)?;
                        }
                        super::ConstraintDefBodyElement::AliasDef(alias) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_alias_definition(&alias.value)?;
                        }
                        super::ConstraintDefBodyElement::AttributeUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_usage(&usage.value)?;
                        }
                        super::ConstraintDefBodyElement::PartUsage(member) => {
                            self.write_part_usage_member(&mut first, &member.value)?;
                        }
                        super::ConstraintDefBodyElement::Expression(expression) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_expression(expression)?;
                        }
                        super::ConstraintDefBodyElement::ReturnExpression(expression) => {
                            self.write_item_prefix(&mut first)?;
                            self.writer.write_str("(return-expression ")?;
                            self.write_expression(expression)?;
                            self.writer.write_char(')')?;
                        }
                        super::ConstraintDefBodyElement::InOutDecl(_member) => {
                            self.write_marker(&mut first, "in-out-declaration")?;
                        }
                        super::ConstraintDefBodyElement::Constraint(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_constraint_usage(&usage.value)?;
                        }
                        super::ConstraintDefBodyElement::FeatureDecl(_member) => {
                            self.write_marker(&mut first, "default-reference-usage")?;
                        }
                        super::ConstraintDefBodyElement::RequireConstraint(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_require_constraint(&member.value)?;
                        }
                        // Projected exactly as the calculation scope projects its own
                        // `ReturnParameterMember`; the two scopes share the node.
                        super::ConstraintDefBodyElement::ReturnDecl(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_return_declaration(&member.value)?;
                        }
                        super::ConstraintDefBodyElement::ActionMember(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_first_merge_member(&member.value, &member.span)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_require_constraint(
        &mut self,
        constraint: &super::RequireConstraint,
    ) -> io::Result<()> {
        self.writer.write_str("(require-constraint (kind ")?;
        self.writer.write_str(if constraint.is_assume {
            "assume"
        } else {
            "require"
        })?;
        self.writer.write_str(") (constraint-keyword ")?;
        write!(self.writer, "{}", constraint.has_constraint_keyword)?;
        self.writer.write_str(") (name ")?;
        self.write_optional_name(constraint.name)?;
        self.writer.write_str(") (target ")?;
        match constraint.target {
            Some(target) => self.write_reference(target)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_feature_specializations(&constraint.specializations)?;
        // Written only when present, so existing members keep their projection.
        if !constraint.extension_keywords.is_empty() {
            self.write_extension_keywords(&constraint.extension_keywords)?;
        }
        self.writer.write_str(" (value ")?;
        match &constraint.value {
            Some(value) => self.write_feature_value(&value.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_char(')')?;
        self.writer.write_char(' ')?;
        self.write_constraint_def_body(&constraint.body)?;
        self.writer.write_char(')')
    }

    /// `ConstraintDefinition = … DefinitionDeclaration CalculationBody` (SysML BNF 1379).
    fn write_constraint_definition(&mut self, definition: &super::ConstraintDef) -> io::Result<()> {
        self.writer.write_str("(constraint-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") (specializes ")?;
        match &definition.specializes {
            Some(typing) => self.write_typing(&typing.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_constraint_def_body(&definition.body)?;
        self.writer.write_char(')')
    }

    /// `ConstraintUsage = OccurrenceUsagePrefix 'constraint' ConstraintUsageDeclaration
    /// CalculationBody` (SysML BNF 1382).
    fn write_constraint_usage(&mut self, usage: &super::ConstraintUsage) -> io::Result<()> {
        self.writer.write_str("(constraint-usage ")?;
        self.write_occurrence_usage_prefix(&usage.prefix)?;
        self.writer.write_str(" (declaration-name ")?;
        self.write_usage_declaration_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        // One type keeps the compact `(type <ref>)` projection. Several are written as the
        // whole relationship, so every target is part of the AST contract.
        self.writer.write_str(") (type ")?;
        match &usage.typing {
            Some(typing) if typing.value.target.len() > 1 => self.write_typing(&typing.value)?,
            Some(typing) => match typing.value.target.first() {
                Some(reference) => self.write_reference(*reference)?,
                None => self.writer.write_str("none")?,
            },
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        if !usage.references.is_empty() {
            self.write_single_target_subsettings("references", &usage.references)?;
            self.writer.write_char(' ')?;
        }
        self.write_constraint_def_body(&usage.body)?;
        self.writer.write_char(')')
    }

    /// `CalculationUsage = OccurrenceUsagePrefix 'calc' ActionUsageDeclaration CalculationBody`
    /// (SysML BNF 1354).
    ///
    fn write_calculation_usage(&mut self, usage: &super::CalcUsage) -> io::Result<()> {
        self.writer.write_str("(calc-usage (name ")?;
        self.write_optional_name(usage.identification.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.identification.short_name)?;
        self.writer.write_str(") ")?;
        self.write_occurrence_usage_prefix(&usage.prefix)?;
        self.writer.write_str(" (typing ")?;
        match &usage.typing {
            Some(typing) => self.write_typing(&typing.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&usage.multiplicity_modifiers)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_str(" (redefines")?;
        match &usage.redefines {
            Some(targets) => {
                for target in targets {
                    self.writer.write_char(' ')?;
                    self.write_reference(*target)?;
                }
            }
            None => self.writer.write_str(" none")?,
        }
        self.writer.write_str(") (value ")?;
        match &usage.value {
            Some(value) => self.write_feature_value(&value.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        if !usage.references.is_empty() {
            self.write_single_target_subsettings("references", &usage.references)?;
            self.writer.write_char(' ')?;
        }
        self.write_calc_def_body(&usage.body)?;
        self.writer.write_char(')')
    }

    fn write_calc_def_body(&mut self, body: &super::CalcDefBody) -> io::Result<()> {
        match body {
            super::CalcDefBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::CalcDefBody::Brace {
                elements, close, ..
            } => self.write_calc_body_elements(elements, Some(close)),
        }
    }

    /// The brace form of a calculation body: `(body brace <member>*)`. Shared with a body
    /// expression's members, which are the same `FunctionBodyPart` items; `close` is `None` there
    /// because a body expression is not a declaration body.
    fn write_calc_body_elements(
        &mut self,
        elements: &[Node<super::CalcDefBodyElement>],
        close: Option<&BodyClose>,
    ) -> io::Result<()> {
        let mut first = self.open_brace_body(close)?;
        for element in elements {
            match &element.value {
                super::CalcDefBodyElement::Dependency(dependency) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_dependency(&dependency.value)?;
                }
                super::CalcDefBodyElement::Error(error) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_malformed(&error.value, &element.span)?;
                }
                super::CalcDefBodyElement::Annotating(member) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_annotating_member(member)?;
                }
                super::CalcDefBodyElement::MetadataKeywordUsage(usage) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_metadata_keyword_usage(&usage.value)?;
                }
                super::CalcDefBodyElement::Package(member) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_package(&member.package.value)?;
                }
                super::CalcDefBodyElement::LibraryPackage(member) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_library_package(&member.package.value)?;
                }
                super::CalcDefBodyElement::ActionMember(member) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_first_merge_member(&member.value, &member.span)?;
                }
                super::CalcDefBodyElement::KermlRelationship(relationship) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_kerml_relationship(&relationship.value)?;
                }
                super::CalcDefBodyElement::KermlFeature(member) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_kerml_feature(&member.value)?;
                }
                super::CalcDefBodyElement::Invariant(_member) => {
                    self.write_marker(&mut first, "invariant")?;
                }
                super::CalcDefBodyElement::Connector(member) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_kerml_connector(&member.value)?;
                }
                super::CalcDefBodyElement::Binding(member) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_bind(&member.value)?;
                }
                super::CalcDefBodyElement::Succession(member) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_kerml_succession(&member.value)?;
                }
                super::CalcDefBodyElement::FlowUsage(member) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_flow_usage(&member.value)?;
                }
                super::CalcDefBodyElement::Import(import) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_import(&import.value)?;
                }
                super::CalcDefBodyElement::AliasDef(alias) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_alias_definition(&alias.value)?;
                }
                super::CalcDefBodyElement::AttributeUsage(usage) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_attribute_usage(&usage.value)?;
                }
                super::CalcDefBodyElement::AssertConstraint(constraint) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_assert_constraint(&constraint.value)?;
                }
                super::CalcDefBodyElement::KermlClassifier(declaration) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_kerml_classifier(&declaration.value)?;
                }
                super::CalcDefBodyElement::DefaultReferenceUsage(member) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_default_reference_usage(&member.value)?;
                }
                super::CalcDefBodyElement::ReturnDecl(member) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_return_declaration(&member.value)?;
                }
                super::CalcDefBodyElement::Expression(expression) => {
                    self.write_item_prefix(&mut first)?;
                    self.writer.write_str("(expression ")?;
                    self.write_expression(expression)?;
                    self.writer.write_char(')')?;
                }
                super::CalcDefBodyElement::ReturnExpression(expression) => {
                    self.write_item_prefix(&mut first)?;
                    self.writer.write_str("(return-expression ")?;
                    self.write_expression(expression)?;
                    self.writer.write_char(')')?;
                }
                super::CalcDefBodyElement::CalcUsage(member) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_calculation_usage(&member.value)?;
                }
                super::CalcDefBodyElement::CalcDef(_member) => {
                    self.write_marker(&mut first, "calc-def")?;
                }
                super::CalcDefBodyElement::PartUsage(member) => {
                    self.write_part_usage_member(&mut first, &member.value)?;
                }
            }
        }
        self.writer.write_char(')')
    }

    fn write_first_merge_member(
        &mut self,
        member: &ActionDefBodyElement,
        span: &Span,
    ) -> io::Result<()> {
        match member {
            ActionDefBodyElement::PartDef(member) => self.write_part_definition(&member.value),
            ActionDefBodyElement::ItemDef(member) => self.write_item_definition(&member.value),
            ActionDefBodyElement::ViewDef(member) => self.write_view_definition(&member.value),
            ActionDefBodyElement::RenderingDef(member) => {
                self.write_rendering_definition(&member.value)
            }
            ActionDefBodyElement::ViewpointDef(member) => {
                self.write_viewpoint_definition(&member.value)
            }
            ActionDefBodyElement::CaseUsage(member) => self.write_case_usage(&member.value),
            ActionDefBodyElement::AnalysisCaseUsage(member) => {
                self.write_analysis_case_usage(&member.value)
            }
            ActionDefBodyElement::VerificationCaseUsage(member) => {
                self.write_verification_case_usage(&member.value)
            }
            ActionDefBodyElement::UseCaseUsage(member) => self.write_use_case_usage(&member.value),
            ActionDefBodyElement::ExtendedDefinition(member) => {
                self.write_extended_definition(&member.value)
            }
            ActionDefBodyElement::ExtendedUsage(member) => self.write_extended_usage(&member.value),
            ActionDefBodyElement::Error(error) => self.write_malformed(&error.value, span),
            ActionDefBodyElement::Import(import) => self.write_import(&import.value),
            ActionDefBodyElement::InOutDecl(declaration) => {
                self.writer.write_str("(in-out ")?;
                // Written only when authored, so undecorated parameters keep their projection.
                if let Some(visibility) = declaration.value.membership.visibility {
                    write!(self.writer, "(visibility {visibility:?}) ")?;
                }
                self.writer.write_str("(direction ")?;
                match declaration.value.direction {
                    InOut::In => self.writer.write_str("in")?,
                    InOut::Out => self.writer.write_str("out")?,
                    InOut::InOut => self.writer.write_str("inout")?,
                }
                self.writer.write_str(") (kind ")?;
                match &declaration.value.kind {
                    Some(kind) => match kind.value {
                        crate::ast::InOutDeclKind::Action => {
                            self.writer.write_str("(action ")?;
                            write_span(self.writer, &kind.span)?;
                            self.writer.write_char(')')?;
                        }
                    },
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_str(") (reference ")?;
                self.writer.write_str(if declaration.value.is_reference {
                    "true"
                } else {
                    "false"
                })?;
                self.writer.write_str(") (declaration ")?;
                self.write_usage_declaration_name(declaration.value.name)?;
                self.writer.write_str(") (short-name ")?;
                self.write_optional_name(declaration.value.short_name)?;
                self.writer.write_str(") (subsets ")?;
                match &declaration.value.subsets {
                    Some(subsets) => self.write_subsetting(&subsets.value)?,
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_str(") (type ")?;
                if let Some(reference) = declaration.value.type_name {
                    self.write_reference(reference)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str(") (multiplicity ")?;
                self.write_multiplicity_clause(declaration.value.multiplicity.as_ref())?;
                self.writer.write_str(") ")?;
                self.write_multiplicity_modifiers(&declaration.value.multiplicity_modifiers)?;
                self.writer.write_char(' ')?;
                self.write_optional_subsetting("redefines", declaration.value.redefines.as_ref())?;
                self.writer.write_str(" (value ")?;
                if let Some(value) = &declaration.value.value {
                    self.write_feature_value(&value.value)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str(")")?;
                if let super::ActionDefBody::Brace {
                    elements, close, ..
                } = &declaration.value.body
                {
                    self.writer.write_char(' ')?;
                    self.open_brace_body(Some(close))?;
                    for element in elements {
                        self.writer.write_char(' ')?;
                        self.write_first_merge_member(&element.value, &element.span)?;
                    }
                    self.writer.write_char(')')?;
                }
                self.writer.write_char(' ')?;
                write_span(self.writer, span)?;
                self.writer.write_char(')')
            }
            ActionDefBodyElement::Package(member) => self.write_package(&member.value),
            ActionDefBodyElement::LibraryPackage(member) => {
                self.write_library_package(&member.value)
            }
            ActionDefBodyElement::Annotating(member) => self.write_annotating_member(member),
            ActionDefBodyElement::MetadataKeywordUsage(usage) => {
                self.write_metadata_keyword_usage(&usage.value)
            }
            ActionDefBodyElement::Dependency(dependency) => {
                self.write_dependency(&dependency.value)
            }
            ActionDefBodyElement::MetadataUsage(usage) => self.write_metadata_usage(&usage.value),
            ActionDefBodyElement::RefDecl(declaration) => {
                self.write_ref_declaration(&declaration.value)
            }
            ActionDefBodyElement::Perform(perform) => self.write_perform(&perform.value),
            ActionDefBodyElement::Bind(_bind) => self.writer.write_str("(bind)"),
            ActionDefBodyElement::FlowUsage(flow) => self.write_flow_usage(&flow.value),
            ActionDefBodyElement::GuardedSuccession(succession) => {
                self.write_guarded_succession(&succession.value)
            }
            ActionDefBodyElement::FirstStmt(first) => self.write_first_statement(&first.value),
            ActionDefBodyElement::MergeStmt(merge) => self.write_control_node(
                "merge",
                &merge.value.membership,
                &merge.value.prefix,
                merge.value.declaration.as_ref(),
                &merge.value.body,
            ),
            ActionDefBodyElement::DecisionStmt(decision) => self.write_control_node(
                "decide",
                &decision.value.membership,
                &decision.value.prefix,
                decision.value.declaration.as_ref(),
                &decision.value.body,
            ),
            ActionDefBodyElement::JoinStmt(join) => self.write_control_node(
                "join",
                &join.value.membership,
                &join.value.prefix,
                join.value.declaration.as_ref(),
                &join.value.body,
            ),
            ActionDefBodyElement::ForkStmt(fork) => self.write_control_node(
                "fork",
                &fork.value.membership,
                &fork.value.prefix,
                fork.value.declaration.as_ref(),
                &fork.value.body,
            ),
            ActionDefBodyElement::TerminateStmt(terminate) => {
                self.write_terminate_statement(&terminate.value)
            }
            ActionDefBodyElement::WhileStmt(while_stmt) => self.write_loop_node(
                "while-loop",
                &while_stmt.value.prefix,
                Some(&while_stmt.value.condition),
                &while_stmt.value.body,
                while_stmt.value.until.as_ref(),
            ),
            ActionDefBodyElement::LoopStmt(loop_stmt) => self.write_loop_node(
                "loop",
                &loop_stmt.value.prefix,
                None,
                &loop_stmt.value.body,
                loop_stmt.value.until.as_ref(),
            ),
            ActionDefBodyElement::IfStmt(if_stmt) => self.write_if_stmt(&if_stmt.value),
            ActionDefBodyElement::Transition(transition) => {
                self.write_transition(&transition.value)
            }
            ActionDefBodyElement::StateUsage(state) => self.write_state_usage(&state.value),
            ActionDefBodyElement::ActionUsage(usage) => self.write_action_usage(&usage.value),
            ActionDefBodyElement::ViewUsage(view) => self.write_view_usage(&view.value),
            ActionDefBodyElement::PartUsage(part) => self.write_part_usage(&part.value),
            ActionDefBodyElement::ItemUsage(item) => self.write_item_usage(&item.value),
            ActionDefBodyElement::AssertConstraint(constraint) => {
                self.write_assert_constraint(&constraint.value)
            }
            ActionDefBodyElement::ConstraintUsage(constraint) => {
                self.write_constraint_usage(&constraint.value)
            }
            ActionDefBodyElement::OccurrenceUsage(occurrence) => {
                self.writer.write_str("(occurrence-usage ")?;
                self.write_occurrence_usage_prefix(&occurrence.value.prefix)?;
                self.writer.write_char(')')
            }
            ActionDefBodyElement::Assign(assign) => self.write_assign(&assign.value),
            ActionDefBodyElement::ForLoop(for_loop) => self.write_for_loop(&for_loop.value),
            ActionDefBodyElement::ThenAction(action) => self.write_then_action(&action.value),
            ActionDefBodyElement::AttributeUsage(_usage) => {
                self.writer.write_str("(attribute-usage)")
            }
            ActionDefBodyElement::CalcUsage(usage) => self.write_calculation_usage(&usage.value),
            ActionDefBodyElement::ActionDef(_def) => self.writer.write_str("(action-def)"),
            ActionDefBodyElement::DefaultReferenceUsage(usage) => {
                self.write_default_reference_usage(&usage.value)
            }
            ActionDefBodyElement::VariantUsage(usage) => self.write_variant_usage(&usage.value),
        }
    }

    fn write_flow_usage(&mut self, flow: &super::FlowUsage) -> io::Result<()> {
        self.writer.write_str("(flow-usage ")?;
        if flow.then_span.is_some() {
            self.writer.write_str("(then true) ")?;
        }
        self.writer.write_str("(kind ")?;
        self.writer.write_str(match flow.kind {
            super::FlowUsageKind::Flow => "flow",
            super::FlowUsageKind::Message => "message",
            super::FlowUsageKind::SuccessionFlow => "succession-flow",
        })?;
        self.writer.write_str(") (visibility ")?;
        self.writer
            .write_str(visibility_name(flow.membership.visibility))?;
        self.writer.write_str(") (declaration ")?;
        match &flow.declaration {
            super::FlowDeclaration::Declared {
                declaration,
                value,
                payloads,
                endpoints,
            } => {
                let d = &declaration.value;
                self.writer.write_str("(declared (name ")?;
                self.write_optional_name(d.identification.name)?;
                self.writer.write_str(") (short-name ")?;
                self.write_optional_name(d.identification.short_name)?;
                self.writer.write_str(") (typing ")?;
                if let Some(typing) = &d.typing {
                    self.write_typing(&typing.value)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str(") (multiplicity ")?;
                self.write_multiplicity_clause(d.multiplicity.as_ref())?;
                self.writer.write_str(") ")?;
                self.write_multiplicity_modifiers(&d.multiplicity_modifiers)?;
                self.writer.write_str(" (subsets ")?;
                if let Some((relationship, value)) = &d.subsets {
                    self.write_subsetting(&relationship.value)?;
                    self.writer.write_str(" (value ")?;
                    if let Some(value) = value {
                        self.write_expression(value)?;
                    } else {
                        self.writer.write_str("none")?;
                    }
                    self.writer.write_char(')')?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str(") ")?;
                self.write_optional_subsetting("redefines", d.redefines.as_ref())?;
                self.writer.write_char(' ')?;
                self.write_single_target_subsettings("references", &d.references)?;
                self.writer.write_char(' ')?;
                self.write_single_target_subsettings("crosses", &d.crosses)?;
                self.writer.write_char(' ')?;
                self.write_optional_subsetting("intersects", d.intersects.as_ref())?;
                self.writer.write_str(" (value ")?;
                if let Some(value) = value {
                    self.write_feature_value(&value.value)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str(") (payloads")?;
                for payload in payloads {
                    self.writer.write_str(" (payload (of ")?;
                    write_span(self.writer, &payload.value.of_span)?;
                    self.writer.write_str(") (feature ")?;
                    self.write_payload_feature(&payload.value.feature.value)?;
                    self.writer.write_str("))")?;
                }
                self.writer.write_str(") (endpoints ")?;
                if let Some(endpoints) = &**endpoints {
                    self.write_flow_endpoints(endpoints)?;
                } else {
                    self.writer.write_str("none")?;
                }
                self.writer.write_str("))")?;
            }
            super::FlowDeclaration::EndpointOnly { endpoints } => {
                self.writer.write_str("(endpoint-only ")?;
                self.write_flow_endpoints(endpoints)?;
                self.writer.write_char(')')?;
            }
        }
        self.writer.write_str(") (body ")?;
        self.write_definition_body(&flow.body)?;
        self.writer.write_str("))")
    }

    fn write_payload_feature(&mut self, payload: &super::PayloadFeature) -> io::Result<()> {
        self.writer.write_str("(name ")?;
        self.write_optional_name(payload.name)?;
        self.writer.write_str(") (type ")?;
        if let Some(ty) = payload.type_name {
            self.write_reference(ty)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (conjugated ")?;
        self.writer.write_str(if payload.type_is_conjugated {
            "true"
        } else {
            "false"
        })?;
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(payload.multiplicity.as_ref())?;
        self.writer.write_char(')')?;
        // Written only when present, so payloads without a value keep their projection.
        if let Some(value) = &payload.value {
            self.writer.write_str(" (value ")?;
            self.write_feature_value(&value.value)?;
            self.writer.write_char(')')?;
        }
        Ok(())
    }

    fn write_flow_endpoints(&mut self, endpoints: &super::FlowEndpoints) -> io::Result<()> {
        self.writer.write_str("(from ")?;
        self.write_kerml_connector_end(&endpoints.from.value)?;
        self.writer.write_str(") (to ")?;
        self.write_kerml_connector_end(&endpoints.to.value)?;
        self.writer.write_char(')')
    }

    fn write_kerml_succession(
        &mut self,
        succession: &super::KermlSuccessionMember,
    ) -> io::Result<()> {
        let super::KermlSuccessionMember {
            is_all,
            name,
            multiplicity,
            multiplicity_modifiers,
            specializations,
            inline_ends,
            body,
            membership,
        } = succession;
        write!(
            self.writer,
            "(kerml-succession (visibility {}) (all {}) (name ",
            visibility_name(membership.visibility),
            is_all
        )?;
        self.write_optional_name(*name)?;
        self.writer.write_str(") ")?;
        self.write_feature_specializations(specializations)?;
        self.writer.write_str(" (multiplicity ")?;
        self.write_multiplicity_clause(multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(multiplicity_modifiers)?;
        self.writer.write_str(" (inline-ends ")?;
        if let Some(ends) = inline_ends {
            write!(
                self.writer,
                "(pair (first-keyword {}) (first ",
                ends.first_span.is_some()
            )?;
            self.write_kerml_connector_end(&ends.first.value)?;
            self.writer.write_str(") (then ")?;
            self.write_kerml_connector_end(&ends.then.value)?;
            self.writer.write_str("))")?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_calc_def_body(body)?;
        self.writer.write_char(')')
    }

    fn write_kerml_connector_end(&mut self, end: &super::KermlConnectorEnd) -> io::Result<()> {
        self.writer.write_str("(connector-end (multiplicity ")?;
        self.write_multiplicity_clause(end.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        if let Some(declared) = &end.declared_name {
            self.write_connector_end_name(declared)?;
            self.writer.write_char(' ')?;
        }
        self.writer.write_str("(target ")?;
        self.write_reference(end.target)?;
        self.writer.write_str("))")
    }

    fn write_alias_definition(&mut self, definition: &super::AliasDef) -> io::Result<()> {
        self.writer.write_str("(alias (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.writer.write_str(") (target ")?;
        self.write_reference(definition.target)?;
        self.writer.write_str(") ")?;
        self.write_relationship_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_connection_definition(&mut self, definition: &super::ConnectionDef) -> io::Result<()> {
        self.writer.write_str("(connection-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(")")?;
        self.write_extension_keywords(&definition.extension_keywords)?;
        self.writer.write_str(" (specializes ")?;
        if let Some(specializes) = &definition.specializes {
            self.write_typing(&specializes.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_connection_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_interface_definition(&mut self, definition: &super::InterfaceDef) -> io::Result<()> {
        self.writer.write_str("(interface-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") (specializes ")?;
        if let Some(specializes) = &definition.specializes {
            self.write_typing(&specializes.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_interface_body(&definition.body)?;
        self.writer.write_char(')')
    }

    /// The contents of a `(modifiers ...)` group for `BasicDefinitionPrefix` (SysML BNF 219).
    ///
    /// The authored span travels with the keyword: the whole point of the slot is that a consumer
    /// can tell `abstract` from `variation` from neither, *and* point at it.
    fn write_basic_definition_prefix_items(
        &mut self,
        prefix: Option<&Node<super::DefinitionPrefix>>,
    ) -> io::Result<()> {
        if let Some(prefix) = prefix {
            self.writer.write_str(" (")?;
            self.writer.write_str(match prefix.value {
                super::DefinitionPrefix::Abstract => "abstract",
                super::DefinitionPrefix::Variation => "variation",
            })?;
            self.writer.write_char(' ')?;
            write_span(self.writer, &prefix.span)?;
            self.writer.write_char(')')?;
        }
        Ok(())
    }

    /// Closes the preceding field and opens the `(modifiers ...)` group for a definition whose
    /// production reaches `BasicDefinitionPrefix` but not `OccurrenceDefinitionPrefix`'s
    /// `individual`. The caller closes the group.
    fn write_definition_modifiers(
        &mut self,
        prefix: Option<&Node<super::DefinitionPrefix>>,
    ) -> io::Result<()> {
        self.writer.write_str(") (modifiers")?;
        self.write_basic_definition_prefix_items(prefix)
    }

    fn write_occurrence_definition_modifiers(
        &mut self,
        prefix: Option<&Node<super::DefinitionPrefix>>,
        is_individual: bool,
    ) -> io::Result<()> {
        self.write_definition_modifiers(prefix)?;
        if is_individual {
            self.writer.write_str(" individual")?;
        }
        Ok(())
    }

    /// A definition kind whose projection is still a bare kind marker (its declaration and body
    /// are not projected yet), with its `BasicDefinitionPrefix` slot shown so that `abstract`,
    /// `variation` and neither are three distinguishable states rather than one marker.
    fn write_definition_prefix_marker(
        &mut self,
        first: &mut bool,
        kind: &str,
        prefix: Option<&Node<super::DefinitionPrefix>>,
    ) -> io::Result<()> {
        self.write_item_prefix(first)?;
        write!(self.writer, "({kind} (modifiers")?;
        self.write_basic_definition_prefix_items(prefix)?;
        self.writer.write_str("))")
    }

    fn write_flow_definition(&mut self, definition: &super::FlowDef) -> io::Result<()> {
        self.writer.write_str("(flow-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") ")?;
        self.write_definition_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_allocation_definition(&mut self, definition: &super::AllocationDef) -> io::Result<()> {
        self.writer.write_str("(allocation-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") ")?;
        self.write_definition_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_interface_body(&mut self, body: &InterfaceDefBody) -> io::Result<()> {
        match body {
            InterfaceDefBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            InterfaceDefBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        InterfaceDefBodyElement::Dependency(dependency) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_dependency(&dependency.value)?;
                        }
                        InterfaceDefBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        InterfaceDefBodyElement::MetadataKeywordUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_keyword_usage(&usage.value)?;
                        }
                        InterfaceDefBodyElement::EndDecl(end) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_end(&end.value)?;
                        }
                        InterfaceDefBodyElement::RefDecl(declaration) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_ref_declaration(&declaration.value)?;
                        }
                        InterfaceDefBodyElement::ConnectStmt(connect) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_connect_statement(&connect.value)?;
                        }
                        InterfaceDefBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        InterfaceDefBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        InterfaceDefBodyElement::AttributeDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_definition(&definition.value)?;
                        }
                        InterfaceDefBodyElement::AttributeUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_usage(&usage.value)?;
                        }
                        InterfaceDefBodyElement::ItemDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_item_definition(&definition.value)?;
                        }
                        InterfaceDefBodyElement::ItemUsage(usage) => {
                            self.write_item_usage_member(&mut first, &usage.value)?;
                        }
                        InterfaceDefBodyElement::PortDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_port_definition(&definition.value)?;
                        }
                        InterfaceDefBodyElement::InterfaceUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_interface_usage(&usage.value)?;
                        }
                        InterfaceDefBodyElement::PortUsage(usage) => {
                            self.write_port_usage_member(&mut first, &usage.value)?;
                        }
                        InterfaceDefBodyElement::PartUsage(part) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_part_usage(&part.value)?;
                        }
                        InterfaceDefBodyElement::FlowUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_flow_usage(&usage.value)?;
                        }
                        InterfaceDefBodyElement::ConstraintUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_constraint_usage(&usage.value)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_connection_body(&mut self, body: &ConnectionDefBody) -> io::Result<()> {
        match body {
            ConnectionDefBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            ConnectionDefBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        ConnectionDefBodyElement::Dependency(dependency) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_dependency(&dependency.value)?;
                        }
                        ConnectionDefBodyElement::EndDecl(end) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_end(&end.value)?;
                        }
                        ConnectionDefBodyElement::DefaultReferenceUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_default_reference_usage(&usage.value)?;
                        }
                        ConnectionDefBodyElement::RefDecl(declaration) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_ref_declaration(&declaration.value)?;
                        }
                        ConnectionDefBodyElement::ConnectStmt(connect) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_connect_statement(&connect.value)?;
                        }
                        ConnectionDefBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        ConnectionDefBodyElement::MetadataKeywordUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_keyword_usage(&usage.value)?;
                        }
                        ConnectionDefBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        ConnectionDefBodyElement::ExtendedUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_usage(&member.value)?;
                        }
                        ConnectionDefBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        ConnectionDefBodyElement::AttributeDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_definition(&definition.value)?;
                        }
                        ConnectionDefBodyElement::AttributeUsage(_usage) => {
                            self.write_marker(&mut first, "attribute-usage")?;
                        }
                        ConnectionDefBodyElement::ItemDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_item_definition(&definition.value)?;
                        }
                        ConnectionDefBodyElement::ItemUsage(usage) => {
                            self.write_item_usage_member(&mut first, &usage.value)?;
                        }
                        ConnectionDefBodyElement::PortDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_port_definition(&definition.value)?;
                        }
                        ConnectionDefBodyElement::PortUsage(usage) => {
                            self.write_port_usage_member(&mut first, &usage.value)?;
                        }
                        ConnectionDefBodyElement::AssertConstraint(constraint) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_assert_constraint(&constraint.value)?;
                        }
                        ConnectionDefBodyElement::OccurrenceUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_occurrence(&usage.value)?;
                        }
                        ConnectionDefBodyElement::SuccessionUsage(_usage) => {
                            self.write_marker(&mut first, "succession-usage")?;
                        }
                        ConnectionDefBodyElement::PartUsage(usage) => {
                            self.write_part_usage_member(&mut first, &usage.value)?;
                        }
                        ConnectionDefBodyElement::ActionDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_action_definition(&definition.value)?;
                        }
                        ConnectionDefBodyElement::ActionUsage(_usage) => {
                            self.write_marker(&mut first, "action-usage")?;
                        }
                        ConnectionDefBodyElement::StateDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_state_definition(&definition.value)?;
                        }
                        ConnectionDefBodyElement::StateUsage(_usage) => {
                            self.write_marker(&mut first, "state-usage")?;
                        }
                        ConnectionDefBodyElement::ExhibitState(exhibit) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_exhibit_state(&exhibit.value)?;
                        }
                        ConnectionDefBodyElement::CalcDef(_definition) => {
                            self.write_marker(&mut first, "calc-def")?;
                        }
                        ConnectionDefBodyElement::CalcUsage(_usage) => {
                            self.write_marker(&mut first, "calc-usage")?;
                        }
                        ConnectionDefBodyElement::ConstraintDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_constraint_definition(&definition.value)?;
                        }
                        ConnectionDefBodyElement::ConstraintUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_constraint_usage(&usage.value)?;
                        }
                        ConnectionDefBodyElement::Perform(perform) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_perform(&perform.value)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    /// One projection for a `ref` declaration, shared by every scope that owns one.
    ///
    /// `UsageBody = DefinitionBody`, so a `ref` body holds the same members wherever it appears.
    /// Rendering it as a bare marker per owner would hide exactly the differences that matter --
    /// which members parsed, in what order, under which owner -- so every owner uses this.
    fn write_ref_declaration(&mut self, declaration: &super::RefDecl) -> io::Result<()> {
        self.writer.write_str("(ref (name ")?;
        self.write_optional_name(declaration.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(declaration.short_name)?;
        // BNF `RefPrefix`, projected because these keywords are authored syntax the emitter
        // reproduces: without them a snapshot could not tell `derived ref item x` from `ref
        // item x`, which is precisely the distinction the fields were added to hold.
        self.writer.write_str(") (prefix (direction ")?;
        match declaration.direction {
            Some(InOut::In) => self.writer.write_str("in")?,
            Some(InOut::Out) => self.writer.write_str("out")?,
            Some(InOut::InOut) => self.writer.write_str("inout")?,
            None => self.writer.write_str("none")?,
        }
        write!(self.writer, ") (derived {})", declaration.is_derived)?;
        self.writer.write_str(" (usage-prefix ")?;
        match declaration.usage_prefix {
            Some(super::DefinitionPrefix::Abstract) => self.writer.write_str("abstract")?,
            Some(super::DefinitionPrefix::Variation) => self.writer.write_str("variation")?,
            None => self.writer.write_str("none")?,
        }
        write!(self.writer, ") (constant {}))", declaration.is_constant)?;
        self.writer.write_str(" (extensions")?;
        for keyword in &declaration.extension_keywords {
            self.writer.write_char(' ')?;
            self.write_reference(keyword.value.annotation)?;
        }
        self.writer.write_str(") (kind ")?;
        match declaration.kind_keyword {
            Some(kind) => self.writer.write_str(kind.as_str())?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (typing ")?;
        if let Some(typing) = &declaration.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(declaration.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&declaration.multiplicity_modifiers)?;
        self.writer.write_str(" (value ")?;
        if let Some(value) = &declaration.value {
            self.write_feature_value(&value.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_optional_subsetting("redefines", declaration.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("subsets", declaration.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_ref_body(&declaration.body)?;
        self.writer.write_char(')')
    }

    /// A part usage: its whole `OccurrenceUsagePrefix`, its declaration, and its body.
    ///
    /// `PartUsage = OccurrenceUsagePrefix 'part' Usage` (SysML BNF 623), so the projection names
    /// every part of that: the shared prefix through the same
    /// [`write_occurrence_usage_prefix`](Self::write_occurrence_usage_prefix) the other migrated
    /// families use, then `Identification`'s short name and declared name, then
    /// `FeatureSpecializationPart`'s typing, multiplicity and its `ordered`/`nonunique`
    /// modifiers, subsettings and redefinitions, then `UsageCompletion`'s value and body.
    ///
    /// It used to show only the name, the typing and the two multiplicity modifiers, and in ten
    /// of its thirteen owning scopes not even that -- a bare `(part-usage)` marker -- so a
    /// snapshot could not tell `ref individual snapshot part p[1..*] :> q = r;` from `part p;`.
    /// `PartUsageBody` and `RefBody` are both `Body<PartUsageBodyElement>`, so the exhaustive
    /// element match in [`write_ref_body`](Self::write_ref_body) covers the body members.
    fn write_part_usage(&mut self, usage: &super::PartUsage) -> io::Result<()> {
        write!(
            self.writer,
            "(part-usage (then {}) ",
            usage.then_span.is_some()
        )?;
        self.write_occurrence_usage_prefix(&usage.prefix)?;
        self.writer.write_str(" (declaration-name ")?;
        self.write_usage_declaration_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        self.writer.write_str(") (typing ")?;
        if let Some(typing) = &usage.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&usage.multiplicity_modifiers)?;
        self.writer.write_str(" (subsets ")?;
        if let Some((subsets, value)) = &usage.subsets {
            self.writer.write_str("(clause ")?;
            self.write_subsetting(&subsets.value)?;
            self.writer.write_str(" (value ")?;
            if let Some(value) = value {
                self.write_expression(value)?;
            } else {
                self.writer.write_str("none")?;
            }
            self.writer.write_str("))")?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("references", &usage.references)?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("crosses", &usage.crosses)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("intersects", usage.intersects.as_deref())?;
        self.writer.write_str(" (value ")?;
        if let Some(value) = &usage.value {
            self.write_feature_value(&value.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_ref_body(&usage.body)?;
        self.writer.write_char(')')
    }

    /// A part usage at a member position, with the scope's item separator in front of it.
    ///
    /// Every scope that owns a `PartUsage` routes through here, so the same syntax projects the
    /// same way wherever it is written; ten of the thirteen used to write a bare marker instead.
    fn write_part_usage_member(
        &mut self,
        first: &mut bool,
        usage: &super::PartUsage,
    ) -> io::Result<()> {
        self.write_item_prefix(first)?;
        self.write_part_usage(usage)
    }

    fn write_action_usage(&mut self, usage: &super::ActionUsage) -> io::Result<()> {
        self.writer.write_str("(action-usage (keyword ")?;
        self.writer.write_str(match usage.keyword {
            super::ActionUsageKeyword::Action => "action",
            super::ActionUsageKeyword::Accept => "accept",
            super::ActionUsageKeyword::Send => "send",
        })?;
        self.writer.write_str(") (name ")?;
        self.write_optional_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        write!(
            self.writer,
            ") (prefix (abstract {}) (variation {}) (reference {}) (individual {})) (typing ",
            usage.is_abstract, usage.is_variation, usage.is_reference, usage.is_individual
        )?;
        if let Some(typing) = &usage.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&usage.multiplicity_modifiers)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        if !usage.references.is_empty() {
            self.write_single_target_subsettings("references", &usage.references)?;
            self.writer.write_char(' ')?;
        }
        if let Some(value) = &usage.value {
            self.writer.write_str("(value ")?;
            self.write_feature_value(&value.value)?;
            self.writer.write_str(") ")?;
        }
        if let Some(accept) = &usage.accept {
            self.writer.write_str("(accept ")?;
            self.write_transition_accept(accept)?;
            self.writer.write_str(") ")?;
        }
        match &usage.body {
            Some(body) => self.write_action_usage_body(body)?,
            None => self.writer.write_str("(body absent)")?,
        }
        self.writer.write_char(')')
    }

    /// One source-backed state usage, shared by every body owner that stores the typed node.
    fn write_state_usage(&mut self, usage: &super::StateUsage) -> io::Result<()> {
        self.writer.write_str("(state-usage ")?;
        if usage.then_span.is_some() {
            self.writer.write_str("(then true) ")?;
        }
        self.writer.write_str("(name ")?;
        self.write_optional_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        self.writer.write_str(") (prefix (direction ")?;
        match usage.direction {
            Some(super::InOut::In) => self.writer.write_str("in")?,
            Some(super::InOut::Out) => self.writer.write_str("out")?,
            Some(super::InOut::InOut) => self.writer.write_str("inout")?,
            None => self.writer.write_str("none")?,
        }
        write!(
            self.writer,
            ") (derived {}) (abstract {}) (reference {}) (individual {})) (typing ",
            usage.is_derived, usage.is_abstract, usage.is_reference, usage.is_individual
        )?;
        if let Some(typing) = &usage.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&usage.multiplicity_modifiers)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        if !usage.references.is_empty() {
            self.write_single_target_subsettings("references", &usage.references)?;
            self.writer.write_char(' ')?;
        }
        self.write_state_body(&usage.body)?;
        self.writer.write_char(')')
    }

    /// `ActionUsageBody`, with its members.
    ///
    /// An action usage was a leaf however much it contained, so a part usage written inside one
    /// -- which `ActionBodyItem -> NonBehaviorBodyItem -> StructureUsageMember` admits -- had no
    /// projection at all. Its `ActionDefBodyElement` sibling has been projected for some time;
    /// this is the same decision applied to the usage scope. Exhaustive, so a new member of this
    /// scope is a compile error here.
    fn write_action_usage_body(&mut self, body: &super::ActionUsageBody) -> io::Result<()> {
        match body {
            super::ActionUsageBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::ActionUsageBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    self.write_action_usage_body_element(&mut first, element)?;
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_action_usage_body_element(
        &mut self,
        first: &mut bool,
        element: &Node<super::ActionUsageBodyElement>,
    ) -> io::Result<()> {
        match &element.value {
            super::ActionUsageBodyElement::PartDef(member) => {
                self.write_item_prefix(first)?;
                self.write_part_definition(&member.value)?;
            }
            super::ActionUsageBodyElement::ItemDef(member) => {
                self.write_item_prefix(first)?;
                self.write_item_definition(&member.value)?;
            }
            super::ActionUsageBodyElement::ViewDef(member) => {
                self.write_item_prefix(first)?;
                self.write_view_definition(&member.value)?;
            }
            super::ActionUsageBodyElement::RenderingDef(member) => {
                self.write_item_prefix(first)?;
                self.write_rendering_definition(&member.value)?;
            }
            super::ActionUsageBodyElement::ViewpointDef(member) => {
                self.write_item_prefix(first)?;
                self.write_viewpoint_definition(&member.value)?;
            }
            super::ActionUsageBodyElement::CaseUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_case_usage(&member.value)?;
            }
            super::ActionUsageBodyElement::AnalysisCaseUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_analysis_case_usage(&member.value)?;
            }
            super::ActionUsageBodyElement::VerificationCaseUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_verification_case_usage(&member.value)?;
            }
            super::ActionUsageBodyElement::UseCaseUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_use_case_usage(&member.value)?;
            }
            super::ActionUsageBodyElement::ExtendedDefinition(member) => {
                self.write_item_prefix(first)?;
                self.write_extended_definition(&member.value)?;
            }
            super::ActionUsageBodyElement::ExtendedUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_extended_usage(&member.value)?;
            }
            super::ActionUsageBodyElement::Error(error) => {
                self.write_item_prefix(first)?;
                self.write_malformed(&error.value, &element.span)?;
            }
            super::ActionUsageBodyElement::Import(import) => {
                self.write_item_prefix(first)?;
                self.write_import(&import.value)?;
            }
            super::ActionUsageBodyElement::Package(member) => {
                self.write_item_prefix(first)?;
                self.write_package(&member.value)?;
            }
            super::ActionUsageBodyElement::LibraryPackage(member) => {
                self.write_item_prefix(first)?;
                self.write_library_package(&member.value)?;
            }
            super::ActionUsageBodyElement::Annotating(member) => {
                self.write_item_prefix(first)?;
                self.write_annotating_member(member)?;
            }
            super::ActionUsageBodyElement::MetadataKeywordUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_metadata_keyword_usage(&member.value)?;
            }
            super::ActionUsageBodyElement::MetadataUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_metadata_usage(&usage.value)?;
            }
            super::ActionUsageBodyElement::ViewUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_view_usage(&member.value)?;
            }
            super::ActionUsageBodyElement::PartUsage(member) => {
                self.write_part_usage_member(first, &member.value)?;
            }
            super::ActionUsageBodyElement::ItemUsage(usage) => {
                self.write_item_usage_member(first, &usage.value)?;
            }
            super::ActionUsageBodyElement::OccurrenceUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_occurrence(&member.value)?;
            }
            super::ActionUsageBodyElement::AttributeUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_attribute_usage(&usage.value)?;
            }
            super::ActionUsageBodyElement::ActionUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_action_usage(&usage.value)?;
            }
            super::ActionUsageBodyElement::RefDecl(declaration) => {
                self.write_item_prefix(first)?;
                self.write_ref_declaration(&declaration.value)?;
            }
            super::ActionUsageBodyElement::ForLoop(for_loop) => {
                self.write_item_prefix(first)?;
                self.write_for_loop(&for_loop.value)?;
            }
            super::ActionUsageBodyElement::Dependency(member) => {
                self.write_item_prefix(first)?;
                self.write_dependency(&member.value)?;
            }
            super::ActionUsageBodyElement::InOutDecl(_member) => {
                self.write_marker(first, "in-out-declaration")?;
            }
            super::ActionUsageBodyElement::Bind(_member) => {
                self.write_marker(first, "bind")?;
            }
            super::ActionUsageBodyElement::FlowUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_flow_usage(&member.value)?;
            }
            super::ActionUsageBodyElement::GuardedSuccession(member) => {
                self.write_item_prefix(first)?;
                self.write_guarded_succession(&member.value)?;
            }
            super::ActionUsageBodyElement::FirstStmt(_member) => {
                self.write_marker(first, "first")?;
            }
            super::ActionUsageBodyElement::MergeStmt(member) => {
                self.write_item_prefix(first)?;
                self.write_control_node(
                    "merge",
                    &member.value.membership,
                    &member.value.prefix,
                    member.value.declaration.as_ref(),
                    &member.value.body,
                )?;
            }
            super::ActionUsageBodyElement::DecisionStmt(member) => {
                self.write_item_prefix(first)?;
                self.write_control_node(
                    "decide",
                    &member.value.membership,
                    &member.value.prefix,
                    member.value.declaration.as_ref(),
                    &member.value.body,
                )?;
            }
            super::ActionUsageBodyElement::JoinStmt(member) => {
                self.write_item_prefix(first)?;
                self.write_control_node(
                    "join",
                    &member.value.membership,
                    &member.value.prefix,
                    member.value.declaration.as_ref(),
                    &member.value.body,
                )?;
            }
            super::ActionUsageBodyElement::ForkStmt(member) => {
                self.write_item_prefix(first)?;
                self.write_control_node(
                    "fork",
                    &member.value.membership,
                    &member.value.prefix,
                    member.value.declaration.as_ref(),
                    &member.value.body,
                )?;
            }
            super::ActionUsageBodyElement::TerminateStmt(member) => {
                self.write_item_prefix(first)?;
                self.write_terminate_statement(&member.value)?;
            }
            super::ActionUsageBodyElement::WhileStmt(member) => {
                self.write_item_prefix(first)?;
                self.write_loop_node(
                    "while-loop",
                    &member.value.prefix,
                    Some(&member.value.condition),
                    &member.value.body,
                    member.value.until.as_ref(),
                )?;
            }
            super::ActionUsageBodyElement::LoopStmt(member) => {
                self.write_item_prefix(first)?;
                self.write_loop_node(
                    "loop",
                    &member.value.prefix,
                    None,
                    &member.value.body,
                    member.value.until.as_ref(),
                )?;
            }
            super::ActionUsageBodyElement::IfStmt(member) => {
                self.write_item_prefix(first)?;
                self.write_if_stmt(&member.value)?;
            }
            super::ActionUsageBodyElement::Transition(transition) => {
                self.write_item_prefix(first)?;
                self.write_transition(&transition.value)?;
            }
            super::ActionUsageBodyElement::StateUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_state_usage(&member.value)?;
            }
            super::ActionUsageBodyElement::Perform(member) => {
                self.write_item_prefix(first)?;
                self.write_perform(&member.value)?;
            }
            super::ActionUsageBodyElement::AssertConstraint(constraint) => {
                self.write_item_prefix(first)?;
                self.write_assert_constraint(&constraint.value)?;
            }
            super::ActionUsageBodyElement::Assign(_member) => {
                self.write_marker(first, "assign")?;
            }
            super::ActionUsageBodyElement::ThenAction(member) => {
                self.write_item_prefix(first)?;
                self.write_then_action(&member.value)?;
            }
            super::ActionUsageBodyElement::CalcUsage(_member) => {
                self.write_marker(first, "calc-usage")?;
            }
            super::ActionUsageBodyElement::ActionDef(_member) => {
                self.write_marker(first, "action-def")?;
            }
            super::ActionUsageBodyElement::DefaultReferenceUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_default_reference_usage(&member.value)?;
            }
            super::ActionUsageBodyElement::VariantUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_variant_usage(&usage.value)?;
            }
        }
        Ok(())
    }

    /// A `connect` statement and its body.
    ///
    /// `ConnectionUsage`'s body is a `UsageBody`, so its members are the usage member set that
    /// [`write_ref_body`](Self::write_ref_body) already projects exhaustively. The statement was
    /// a bare `(connect)` marker, which could not show that the body holds anything at all -- and
    /// until this change it mostly did not.
    fn write_connect_statement(&mut self, connect: &super::ConnectStmt) -> io::Result<()> {
        self.writer.write_str("(connect ")?;
        self.write_occurrence_usage_prefix(&connect.prefix)?;
        self.writer.write_str(" (visibility ")?;
        self.writer
            .write_str(visibility_name(connect.membership.visibility))?;
        self.writer.write_str(") ")?;
        self.write_connector_part(&connect.connector)?;
        self.writer.write_char(' ')?;
        self.write_ref_body(&connect.body)?;
        self.writer.write_char(')')
    }

    fn write_ref_body(&mut self, body: &super::RefBody) -> io::Result<()> {
        match body {
            super::RefBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::RefBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        super::PartUsageBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        super::PartUsageBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        super::PartUsageBodyElement::Dependency(dependency) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_dependency(&dependency.value)?;
                        }
                        super::PartUsageBodyElement::Package(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_package(&member.value)?;
                        }
                        super::PartUsageBodyElement::LibraryPackage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_library_package(&member.value)?;
                        }
                        super::PartUsageBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        super::PartUsageBodyElement::InOutDecl(_declaration) => {
                            self.write_marker(&mut first, "in-out-declaration")?;
                        }
                        super::PartUsageBodyElement::EndDecl(end) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_end(&end.value)?;
                        }
                        super::PartUsageBodyElement::AttributeUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_usage(&usage.value)?;
                        }
                        super::PartUsageBodyElement::DefaultReferenceUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_default_reference_usage(&member.value)?;
                        }
                        super::PartUsageBodyElement::EnumerationUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_enumeration_usage(&usage.value)?;
                        }
                        super::PartUsageBodyElement::PartUsage(member) => {
                            self.write_part_usage_member(&mut first, &member.value)?;
                        }
                        super::PartUsageBodyElement::OccurrenceUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_occurrence(&member.value)?;
                        }
                        super::PartUsageBodyElement::PortUsage(member) => {
                            self.write_port_usage_member(&mut first, &member.value)?;
                        }
                        super::PartUsageBodyElement::Bind(_member) => {
                            self.write_marker(&mut first, "bind")?;
                        }
                        // A nested `ref` projects the same way, so an owner cannot hide what
                        // its nested declarations hold either.
                        super::PartUsageBodyElement::Ref(declaration) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_ref_declaration(&declaration.value)?;
                        }
                        super::PartUsageBodyElement::InterfaceUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_interface_usage(&member.value)?;
                        }
                        super::PartUsageBodyElement::Connect(_member) => {
                            self.write_marker(&mut first, "connect")?;
                        }
                        super::PartUsageBodyElement::FlowUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_flow_usage(&member.value)?;
                        }
                        super::PartUsageBodyElement::Perform(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_perform(&member.value)?;
                        }
                        super::PartUsageBodyElement::SuccessionUsage(_member) => {
                            self.write_marker(&mut first, "succession-usage")?;
                        }
                        super::PartUsageBodyElement::Allocate(_member) => {
                            self.write_marker(&mut first, "allocate")?;
                        }
                        super::PartUsageBodyElement::Satisfy(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_satisfy_requirement_usage(&usage.value)?;
                        }
                        super::PartUsageBodyElement::StateUsage(_member) => {
                            self.write_marker(&mut first, "state-usage")?;
                        }
                        super::PartUsageBodyElement::ActionUsage(_member) => {
                            self.write_marker(&mut first, "action-usage")?;
                        }
                        super::PartUsageBodyElement::MetadataKeywordUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_keyword_usage(&member.value)?;
                        }
                        super::PartUsageBodyElement::ExtendedUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_usage(&usage.value)?;
                        }
                        super::PartUsageBodyElement::VariantUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_variant_usage(&usage.value)?;
                        }
                        super::PartUsageBodyElement::StateDef(_member) => {
                            self.write_marker(&mut first, "state-def")?;
                        }
                        super::PartUsageBodyElement::MetadataDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_definition(&definition.value)?;
                        }
                        super::PartUsageBodyElement::FlowDef(_member) => {
                            self.write_marker(&mut first, "flow-def")?;
                        }
                        super::PartUsageBodyElement::RequirementDef(_member) => {
                            self.write_marker(&mut first, "requirement-def")?;
                        }
                        super::PartUsageBodyElement::OccurrenceDef(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_occurrence_definition(&member.value)?;
                        }
                        super::PartUsageBodyElement::PortDef(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_port_definition(&member.value)?;
                        }
                        super::PartUsageBodyElement::CalcDef(_member) => {
                            self.write_marker(&mut first, "calc-def")?;
                        }
                        super::PartUsageBodyElement::ConnectionDef(_member) => {
                            self.write_marker(&mut first, "connection-def")?;
                        }
                        super::PartUsageBodyElement::EnumDef(_member) => {
                            self.write_marker(&mut first, "enum-def")?;
                        }
                        super::PartUsageBodyElement::Connection(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_connection_usage(&member.value)?;
                        }
                        super::PartUsageBodyElement::AssertConstraint(constraint) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_assert_constraint(&constraint.value)?;
                        }
                        super::PartUsageBodyElement::ConstraintDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_constraint_definition(&definition.value)?;
                        }
                        super::PartUsageBodyElement::ConstraintUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_constraint_usage(&usage.value)?;
                        }
                        super::PartUsageBodyElement::CalcUsage(_member) => {
                            self.write_marker(&mut first, "calc-usage")?;
                        }
                        super::PartUsageBodyElement::Import(_member) => {
                            self.write_marker(&mut first, "import")?;
                        }
                        super::PartUsageBodyElement::RequirementUsage(_member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_requirement_usage(&_member.value)?;
                        }
                        super::PartUsageBodyElement::ItemDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_item_definition(&definition.value)?;
                        }
                        super::PartUsageBodyElement::ItemUsage(usage) => {
                            self.write_item_usage_member(&mut first, &usage.value)?;
                        }
                        super::PartUsageBodyElement::MetadataUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_usage(&usage.value)?;
                        }
                        super::PartUsageBodyElement::AnalysisCaseDef(member) => {
                            self.write_definition_prefix_marker(
                                &mut first,
                                "analysis-case-def",
                                member.value.definition_prefix.as_ref(),
                            )?;
                        }
                        super::PartUsageBodyElement::AnalysisCaseUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_analysis_case_usage(&member.value)?;
                        }
                        super::PartUsageBodyElement::AliasDef(_member) => {
                            self.write_marker(&mut first, "alias-def")?;
                        }
                        super::PartUsageBodyElement::IncludeUseCase(include) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_include_use_case("include", &include.value)?;
                        }
                        super::PartUsageBodyElement::UseCaseUsage(_member) => {
                            self.write_marker(&mut first, "use-case-usage")?;
                        }
                        super::PartUsageBodyElement::VerificationCaseUsage(usage) => {
                            self.write_identified_usage_marker(
                                &mut first,
                                "verification-case-usage",
                                usage.value.name,
                                usage.value.short_name,
                            )?;
                        }
                        super::PartUsageBodyElement::CaseUsage(usage) => {
                            self.write_identified_usage_marker(
                                &mut first,
                                "case-usage",
                                usage.value.name,
                                usage.value.short_name,
                            )?;
                        }
                        super::PartUsageBodyElement::ConcernUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_concern_usage(&usage.value)?;
                        }
                        super::PartUsageBodyElement::ViewDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_view_definition(&definition.value)?;
                        }
                        super::PartUsageBodyElement::ViewUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_view_usage(&usage.value)?;
                        }
                        super::PartUsageBodyElement::ViewpointDef(definition) => {
                            self.write_definition_prefix_marker(
                                &mut first,
                                "viewpoint-def",
                                definition.value.definition_prefix.as_ref(),
                            )?;
                        }
                        super::PartUsageBodyElement::ViewpointUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_viewpoint_usage(&usage.value)?;
                        }
                        super::PartUsageBodyElement::RenderingDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_rendering_definition(&definition.value)?;
                        }
                        super::PartUsageBodyElement::RenderingUsage(_usage) => {
                            self.write_marker(&mut first, "rendering-usage")?;
                        }
                        super::PartUsageBodyElement::KermlClassifier(declaration) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_kerml_classifier(&declaration.value)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    /// One projection for a comment member, shared by every scope that owns one.
    fn write_comment_annotation(&mut self, comment: &super::CommentAnnotation) -> io::Result<()> {
        self.writer.write_str("(comment (keyword ")?;
        match &comment.keyword_span {
            Some(span) => write_span(self.writer, span)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (name ")?;
        match comment
            .identification
            .as_ref()
            .and_then(|i| i.name.as_ref())
        {
            Some(name) => self.write_name(*name)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (about")?;
        for target in &comment.about_targets {
            self.writer.write_char(' ')?;
            self.write_reference(*target)?;
        }
        self.writer.write_str(") (locale ")?;
        self.write_optional_string_literal(comment.locale)?;
        self.writer.write_str(") ")?;
        self.write_annotation_body(comment.body)?;
        self.writer.write_char(')')
    }

    /// The `REGULAR_COMMENT` body of an annotating element: where it is in the source, and what
    /// the pinned processing rules (KerML BNF 214 note 1) make of it.
    ///
    /// The raw bytes are not repeated here -- the span already names them, and a projection that
    /// showed both would be showing the same fact twice. The normalized text is shown because
    /// every consumer is required to agree on it, and an invariant nobody can see is one that
    /// drifts.
    fn write_annotation_body(&mut self, body: super::CommentBody) -> io::Result<()> {
        self.writer.write_str("(body ")?;
        write_span(self.writer, body.span())?;
        self.writer.write_str(" (normalized ")?;
        let normalized = self
            .document
            .normalized_comment_body(body)
            .ok_or_else(|| invalid_span("comment body", body.span()))?;
        write_quoted(self.writer, &normalized)?;
        self.writer.write_str("))")
    }

    /// A `STRING_VALUE` projected as its decoded contents, or `none`.
    fn write_optional_string_literal(&mut self, literal: Option<StringLiteral>) -> io::Result<()> {
        let Some(literal) = literal else {
            return self.writer.write_str("none");
        };
        let decoded = self
            .document
            .decoded_string_literal(literal)
            .ok_or_else(|| invalid_span("string literal", literal.span()))?;
        write_quoted(self.writer, &decoded)
    }

    /// One projection for a metadata feature, shared by every scope that owns one.
    ///
    /// This was a contentless `(metadata-annotation)` marker: neither the annotated type, the
    /// optional declared name, nor the `about` targets were observable, so a snapshot could not
    /// tell `@Safety;` from `@Security about X;`.
    fn write_metadata_annotation(
        &mut self,
        annotation: &super::MetadataAnnotation,
    ) -> io::Result<()> {
        self.writer.write_str("(metadata-annotation (prefixes")?;
        for prefix in &annotation.prefixes {
            self.writer.write_char(' ')?;
            self.write_metadata_keyword_usage(&prefix.value)?;
        }
        self.writer.write_str(") (introducer ")?;
        self.writer.write_str(match annotation.introducer {
            super::MetadataFeatureIntroducer::At { .. } => "at",
            super::MetadataFeatureIntroducer::Metadata { .. } => "metadata",
        })?;
        self.writer.write_str(") (declared-name ")?;
        match &annotation.declared_name {
            Some(declared) => {
                self.writer.write_str("(name ")?;
                self.write_optional_name(declared.value.identification.name)?;
                self.writer.write_str(") (short-name ")?;
                self.write_optional_name(declared.value.identification.short_name)?;
                self.writer.write_str(") (typed-by ")?;
                self.writer.write_str(match declared.value.typed_by {
                    super::MetadataTypedBy::Colon => "colon",
                    super::MetadataTypedBy::TypedBy => "typed-by",
                })?;
                self.writer.write_char(')')?;
            }
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (type ")?;
        self.write_reference(annotation.type_reference)?;
        self.writer.write_str(") (about")?;
        for target in &annotation.about_targets {
            self.writer.write_char(' ')?;
            self.write_reference(*target)?;
        }
        self.writer.write_str(") ")?;
        self.write_metadata_body(&annotation.body)?;
        self.writer.write_char(')')
    }

    /// `AttributeBody`, with its members.
    ///
    /// `UsageBody = DefinitionBody`, so this one container is the body of every attribute, item
    /// and metadata definition and usage in the language. It used to project as
    /// `(body brace (element-count N))` -- a number -- so every member of six owning families was
    /// invisible to the end-to-end contract, a part usage among them: `item def A { ref part c :
    /// C; }` (`Simple Tests/ItemTest.sysml:7`) showed nothing at all. The match is exhaustive, so
    /// a new member of this scope is a compile error here rather than a silently missing node.
    fn write_attribute_body(&mut self, body: &super::AttributeBody) -> io::Result<()> {
        match body {
            super::AttributeBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::AttributeBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    self.write_attribute_body_element(&mut first, element)?;
                }
                self.writer.write_char(')')
            }
        }
    }

    /// One `AttributeBody` member, projected on its own so `MetadataBody` -- whose
    /// `DefinitionMember` alternative reuses this same member set -- projects it identically
    /// rather than through a second, drifting copy of the match.
    ///
    /// `first` is the caller's separator state: several arms write their own marker rather than
    /// a plain item prefix, so it is threaded rather than handled once here.
    fn write_attribute_body_element(
        &mut self,
        first: &mut bool,
        element: &Node<super::AttributeBodyElement>,
    ) -> io::Result<()> {
        match &element.value {
            super::AttributeBodyElement::Dependency(dependency) => {
                self.write_item_prefix(first)?;
                self.write_dependency(&dependency.value)?;
            }
            super::AttributeBodyElement::ExtendedDefinition(member) => {
                self.write_item_prefix(first)?;
                self.write_extended_definition(&member.value)?;
            }
            super::AttributeBodyElement::ExtendedUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_extended_usage(&member.value)?;
            }
            super::AttributeBodyElement::Error(error) => {
                self.write_item_prefix(first)?;
                self.write_malformed(&error.value, &element.span)?;
            }
            super::AttributeBodyElement::Unsupported(unsupported) => {
                self.write_item_prefix(first)?;
                self.write_unsupported(&unsupported.value, &element.span)?;
            }
            super::AttributeBodyElement::Annotating(member) => {
                self.write_item_prefix(first)?;
                self.write_annotating_member(member)?;
            }
            super::AttributeBodyElement::AttributeUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_attribute_usage(&usage.value)?;
            }
            super::AttributeBodyElement::DefaultReferenceUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_default_reference_usage(&usage.value)?;
            }
            super::AttributeBodyElement::PartUsage(member) => {
                self.write_part_usage_member(first, &member.value)?;
            }
            super::AttributeBodyElement::ItemUsage(usage) => {
                self.write_item_usage_member(first, &usage.value)?;
            }
            super::AttributeBodyElement::OccurrenceUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_occurrence(&member.value)?;
            }
            super::AttributeBodyElement::RequirementUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_requirement_usage(&usage.value)?;
            }
            super::AttributeBodyElement::ConcernUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_concern_usage(&usage.value)?;
            }
            super::AttributeBodyElement::Satisfy(usage) => {
                self.write_item_prefix(first)?;
                self.write_satisfy_requirement_usage(&usage.value)?;
            }
            super::AttributeBodyElement::SuccessionUsage(member) => {
                self.write_succession_usage(first, &member.value)?;
            }
            super::AttributeBodyElement::RefDecl(declaration) => {
                self.write_item_prefix(first)?;
                self.write_ref_declaration(&declaration.value)?;
            }
            super::AttributeBodyElement::MetadataKeywordUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_metadata_keyword_usage(&member.value)?;
            }
            super::AttributeBodyElement::AttributeDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_attribute_definition(&definition.value)?;
            }
            super::AttributeBodyElement::Connect(_member) => {
                self.write_marker(first, "connect")?;
            }
            super::AttributeBodyElement::AssertConstraint(constraint) => {
                self.write_item_prefix(first)?;
                self.write_assert_constraint(&constraint.value)?;
            }
            super::AttributeBodyElement::KermlFeature(member) => {
                self.write_item_prefix(first)?;
                self.write_kerml_feature(&member.value)?;
            }
            super::AttributeBodyElement::Invariant(_member) => {
                self.write_marker(first, "invariant")?;
            }
            super::AttributeBodyElement::KermlConnector(member) => {
                self.write_item_prefix(first)?;
                self.write_kerml_connector(&member.value)?;
            }
            super::AttributeBodyElement::KermlClassifier(declaration) => {
                self.write_item_prefix(first)?;
                self.write_kerml_classifier(&declaration.value)?;
            }
            super::AttributeBodyElement::Bind(_member) => {
                self.write_marker(first, "bind")?;
            }
            super::AttributeBodyElement::Connection(member) => {
                self.write_item_prefix(first)?;
                self.write_connection_usage(&member.value)?;
            }
            super::AttributeBodyElement::CalcDef(_member) => {
                self.write_marker(first, "calc-def")?;
            }
            super::AttributeBodyElement::CalcUsage(_member) => {
                self.write_marker(first, "calc-usage")?;
            }
            super::AttributeBodyElement::ConstraintUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_constraint_usage(&usage.value)?;
            }
            super::AttributeBodyElement::VariantUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_variant_usage(&usage.value)?;
            }
        }
        Ok(())
    }

    /// `ItemDefinition = OccurrenceDefinitionPrefix 'item' 'def' Definition` (SysML BNF 613).
    ///
    /// Was a contentless `(item-def)` marker in all six scopes that own one, so nothing it
    /// declared appeared anywhere -- including a part usage, which is why `item def A { ref part
    /// c : C; }` (`Simple Tests/ItemTest.sysml:7`) had no projection at all.
    fn write_item_definition(&mut self, definition: &super::ItemDef) -> io::Result<()> {
        self.writer.write_str("(item-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_definition_modifiers(definition.definition_prefix.as_ref())?;
        write!(
            self.writer,
            ") (individual {}) (specializes ",
            definition.is_individual
        )?;
        match &definition.specializes {
            Some(typing) => self.write_typing(&typing.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_attribute_body(&definition.body)?;
        self.writer.write_char(')')
    }

    /// `AttributeDefinition = DefinitionPrefix 'attribute' 'def' Definition` (SysML BNF 600).
    ///
    /// Was a contentless `(attribute-def)` marker in all seven scopes that own one.
    fn write_attribute_definition(&mut self, definition: &super::AttributeDef) -> io::Result<()> {
        self.writer.write_str("(attribute-def (declaration-name ")?;
        self.write_usage_declaration_name(definition.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(definition.short_name)?;
        self.write_definition_modifiers(definition.definition_prefix.as_ref())?;
        self.writer.write_str(") (typing ")?;
        match &definition.typing {
            Some(typing) => self.write_typing(&typing.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(definition.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&definition.multiplicity_modifiers)?;
        self.writer.write_str(" (value ")?;
        match &definition.value {
            Some(value) => self.write_feature_value(&value.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_attribute_body(&definition.body)?;
        self.writer.write_char(')')
    }

    /// `VariantUsageMember : VariantMembership = MemberPrefix 'variant' VariantUsageElement`
    /// (SysML BNF 251).
    ///
    /// Was a contentless `(variant-usage)` marker in every scope that owns one, so the nested
    /// usage a typed variant declares -- a part usage among the six kinds `VariantUsageElement`
    /// reaches here -- was invisible, and the untyped `variant name { … }` form showed neither
    /// its target nor its body.
    fn write_variant_usage(&mut self, usage: &super::VariantUsage) -> io::Result<()> {
        self.writer.write_str("(variant-usage (target ")?;
        match &usage.form {
            super::VariantUsageForm::Reference { reference, .. } => {
                self.write_reference(*reference)?
            }
            super::VariantUsageForm::Typed(_) => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (usage ")?;
        match &usage.form {
            super::VariantUsageForm::Reference { .. } => self.writer.write_str("none")?,
            super::VariantUsageForm::Typed(super::VariantTypedUsage::CaseUsage(member)) => {
                self.write_case_usage(&member.value)?
            }
            super::VariantUsageForm::Typed(super::VariantTypedUsage::AnalysisCaseUsage(member)) => {
                self.write_analysis_case_usage(&member.value)?
            }
            super::VariantUsageForm::Typed(super::VariantTypedUsage::VerificationCaseUsage(
                member,
            )) => self.write_verification_case_usage(&member.value)?,
            super::VariantUsageForm::Typed(super::VariantTypedUsage::UseCaseUsage(member)) => {
                self.write_use_case_usage(&member.value)?
            }
            super::VariantUsageForm::Typed(super::VariantTypedUsage::State(member)) => {
                self.write_state_usage(&member.value)?
            }
            super::VariantUsageForm::Typed(super::VariantTypedUsage::Calculation(member)) => {
                self.write_calculation_usage(&member.value)?
            }
            super::VariantUsageForm::Typed(super::VariantTypedUsage::Constraint(member)) => {
                self.write_constraint_usage(&member.value)?
            }
            super::VariantUsageForm::Typed(super::VariantTypedUsage::Part(usage)) => {
                self.write_part_usage(&usage.value)?
            }
            super::VariantUsageForm::Typed(super::VariantTypedUsage::Item(usage)) => {
                self.write_item_usage(&usage.value)?
            }
            super::VariantUsageForm::Typed(super::VariantTypedUsage::Attribute(usage)) => {
                self.write_attribute_usage(&usage.value)?
            }
            super::VariantUsageForm::Typed(super::VariantTypedUsage::Port(usage)) => {
                self.write_port_usage(&usage.value)?
            }
            super::VariantUsageForm::Typed(super::VariantTypedUsage::Action(usage)) => {
                self.write_action_usage(&usage.value)?
            }
            super::VariantUsageForm::Typed(super::VariantTypedUsage::Perform(_usage)) => {
                self.writer.write_str("(perform)")?
            }
            super::VariantUsageForm::Typed(super::VariantTypedUsage::Requirement(_usage)) => {
                self.writer.write_str("(requirement-usage)")?
            }
        }
        self.writer.write_str(") ")?;
        match &usage.form {
            super::VariantUsageForm::Reference {
                body: Some(body), ..
            } => self.write_ref_body(body)?,
            super::VariantUsageForm::Reference { body: None, .. }
            | super::VariantUsageForm::Typed(_) => self.writer.write_str("(body absent)")?,
        }
        self.writer.write_char(')')
    }

    /// `MetadataUsage = ( '@' | 'metadata' ) MetadataUsageDeclaration ( 'about' … )?
    /// MetadataBody` (SysML BNF 1673).
    ///
    /// Its body has its own metadata-reference member grammar; it is not an `AttributeBody`.
    fn write_metadata_usage(&mut self, usage: &super::MetadataUsage) -> io::Result<()> {
        self.writer
            .write_str("(metadata-usage (declaration-name ")?;
        self.write_optional_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        self.writer.write_str(") (type ")?;
        self.write_reference(usage.type_reference)?;
        self.writer.write_str(") (about")?;
        for target in &usage.about_targets {
            self.writer.write_char(' ')?;
            self.write_reference(*target)?;
        }
        self.writer.write_str(") ")?;
        self.write_metadata_body(&usage.body)?;
        self.writer.write_char(')')
    }

    /// `AssignmentNode` (SysML BNF 8.2.2.17.5): the `then`, the shared `ActionNodePrefix` and both
    /// operand expressions.
    fn write_assign(&mut self, assign: &super::AssignStmt) -> io::Result<()> {
        write!(self.writer, "(assign (then {}) ", assign.is_then)?;
        self.write_action_node_prefix(&assign.prefix)?;
        self.writer.write_str(" (target ")?;
        self.write_expression(&assign.lhs)?;
        self.writer.write_str(") (value ")?;
        self.write_expression(&assign.rhs)?;
        self.writer.write_str("))")
    }

    /// The semicolon form of `TerminateNode` (SysML BNF 1116-1121).
    fn write_terminate_statement(&mut self, terminate: &super::TerminateStmt) -> io::Result<()> {
        write!(self.writer, "(terminate (then {}) ", terminate.is_then)?;
        self.write_action_node_prefix(&terminate.prefix)?;
        self.writer.write_str(" (target ")?;
        match &terminate.target {
            Some(target) => self.write_expression(target)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str("))")
    }

    /// `MetadataDefinition = 'metadata' 'def' Definition` (SysML BNF 1670).
    fn write_metadata_definition(&mut self, definition: &super::MetadataDef) -> io::Result<()> {
        self.writer.write_str("(metadata-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        write!(
            self.writer,
            ") (abstract {}) (specializes ",
            definition.is_abstract
        )?;
        match &definition.specializes {
            Some(typing) => self.write_typing(&typing.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_attribute_body(&definition.body)?;
        self.writer.write_char(')')
    }

    /// `MetadataBody` owns keyword-less reference redefinitions, not attribute declarations.
    fn write_metadata_body(&mut self, body: &super::MetadataBody) -> io::Result<()> {
        match body {
            super::MetadataBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::MetadataBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        super::MetadataBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        super::MetadataBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        super::MetadataBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        super::MetadataBodyElement::Usage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_body_usage(&usage.value)?;
                        }
                        super::MetadataBodyElement::Definition(member) => {
                            self.write_attribute_body_element(&mut first, member)?;
                        }
                        super::MetadataBodyElement::Alias(alias) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_alias_definition(&alias.value)?;
                        }
                        super::MetadataBodyElement::Import(import) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_import(&import.value)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_metadata_body_usage(&mut self, usage: &super::MetadataBodyUsage) -> io::Result<()> {
        self.writer.write_str("(metadata-body-usage (reference ")?;
        self.writer.write_str(if usage.ref_span.is_some() {
            "true"
        } else {
            "false"
        })?;
        self.writer.write_str(") (redefinition-operator ")?;
        match &usage.operator {
            Some(super::MetadataBodyRedefinitionOperator::ColonGreaterGreater { .. }) => {
                self.writer.write_str("colon-greater-greater")?
            }
            Some(super::MetadataBodyRedefinitionOperator::Redefines { .. }) => {
                self.writer.write_str("redefines")?
            }
            None => self.writer.write_str("implicit")?,
        }
        self.writer.write_str(") (target ")?;
        self.write_reference(usage.target)?;
        self.writer.write_str(") (value ")?;
        if let Some(value) = &usage.value {
            self.write_feature_value(&value.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_metadata_body(&usage.body)?;
        self.writer.write_char(')')
    }

    /// One projection for the `#` spelling of a metadata reference, shared by every scope that
    /// owns one.
    ///
    /// This was a contentless `(metadata-keyword-usage)` marker whose only typed content -- the
    /// referenced metadata type -- was an unqualifiable `String` copied out of the source. The
    /// body distinguishes the two `#` productions: `none` is `PrefixMetadataMember`, a body is
    /// `ExtendedUsage` with an empty declaration.
    fn write_metadata_keyword_usage(
        &mut self,
        usage: &super::MetadataKeywordUsage,
    ) -> io::Result<()> {
        self.writer.write_str("(metadata-keyword-usage (type ")?;
        self.write_reference(usage.reference)?;
        self.writer.write_str(") ")?;
        match &usage.body {
            Some(body) => self.write_attribute_body(body)?,
            None => self.writer.write_str("(body none)")?,
        }
        self.writer.write_char(')')
    }

    fn write_annotating_member(&mut self, member: &super::AnnotatingMember) -> io::Result<()> {
        match member {
            super::AnnotatingMember::Doc(doc) => {
                self.writer.write_str("(doc (name ")?;
                match doc
                    .value
                    .identification
                    .as_ref()
                    .and_then(|i| i.name.as_ref())
                {
                    Some(name) => self.write_name(*name)?,
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_str(") (short-name ")?;
                self.write_optional_name(
                    doc.value
                        .identification
                        .as_ref()
                        .and_then(|ident| ident.short_name),
                )?;
                self.writer.write_str(") (locale ")?;
                self.write_optional_string_literal(doc.value.locale)?;
                self.writer.write_str(") ")?;
                self.write_annotation_body(doc.value.body)?;
                self.writer.write_char(')')
            }
            // The keyword and the locale are grammatical facts, not formatting: a comment member
            // emitted without its authored keyword becomes a bare block comment, which reparses
            // as trivia and disappears. A bare `(comment)` marker could not tell the two
            // spellings apart, so it names them.
            super::AnnotatingMember::Comment(comment) => {
                self.write_comment_annotation(&comment.value)
            }
            super::AnnotatingMember::TextualRep(rep) => {
                self.writer.write_str("(textual-rep (name ")?;
                match rep
                    .value
                    .rep_identification
                    .as_ref()
                    .and_then(|i| i.name.as_ref())
                {
                    Some(name) => self.write_name(*name)?,
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_str(") (language ")?;
                self.write_optional_string_literal(rep.value.language)?;
                self.writer.write_str(") ")?;
                self.write_annotation_body(rep.value.body)?;
                self.writer.write_char(')')
            }
            super::AnnotatingMember::MetadataAnnotation(annotation) => {
                self.write_metadata_annotation(&annotation.value)
            }
        }
    }

    fn write_end(&mut self, end: &super::EndDecl) -> io::Result<()> {
        // `DefaultReferenceUsage = ( isEnd ?= 'end' )? RefPrefix …` (SysML BNF 630). Projected so
        // an authored `end derived x : T;` is observable here and not only through `FORMAT`.
        self.writer.write_str("(end (prefix (direction ")?;
        self.write_direction(end.ref_prefix.direction.as_ref().map(|node| node.value))?;
        write!(
            self.writer,
            ") (derived {}) (constant {}) (variance ",
            end.ref_prefix.derived_span.is_some(),
            end.ref_prefix.constant_span.is_some()
        )?;
        match end.ref_prefix.variance.as_ref().map(|node| node.value) {
            Some(super::DefinitionPrefix::Abstract) => self.writer.write_str("abstract")?,
            Some(super::DefinitionPrefix::Variation) => self.writer.write_str("variation")?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(")) (introducer ")?;
        match &end.introducer {
            EndDeclIntroducer::Bare => self.writer.write_str("bare")?,
            EndDeclIntroducer::Reference { keyword_span } => {
                self.writer.write_str("(reference ")?;
                write_span(self.writer, keyword_span)?;
                self.writer.write_char(')')?;
            }
            EndDeclIntroducer::KerMLFeature { keyword_span } => {
                self.writer.write_str("(kerml-feature ")?;
                write_span(self.writer, keyword_span)?;
                self.writer.write_char(')')?;
            }
        }
        self.writer.write_str(")")?;
        self.write_extension_keywords(&end.extension_keywords)?;
        self.writer.write_str(" (short-name ")?;
        self.write_optional_name(end.short_name)?;
        self.writer.write_str(") (identity ")?;
        match &end.identity {
            EndIdentity::Anonymous => self.writer.write_str("anonymous")?,
            EndIdentity::Declaration(name) => {
                self.writer.write_str("(declaration (name ")?;
                self.write_name(*name)?;
                self.writer.write_str(") ")?;
                write_span(self.writer, name.span())?;
                self.writer.write_char(')')?;
            }
        }
        self.writer.write_str(") (typing ")?;
        if let Some(typing) = &end.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_single_target_subsettings("references", &end.references)?;
        self.writer.write_char(' ')?;
        if let Some(subsets) = &end.subsets {
            self.write_optional_subsetting("subsets", Some(subsets))?;
            self.writer.write_char(' ')?;
        }
        self.writer.write_str("(multiplicity ")?;
        self.write_multiplicity_clause(end.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_optional_subsetting("redefines", end.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("crosses", &end.crosses)?;
        self.writer.write_char(')')
    }

    fn write_return_declaration(&mut self, declaration: &super::ReturnDecl) -> io::Result<()> {
        self.writer.write_str("(return-declaration (name ")?;
        self.write_optional_name(declaration.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(declaration.short_name)?;
        self.writer.write_str("))")
    }

    fn write_case_return(&mut self, declaration: &super::CaseReturnDecl) -> io::Result<()> {
        self.writer.write_str("(case-return (declaration ")?;
        self.write_optional_name(declaration.declaration_name)?;
        self.writer.write_str(") (target ")?;
        if let Some(reference) = declaration.target {
            self.write_reference(reference)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (type ")?;
        if let Some(reference) = declaration.type_name {
            self.write_reference(reference)?;
        } else {
            self.writer.write_str("none")?;
        }
        // The trailing `:>>` clause is a different fact from `target` (the leading anonymous
        // form), so it is projected separately rather than folded into it.
        self.writer.write_str(") (redefines ")?;
        if let Some(redefines) = &declaration.redefines {
            self.write_subsetting(&redefines.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (feature-kind ")?;
        match declaration.feature_kind {
            Some(CaseReturnFeatureKind::Part) => self.writer.write_str("part")?,
            Some(CaseReturnFeatureKind::Attribute) => self.writer.write_str("attribute")?,
            None => self.writer.write_str("none")?,
        }
        write!(
            self.writer,
            ") (subsetting {}) (value ",
            declaration.is_subsetting
        )?;
        if let Some(value) = &declaration.value {
            self.write_feature_value(&value.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str("))")
    }

    fn write_feature_value(&mut self, value: &FeatureValue) -> io::Result<()> {
        self.writer.write_str("(feature-value (kind ")?;
        match value.kind {
            FeatureValueKind::Bind => self.writer.write_str("bind")?,
            FeatureValueKind::Assign => self.writer.write_str("assign")?,
        }
        write!(self.writer, ") (default {}) (expression ", value.is_default)?;
        self.write_expression(&value.expression)?;
        self.writer.write_str("))")
    }

    fn write_typing(&mut self, relationship: &TypingRelationship) -> io::Result<()> {
        self.writer.write_str("(typing (kind ")?;
        match relationship.kind {
            TypingKind::Typing => self.writer.write_str("typing")?,
            TypingKind::Subclassification => self.writer.write_str("subclassification")?,
        }
        write!(
            self.writer,
            ") (conjugated {}) (implied {}) (targets",
            relationship.is_conjugated, relationship.is_implied
        )?;
        for reference in &relationship.target {
            self.writer.write_char(' ')?;
            self.write_reference(*reference)?;
        }
        self.writer.write_str("))")
    }

    /// The three nested case usages (`use case`, `case`, `verification`) are the same declaration
    /// shape under different keywords, so they project through one writer. The type and subsets
    /// targets are named rather than reduced to a marker because the declaration's tail used to
    /// be discarded outright, and a marker could not show that it no longer is.
    fn write_case_like_usage(
        &mut self,
        label: &str,
        name: Option<DeclarationName>,
        short_name: Option<DeclarationName>,
        is_abstract: bool,
        typing: Option<&Node<TypingRelationship>>,
        subsets: Option<&Node<SubsettingRelationship>>,
    ) -> io::Result<()> {
        self.writer.write_str("(")?;
        self.writer.write_str(label)?;
        self.writer.write_str(" (name ")?;
        self.write_optional_name(name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(short_name)?;
        self.writer.write_str(") (abstract ")?;
        self.writer
            .write_str(if is_abstract { "true" } else { "false" })?;
        self.writer.write_str(") (type ")?;
        if let Some(typing) = typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (subsets ")?;
        if let Some(subsets) = subsets {
            self.write_subsetting(&subsets.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str("))")
    }

    /// `AnalysisCaseUsage = OccurrenceUsagePrefix 'analysis' ConstraintUsageDeclaration
    /// CaseBody` (SysML textual BNF 1533-1535). It used to project as a contentless marker, so
    /// snapshots could not distinguish Systems Library's `ref analysis self ...` from a bare
    /// analysis usage or prove that the competing `ref` prefix had been retained.
    fn write_analysis_case_usage(&mut self, usage: &super::AnalysisCaseUsage) -> io::Result<()> {
        self.writer.write_str("(analysis-case-usage ")?;
        self.write_occurrence_usage_prefix(&usage.prefix)?;
        self.writer.write_str(" (name ")?;
        self.write_optional_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        self.writer.write_str(") (type ")?;
        if let Some(typing) = &usage.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_use_case_body(&usage.body)?;
        self.writer.write_char(')')
    }

    fn write_subsetting(&mut self, relationship: &SubsettingRelationship) -> io::Result<()> {
        self.writer.write_str("(relationship (kind ")?;
        match relationship.kind {
            SubsettingKind::Subsets => self.writer.write_str("subsets")?,
            SubsettingKind::References => self.writer.write_str("references")?,
            SubsettingKind::Redefines => self.writer.write_str("redefines")?,
            SubsettingKind::Crosses => self.writer.write_str("crosses")?,
            SubsettingKind::Intersects => self.writer.write_str("intersects")?,
        }
        write!(
            self.writer,
            ") (implied {}) (targets",
            relationship.is_implied
        )?;
        for reference in &relationship.target {
            self.writer.write_char(' ')?;
            self.write_reference(*reference)?;
        }
        self.writer.write_str("))")
    }

    fn write_optional_subsetting(
        &mut self,
        role: &str,
        relationship: Option<&Node<SubsettingRelationship>>,
    ) -> io::Result<()> {
        write!(self.writer, "({role} ")?;
        if let Some(relationship) = relationship {
            self.write_subsetting(&relationship.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_char(')')
    }

    fn write_single_target_subsetting(
        &mut self,
        role: &str,
        clause: &Node<super::SingleTargetSubsetting>,
    ) -> io::Result<()> {
        let spelling = match clause.value.spelling {
            super::SubsettingSpelling::Operator => "operator",
            super::SubsettingSpelling::Keyword => "keyword",
        };
        write!(
            self.writer,
            "(relationship (kind {role}) (spelling {spelling}) (target "
        )?;
        self.write_reference(clause.value.target)?;
        self.writer.write_str("))")
    }

    fn write_single_target_subsettings(
        &mut self,
        role: &str,
        clauses: &[Node<super::SingleTargetSubsetting>],
    ) -> io::Result<()> {
        write!(self.writer, "({role}")?;
        if clauses.is_empty() {
            self.writer.write_str(" none")?;
        }
        for clause in clauses {
            self.writer.write_char(' ')?;
            self.write_single_target_subsetting(role, clause)?;
        }
        self.writer.write_char(')')
    }

    fn write_connect(&mut self, connect: &super::Connect) -> io::Result<()> {
        self.writer.write_str("(connect ")?;
        self.write_occurrence_usage_prefix(&connect.prefix)?;
        self.writer.write_str(" (visibility ")?;
        self.writer
            .write_str(visibility_name(connect.membership.visibility))?;
        self.writer.write_str(") ")?;
        self.write_connector_part(&connect.connector)?;
        self.writer.write_char(' ')?;
        self.write_ref_body(&connect.body)?;
        self.writer.write_str(" ")?;
        self.write_optional_subsetting("subsets", connect.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", connect.redefines.as_ref())?;
        self.writer.write_char(')')
    }

    fn write_connector_part(&mut self, part: &super::ConnectorPart) -> io::Result<()> {
        match part {
            super::ConnectorPart::Binary { from, to } => {
                self.writer.write_str("(binary (from ")?;
                self.write_connection_end(&from.value)?;
                self.writer.write_str(") (to ")?;
                self.write_connection_end(&to.value)?;
                self.writer.write_str("))")
            }
            super::ConnectorPart::Nary {
                first,
                second,
                remaining,
            } => {
                self.writer.write_str("(nary")?;
                for end in [first, second].into_iter().chain(remaining) {
                    self.writer.write_str(" (end ")?;
                    self.write_connection_end(&end.value)?;
                    self.writer.write_char(')')?;
                }
                self.writer.write_char(')')
            }
        }
    }

    /// A `ConnectorEnd`: its span when it extends past the target, its multiplicity and its
    /// declared name and operator spelling when authored, then the target.
    fn write_connection_end(&mut self, end: &super::ConnectionEnd) -> io::Result<()> {
        if end.declared_name.is_some() || end.multiplicity.is_some() {
            self.writer.write_str("(end-span ")?;
            write_span(self.writer, &end.span)?;
            self.writer.write_str(") ")?;
        }
        if let Some(multiplicity) = &end.multiplicity {
            self.writer.write_str("(multiplicity ")?;
            self.write_multiplicity_clause(Some(multiplicity))?;
            self.writer.write_str(") ")?;
        }
        if let Some(declared) = &end.declared_name {
            self.write_connector_end_name(declared)?;
            self.writer.write_char(' ')?;
        }
        self.write_expression(&end.expression)
    }

    fn write_connector_end_name(&mut self, declared: &super::ConnectorEndName) -> io::Result<()> {
        self.writer.write_str("(declared-name ")?;
        self.write_name(declared.name)?;
        self.writer.write_str(") (operator ")?;
        self.writer.write_str(match declared.operator {
            super::InterfaceEndReferenceOperator::Symbol { .. } => "::>",
            super::InterfaceEndReferenceOperator::Keyword { .. } => "references",
        })?;
        self.writer.write_char(')')
    }

    /// A KerML `binding` member owns a `TypeBody`; project it rather than reducing the member to
    /// a marker so nested annotating members remain observable.
    fn write_bind(&mut self, bind: &super::KermlBindingMember) -> io::Result<()> {
        self.writer.write_str("(binding (all ")?;
        self.writer.write_str(if bind.all_span.is_some() {
            "true"
        } else {
            "false"
        })?;
        self.writer.write_str(") (name ")?;
        self.write_optional_name(bind.name)?;
        self.writer.write_str(") ")?;
        self.write_feature_specializations(&bind.specializations)?;
        self.writer.write_str(" (multiplicity ")?;
        self.write_multiplicity_clause(bind.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&bind.multiplicity_modifiers)?;
        self.writer.write_str(" (inline-ends ")?;
        if let Some(pair) = &bind.inline_ends {
            self.writer.write_str("(pair (of ")?;
            self.writer.write_str(if pair.value.of_span.is_some() {
                "true"
            } else {
                "false"
            })?;
            self.writer.write_str(") (left ")?;
            self.write_kerml_connector_end(&pair.value.left.value)?;
            self.writer.write_str(") (right ")?;
            self.write_kerml_connector_end(&pair.value.right.value)?;
            self.writer.write_str("))")?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_calc_def_body(&bind.body)?;
        self.writer.write_char(')')
    }

    /// `InterfaceUsage` is a member-bearing production in all three of its declaration forms.
    /// Project the form and typed body so a regular comment cannot be invisible in a snapshot.
    fn write_interface_usage(&mut self, usage: &super::InterfaceUsage) -> io::Result<()> {
        self.writer.write_str("(interface-usage (form ")?;
        let (prefix, declaration, part, body) = match usage {
            super::InterfaceUsage::TypedConnect {
                prefix,
                name,
                short_name,
                interface_type,
                multiplicity,
                multiplicity_modifiers,
                references,
                part,
                body,
                ..
            } => {
                self.writer.write_str("typed-connect")?;
                (
                    prefix,
                    Some((
                        *name,
                        *short_name,
                        *interface_type,
                        multiplicity,
                        multiplicity_modifiers,
                        references,
                    )),
                    Some(part),
                    body,
                )
            }
            super::InterfaceUsage::Connection {
                prefix, part, body, ..
            } => {
                self.writer.write_str("connection")?;
                (prefix, None, Some(part), body)
            }
            super::InterfaceUsage::Declaration {
                prefix,
                name,
                short_name,
                interface_type,
                multiplicity,
                multiplicity_modifiers,
                references,
                body,
                ..
            } => {
                self.writer.write_str("declaration")?;
                (
                    prefix,
                    Some((
                        *name,
                        *short_name,
                        *interface_type,
                        multiplicity,
                        multiplicity_modifiers,
                        references,
                    )),
                    None,
                    body,
                )
            }
        };
        self.writer.write_str(") ")?;
        self.write_occurrence_usage_prefix(prefix)?;
        if let Some((name, short_name, interface_type, multiplicity, modifiers, references)) =
            declaration
        {
            self.writer.write_str(" (name ")?;
            self.write_optional_name(name)?;
            self.writer.write_str(") (short-name ")?;
            self.write_optional_name(short_name)?;
            self.writer.write_str(") (type ")?;
            match interface_type {
                Some(reference) => self.write_reference(reference)?,
                None => self.writer.write_str("none")?,
            }
            self.writer.write_str(") (multiplicity ")?;
            self.write_multiplicity_clause(multiplicity.as_deref())?;
            self.writer.write_str(") ")?;
            self.write_multiplicity_modifiers(modifiers)?;
            if !references.is_empty() {
                self.writer.write_char(' ')?;
                self.write_single_target_subsettings("references", references)?;
            }
        }
        self.writer.write_str(" (part ")?;
        if let Some(part) = part {
            self.write_interface_part(&part.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_interface_usage_body(body)?;
        self.writer.write_char(')')
    }

    fn write_interface_part(&mut self, part: &super::InterfacePart) -> io::Result<()> {
        match part {
            super::InterfacePart::Binary { from, to, .. } => {
                self.writer.write_str("(binary (from ")?;
                self.write_interface_end(&from.value)?;
                self.writer.write_str(") (to ")?;
                self.write_interface_end(&to.value)?;
                self.writer.write_str("))")
            }
            super::InterfacePart::Nary { ends, .. } => {
                self.writer.write_str("(nary")?;
                for member in ends {
                    self.writer.write_str(" ")?;
                    self.write_interface_end(&member.end.value)?;
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_interface_end(&mut self, end: &super::InterfaceEnd) -> io::Result<()> {
        self.writer.write_str("(interface-end (multiplicity ")?;
        self.write_multiplicity_clause(end.multiplicity.as_ref())?;
        self.writer.write_str(") (target ")?;
        match &end.target {
            super::InterfaceEndTarget::Direct(target) => self.write_reference(*target)?,
            super::InterfaceEndTarget::Named {
                name,
                operator,
                target,
            } => {
                self.writer.write_str("(named (name ")?;
                self.write_name(*name)?;
                self.writer.write_str(") (references ")?;
                match operator {
                    super::InterfaceEndReferenceOperator::Symbol { .. } => {
                        self.writer.write_str("symbol")?
                    }
                    super::InterfaceEndReferenceOperator::Keyword { .. } => {
                        self.writer.write_str("keyword")?
                    }
                }
                self.writer.write_str(") (target ")?;
                self.write_reference(*target)?;
                self.writer.write_str("))")?;
            }
        }
        self.writer.write_str("))")
    }

    fn write_interface_usage_body(
        &mut self,
        body: &super::Body<super::InterfaceUsageBodyElement>,
    ) -> io::Result<()> {
        match body {
            super::Body::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::Body::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        super::InterfaceUsageBodyElement::Dependency(dependency) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_dependency(&dependency.value)?;
                        }
                        super::InterfaceUsageBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        super::InterfaceUsageBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        super::InterfaceUsageBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        super::InterfaceUsageBodyElement::RefRedef {
                            target,
                            value,
                            body,
                        } => {
                            self.write_item_prefix(&mut first)?;
                            self.writer.write_str("(ref-redef (target ")?;
                            self.write_reference(*target)?;
                            self.writer.write_str(") (value ")?;
                            self.write_expression(value)?;
                            self.writer.write_str(") ")?;
                            self.write_ref_body(body)?;
                            self.writer.write_char(')')?;
                        }
                        super::InterfaceUsageBodyElement::EndDecl(end) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_end(&end.value)?;
                        }
                        super::InterfaceUsageBodyElement::AttributeUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_usage(&usage.value)?;
                        }
                        super::InterfaceUsageBodyElement::InterfaceUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_interface_usage(&usage.value)?;
                        }
                        super::InterfaceUsageBodyElement::PartUsage(part) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_part_usage(&part.value)?;
                        }
                        super::InterfaceUsageBodyElement::PortUsage(port) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_port_usage(&port.value)?;
                        }
                        super::InterfaceUsageBodyElement::SuccessionUsage(member) => {
                            self.write_succession_usage(&mut first, &member.value)?;
                        }
                        super::InterfaceUsageBodyElement::FlowUsage(flow) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_flow_usage(&flow.value)?;
                        }
                        super::InterfaceUsageBodyElement::Perform(perform) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_perform(&perform.value)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_perform_target(&mut self, target: &super::PerformActionTarget) -> io::Result<()> {
        match target {
            super::PerformActionTarget::Action(declaration) => {
                self.writer.write_str("(action ")?;
                self.write_usage_declaration(&declaration.value)?;
                self.writer.write_char(')')?;
            }
            super::PerformActionTarget::Reference {
                action,
                specialization,
            } => {
                self.writer.write_str("(reference (action ")?;
                self.write_reference(*action)?;
                self.writer.write_str(") (specialization ")?;
                match specialization {
                    Some(declaration) => self.write_usage_declaration(&declaration.value)?,
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_str("))")?;
            }
        }
        Ok(())
    }

    fn write_perform(&mut self, perform: &super::Perform) -> io::Result<()> {
        self.writer.write_str("(perform (target ")?;
        self.write_perform_target(&perform.target)?;
        self.writer.write_str(") (value ")?;
        if let Some(value) = &perform.value {
            self.write_feature_value(&value.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_perform_body(&perform.body)?;
        self.writer.write_char(')')
    }

    fn write_perform_body(&mut self, body: &PerformBody) -> io::Result<()> {
        match body {
            PerformBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            PerformBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        PerformBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        PerformBodyElement::InOut(binding) => {
                            self.write_item_prefix(&mut first)?;
                            self.writer.write_str("(binding (direction ")?;
                            match binding.value.direction {
                                InOut::In => self.writer.write_str("in")?,
                                InOut::Out => self.writer.write_str("out")?,
                                InOut::InOut => self.writer.write_str("inout")?,
                            }
                            self.writer.write_str(") (target ")?;
                            self.write_reference(binding.value.target)?;
                            self.writer.write_str(") (value ")?;
                            self.write_expression(&binding.value.value)?;
                            self.writer.write_str("))")?;
                        }
                        PerformBodyElement::Variant(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_variant_usage(&usage.value)?;
                        }
                        PerformBodyElement::Action(action) => {
                            self.write_action_usage_body_element(&mut first, action)?;
                        }
                        PerformBodyElement::PartUsage(usage) => {
                            self.write_part_usage_member(&mut first, &usage.value)?;
                        }
                        PerformBodyElement::ItemUsage(usage) => {
                            self.write_item_usage_member(&mut first, &usage.value)?;
                        }
                        PerformBodyElement::AttributeUsage(_usage) => {
                            self.write_marker(&mut first, "attribute-usage")?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_occurrence(&mut self, occurrence: &super::OccurrenceUsage) -> io::Result<()> {
        self.writer.write_str("(occurrence ")?;
        self.write_occurrence_usage_prefix(&occurrence.prefix)?;
        // `event` selects `EventOccurrenceUsage`, a distinct production from the ordinary
        // occurrence/individual family. Keep that grammatical identity visible to snapshots so
        // an event member cannot round-trip as an indistinguishable plain occurrence.
        if occurrence.is_event {
            self.writer.write_str(" (event true)")?;
        }
        self.writer.write_str(" (declaration ")?;
        self.write_optional_name(occurrence.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(occurrence.short_name)?;
        self.writer.write_str(") (target ")?;
        if let Some(reference) = occurrence.occurrence_reference {
            self.write_reference(reference)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_occurrence_usage_body(&occurrence.body)?;
        self.writer.write_char(')')
    }

    /// `OccurrenceUsageBody`, with its members.
    ///
    /// The prefix and declaration were projected but the body was not, so an occurrence usage was
    /// a leaf however much it contained -- and a part usage written inside one
    /// (`individual part vehicle_1 { snapshot part vehicle_1_t0 { … } }`) had no projection at
    /// all. Exhaustive, so a new member of this scope is a compile error here.
    fn write_occurrence_usage_body(&mut self, body: &super::OccurrenceUsageBody) -> io::Result<()> {
        match body {
            super::OccurrenceUsageBody::Semicolon { .. } => {
                self.writer.write_str("(body semicolon)")
            }
            super::OccurrenceUsageBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    self.write_occurrence_body_element(&mut first, element)?;
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_occurrence_body_element(
        &mut self,
        first: &mut bool,
        element: &Node<super::OccurrenceBodyElement>,
    ) -> io::Result<()> {
        match &element.value {
            super::OccurrenceBodyElement::Dependency(dependency) => {
                self.write_item_prefix(first)?;
                self.write_dependency(&dependency.value)
            }
            super::OccurrenceBodyElement::ExtendedDefinition(member) => {
                self.write_item_prefix(first)?;
                self.write_extended_definition(&member.value)
            }
            super::OccurrenceBodyElement::ExtendedUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_extended_usage(&member.value)
            }
            super::OccurrenceBodyElement::Error(error) => {
                self.write_item_prefix(first)?;
                self.write_malformed(&error.value, &element.span)
            }
            super::OccurrenceBodyElement::Package(member) => {
                self.write_item_prefix(first)?;
                self.write_package(&member.value)
            }
            super::OccurrenceBodyElement::LibraryPackage(member) => {
                self.write_item_prefix(first)?;
                self.write_library_package(&member.value)
            }
            super::OccurrenceBodyElement::Annotating(member) => {
                self.write_item_prefix(first)?;
                self.write_annotating_member(member)
            }
            super::OccurrenceBodyElement::MetadataKeywordUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_metadata_keyword_usage(&member.value)
            }
            super::OccurrenceBodyElement::AttributeUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_attribute_usage(&usage.value)
            }
            super::OccurrenceBodyElement::PartUsage(member) => {
                self.write_part_usage_member(first, &member.value)
            }
            super::OccurrenceBodyElement::ItemUsage(usage) => {
                self.write_item_usage_member(first, &usage.value)
            }
            super::OccurrenceBodyElement::OccurrenceUsage(member) => {
                self.write_item_prefix(first)?;
                self.write_occurrence(&member.value)
            }
            super::OccurrenceBodyElement::Satisfy(usage) => {
                self.write_item_prefix(first)?;
                self.write_satisfy_requirement_usage(&usage.value)
            }
            super::OccurrenceBodyElement::RequirementUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_requirement_usage(&usage.value)
            }
            super::OccurrenceBodyElement::ConcernUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_concern_usage(&usage.value)
            }
            super::OccurrenceBodyElement::PortUsage(usage) => {
                self.write_port_usage_member(first, &usage.value)
            }
            super::OccurrenceBodyElement::DefaultReferenceUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_default_reference_usage(&usage.value)
            }
            super::OccurrenceBodyElement::RefDecl(declaration) => {
                self.write_item_prefix(first)?;
                self.write_ref_declaration(&declaration.value)
            }
            super::OccurrenceBodyElement::EndDecl(end) => {
                self.write_item_prefix(first)?;
                self.write_end(&end.value)
            }
            super::OccurrenceBodyElement::AssertConstraint(constraint) => {
                self.write_item_prefix(first)?;
                self.write_assert_constraint(&constraint.value)
            }
            super::OccurrenceBodyElement::FlowUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_flow_usage(&usage.value)
            }
            super::OccurrenceBodyElement::Bind(_) => self.write_marker(first, "bind"),
            super::OccurrenceBodyElement::SuccessionUsage(member) => {
                self.write_succession_usage(first, &member.value)
            }
            super::OccurrenceBodyElement::Allocate(_) => self.write_marker(first, "allocate"),
            super::OccurrenceBodyElement::StateUsage(_) => self.write_marker(first, "state-usage"),
            super::OccurrenceBodyElement::ConnectionUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_connection_usage(&usage.value)
            }
            super::OccurrenceBodyElement::Perform(member) => {
                self.write_item_prefix(first)?;
                self.write_perform(&member.value)
            }
        }
    }

    fn write_succession_usage(
        &mut self,
        first: &mut bool,
        usage: &super::SuccessionUsage,
    ) -> io::Result<()> {
        self.write_item_prefix(first)?;
        write!(
            self.writer,
            "(succession-usage (keyword {}) (name ",
            usage.succession_keyword_span.is_some()
        )?;
        self.write_optional_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        self.writer.write_str("))")
    }

    fn write_definition_body(&mut self, body: &super::DefinitionBody) -> io::Result<()> {
        match body {
            super::DefinitionBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::DefinitionBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        super::DefinitionBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        super::DefinitionBodyElement::Unsupported(unsupported) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_unsupported(&unsupported.value, &element.span)?;
                        }
                        super::DefinitionBodyElement::OccurrenceMember(member) => {
                            self.write_occurrence_body_element(&mut first, member)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_subject_decl(&mut self, subject: &super::SubjectDecl) -> io::Result<()> {
        self.writer.write_str("(subject (name ")?;
        self.write_optional_name(subject.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(subject.short_name)?;
        self.writer.write_str(") (typing ")?;
        match &subject.typing {
            Some(typing) => self.write_typing(&typing.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(subject.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&subject.multiplicity_modifiers)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("subsets", subject.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", subject.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("references", &subject.references)?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("crosses", &subject.crosses)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("intersects", subject.intersects.as_ref())?;
        self.writer.write_str(" (value ")?;
        if let Some(value) = &subject.value {
            self.write_feature_value(&value.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_definition_body(&subject.body)?;
        self.writer.write_char(')')
    }

    fn write_requirement_definition(
        &mut self,
        definition: &super::RequirementDef,
    ) -> io::Result<()> {
        self.writer.write_str("(requirement-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") ")?;
        self.write_requirement_body(&definition.body)?;
        self.writer.write_char(')')
    }

    /// `ConcernUsage` shares `RequirementBody` at namespace and requirement-body positions.
    /// Project its declaration rather than a contentless marker so snapshots prove a decoded
    /// name and its typed header/body survive the source-backed name spelling used by emission.
    fn write_concern_usage(&mut self, usage: &super::ConcernUsage) -> io::Result<()> {
        self.writer.write_str("(concern-usage (name ")?;
        self.write_optional_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        write!(
            self.writer,
            ") (visibility {}) (abstract {}) (individual {}) (definition {}) (type ",
            visibility_name(usage.membership.visibility),
            usage.is_abstract,
            usage.is_individual,
            usage.is_definition,
        )?;
        if let Some(typing) = &usage.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_char(')')?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_requirement_body(&usage.body)?;
        self.writer.write_char(')')
    }

    /// `ViewDefinition` (SysML 8.2.2.26.1).
    ///
    /// Was a contentless `(view-def)` marker in all three scopes that own one, so a snapshot
    /// could show neither the declaration, nor `abstract`, nor the subclassification clause, nor
    /// a single member of the body -- a `view def` was the one definition family whose entire
    /// contents were invisible to the end-to-end contract, which is why a satisfy usage inside
    /// one could only be pinned through `FORMAT`.
    fn write_typed_usage_head(
        &mut self,
        label: &str,
        name: Option<DeclarationName>,
        short_name: Option<DeclarationName>,
        typing: Option<&Node<TypingRelationship>>,
    ) -> io::Result<()> {
        write!(self.writer, "({label} (name ")?;
        self.write_optional_name(name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(short_name)?;
        self.writer.write_str(") (typing ")?;
        match typing {
            Some(typing) => self.write_typing(&typing.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")
    }

    fn write_requirement_usage(&mut self, usage: &super::RequirementUsage) -> io::Result<()> {
        self.write_typed_usage_head(
            "requirement-usage",
            usage.name,
            usage.short_name,
            usage.typing.as_ref(),
        )?;
        write!(
            self.writer,
            "(abstract {}) (variation {}) ",
            usage.is_abstract, usage.is_variation
        )?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("references", &usage.references)?;
        self.writer.write_char(' ')?;
        self.write_requirement_body(&usage.body)?;
        self.writer.write_char(')')
    }

    fn write_enumeration_usage(&mut self, usage: &super::EnumerationUsage) -> io::Result<()> {
        self.write_typed_usage_head(
            "enumeration-usage",
            usage.name,
            usage.short_name,
            usage.typing.as_ref(),
        )?;
        if !usage.references.is_empty() {
            self.write_single_target_subsettings("references", &usage.references)?;
            self.writer.write_char(' ')?;
        }
        self.write_attribute_body(&usage.body)?;
        self.writer.write_char(')')
    }

    fn write_view_source_succession(
        &mut self,
        succession: &super::ViewSourceSuccession,
    ) -> io::Result<()> {
        self.writer.write_str("(source-succession (multiplicity ")?;
        self.write_multiplicity_clause(succession.source_multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        let mut first = true;
        self.write_package_element(succession.usage(), &mut first)?;
        self.writer.write_char(')')
    }

    fn write_viewpoint_usage(&mut self, usage: &super::ViewpointUsage) -> io::Result<()> {
        self.write_typed_usage_head(
            "viewpoint-usage",
            usage.name,
            usage.short_name,
            usage.typing.as_ref(),
        )?;
        self.write_requirement_body(&usage.body)?;
        self.writer.write_char(')')
    }

    fn write_allocation_usage(&mut self, usage: &super::AllocationUsage) -> io::Result<()> {
        self.write_typed_usage_head(
            "allocation-usage",
            usage.name,
            usage.short_name,
            usage.typing.as_ref(),
        )?;
        if !usage.references.is_empty() {
            self.write_single_target_subsettings("references", &usage.references)?;
            self.writer.write_char(' ')?;
        }
        self.writer.write_str("(ends")?;
        for end in usage
            .source
            .iter()
            .chain(usage.target.iter())
            .chain(usage.nary_ends.iter())
        {
            self.writer.write_char(' ')?;
            self.write_kerml_connector_end(&end.value)?;
        }
        self.writer.write_str(") ")?;
        self.write_definition_body(&usage.body)?;
        self.writer.write_char(')')
    }

    fn write_viewpoint_definition(&mut self, definition: &super::ViewpointDef) -> io::Result<()> {
        self.writer.write_str("(viewpoint-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(definition.identification.short_name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") (specializes ")?;
        match &definition.specializes {
            Some(specializes) => self.write_typing(&specializes.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_requirement_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_case_usage(&mut self, usage: &super::CaseUsage) -> io::Result<()> {
        self.writer.write_str("(case-usage ")?;
        self.write_case_like_usage(
            "declaration",
            usage.name,
            usage.short_name,
            usage.is_abstract,
            usage.typing.as_ref(),
            usage.subsets.as_ref(),
        )?;
        self.writer.write_char(' ')?;
        self.write_use_case_body(&usage.body)?;
        self.writer.write_char(')')
    }

    fn write_use_case_usage(&mut self, usage: &super::UseCaseUsage) -> io::Result<()> {
        self.writer.write_str("(use-case-usage ")?;
        self.write_case_like_usage(
            "declaration",
            usage.name,
            usage.short_name,
            usage.is_abstract,
            usage.typing.as_ref(),
            usage.subsets.as_ref(),
        )?;
        write!(self.writer, " (variation {}) ", usage.is_variation)?;
        self.write_use_case_body(&usage.body)?;
        self.writer.write_char(')')
    }

    fn write_verification_case_usage(
        &mut self,
        usage: &super::VerificationCaseUsage,
    ) -> io::Result<()> {
        self.writer.write_str("(verification-case-usage ")?;
        self.write_case_like_usage(
            "declaration",
            usage.name,
            usage.short_name,
            usage.is_abstract,
            usage.typing.as_ref(),
            usage.subsets.as_ref(),
        )?;
        self.writer.write_char(' ')?;
        self.write_use_case_body(&usage.body)?;
        self.writer.write_char(')')
    }

    fn write_view_definition(&mut self, definition: &super::ViewDef) -> io::Result<()> {
        self.writer.write_str("(view-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(definition.identification.short_name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") (specializes ")?;
        match &definition.specializes {
            Some(specializes) => self.write_typing(&specializes.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_view_def_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_occurrence_definition(&mut self, definition: &super::OccurrenceDef) -> io::Result<()> {
        self.writer.write_str("(occurrence-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(definition.identification.short_name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") (specializes ")?;
        match &definition.specializes {
            Some(specializes) => self.write_typing(&specializes.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_definition_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_rendering_definition(&mut self, definition: &super::RenderingDef) -> io::Result<()> {
        self.writer.write_str("(rendering-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(definition.identification.short_name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") (specializes ")?;
        match &definition.specializes {
            Some(specializes) => self.write_typing(&specializes.value)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_rendering_def_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_rendering_def_body(&mut self, body: &super::RenderingDefBody) -> io::Result<()> {
        match body {
            super::RenderingDefBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::RenderingDefBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    self.write_item_prefix(&mut first)?;
                    match &element.value {
                        super::RenderingDefBodyElement::Dependency(dependency) => {
                            self.write_dependency(&dependency.value)?
                        }
                        super::RenderingDefBodyElement::Unsupported(node) => {
                            self.write_unsupported(&node.value, &element.span)?
                        }
                        super::RenderingDefBodyElement::ExtendedDefinition(member) => {
                            self.write_extended_definition(&member.value)?
                        }
                        super::RenderingDefBodyElement::ExtendedUsage(member) => {
                            self.write_extended_usage(&member.value)?
                        }
                        super::RenderingDefBodyElement::Error(error) => {
                            self.write_malformed(&error.value, &element.span)?
                        }
                        super::RenderingDefBodyElement::Annotating(member) => {
                            self.write_annotating_member(member)?
                        }
                        super::RenderingDefBodyElement::Filter(_) => {
                            self.writer.write_str("(filter)")?
                        }
                        super::RenderingDefBodyElement::ViewRendering(usage) => {
                            self.write_view_rendering(&usage.value)?
                        }
                        super::RenderingDefBodyElement::RefDecl(declaration) => {
                            self.write_ref_declaration(&declaration.value)?
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_view_def_body(&mut self, body: &super::ViewDefBody) -> io::Result<()> {
        match body {
            super::ViewDefBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::ViewDefBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        super::ViewDefBodyElement::Unsupported(node) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_unsupported(&node.value, &element.span)?;
                        }
                        super::ViewDefBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        super::ViewDefBodyElement::AttributeUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_usage(&usage.value)?;
                        }
                        super::ViewDefBodyElement::ExtendedUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_usage(&member.value)?;
                        }
                        super::ViewDefBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        super::ViewDefBodyElement::PartUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_part_usage(&member.value)?;
                        }
                        super::ViewDefBodyElement::ItemUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_item_usage(&member.value)?;
                        }
                        super::ViewDefBodyElement::DefaultReferenceUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_default_reference_usage(&member.value)?;
                        }
                        super::ViewDefBodyElement::SharedDefinitionBodyItem(member) => {
                            self.write_package_element(member.member(), &mut first)?;
                        }
                        super::ViewDefBodyElement::SourceSuccession(succession) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_view_source_succession(succession)?;
                        }
                        super::ViewDefBodyElement::VariantUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_variant_usage(&member.value)?;
                        }
                        super::ViewDefBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        super::ViewDefBodyElement::MetadataKeywordUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_keyword_usage(&usage.value)?;
                        }
                        super::ViewDefBodyElement::AliasDef(alias) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_alias_definition(&alias.value)?;
                        }
                        super::ViewDefBodyElement::Filter(_filter) => {
                            self.write_marker(&mut first, "filter")?;
                        }
                        super::ViewDefBodyElement::ViewRendering(rendering) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_view_rendering(&rendering.value)?;
                        }
                        super::ViewDefBodyElement::RenderingUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_rendering_usage(&usage.value)?;
                        }
                        super::ViewDefBodyElement::RefDecl(declaration) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_ref_declaration(&declaration.value)?;
                        }
                        super::ViewDefBodyElement::ViewpointUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_viewpoint_usage(&usage.value)?;
                        }
                        super::ViewDefBodyElement::ViewUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_view_usage(&usage.value)?;
                        }
                        super::ViewDefBodyElement::Satisfy(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_satisfy_requirement_usage(&usage.value)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_view_usage(&mut self, usage: &super::ViewUsage) -> io::Result<()> {
        self.writer.write_str("(view ")?;
        self.write_occurrence_usage_prefix(&usage.prefix)?;
        self.writer.write_str(" (name ")?;
        self.write_optional_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        self.writer.write_str(") (typing ")?;
        if let Some(typing) = &usage.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&usage.multiplicity_modifiers)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("references", &usage.references)?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("crosses", &usage.crosses)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_str(" (value ")?;
        if let Some(value) = &usage.value {
            self.write_feature_value(&value.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_view_body(&usage.body)?;
        self.writer.write_char(')')
    }

    /// A `RenderingUsage` member carries the generic usage header, not merely the view-specific
    /// `render` binding marker. Keep each retained clause visible so the same typed node has the
    /// same semantic projection in both view body scopes.
    fn write_rendering_usage(&mut self, usage: &super::RenderingUsage) -> io::Result<()> {
        self.writer.write_str("(rendering-usage (abstract ")?;
        self.writer
            .write_str(if usage.is_abstract { "true" } else { "false" })?;
        self.writer.write_str(") (name ")?;
        self.write_usage_declaration_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        self.writer.write_str(") (type ")?;
        if let Some(reference) = usage.type_name {
            self.write_reference(reference)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&usage.multiplicity_modifiers)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_str(" (value ")?;
        if let Some(value) = &usage.value {
            self.write_feature_value(&value.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        if !usage.references.is_empty() {
            self.write_single_target_subsettings("references", &usage.references)?;
            self.writer.write_char(' ')?;
        }
        self.write_rendering_usage_body(&usage.body)?;
        self.writer.write_char(')')
    }

    fn write_view_rendering(&mut self, usage: &super::ViewRenderingUsage) -> io::Result<()> {
        self.writer.write_str("(view-rendering (form ")?;
        match usage.form {
            super::ViewRenderingForm::Reference(target) => {
                self.writer.write_str("reference ")?;
                self.write_reference(target)?;
            }
            super::ViewRenderingForm::Inline(name) => {
                self.writer.write_str("inline ")?;
                self.write_name(name)?;
            }
        }
        self.writer.write_str(") (type ")?;
        if let Some(typing) = &usage.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&usage.multiplicity_modifiers)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_rendering_usage_body(&usage.body)?;
        self.writer.write_char(')')
    }

    /// `ObjectiveRequirementUsage` owns a `RequirementBody`, so verify members and their
    /// `OwnedReferenceSubsetting` targets are visible instead of a contentless `(objective)`
    /// marker.
    fn write_objective(&mut self, objective: &super::Objective) -> io::Result<()> {
        self.writer.write_str("(objective (visibility ")?;
        self.writer
            .write_str(visibility_name(objective.visibility))?;
        self.writer.write_str(") (name ")?;
        self.write_optional_name(objective.requirement.value.name)?;
        self.writer.write_str(") (type ")?;
        if let Some(typing) = &objective.requirement.value.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_requirement_body(&objective.requirement.value.body)?;
        self.writer.write_char(')')
    }

    fn write_verify_requirement(
        &mut self,
        member: &super::VerifyRequirementMember,
    ) -> io::Result<()> {
        write!(
            self.writer,
            "(verify (explicit-requirement {}) (requirement ",
            member.explicit_requirement_keyword
        )?;
        if let Some(requirement) = &member.requirement {
            self.writer.write_str("(name ")?;
            self.write_optional_name(requirement.value.name)?;
            self.writer.write_str(") (type ")?;
            if let Some(typing) = &requirement.value.typing {
                self.write_typing(&typing.value)?;
            } else {
                self.writer.write_str("none")?;
            }
            self.writer.write_str(") ")?;
            self.write_requirement_body(&requirement.value.body)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (target ")?;
        if let Some(reference) = member.target {
            self.write_reference(reference)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (redefines ")?;
        if let Some(reference) = member.redefines {
            self.write_reference(reference)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_char(')')?;
        if let Some(body) = &member.body {
            self.writer.write_char(' ')?;
            self.write_requirement_body(body)?;
        }
        self.writer.write_char(')')
    }

    fn write_rendering_usage_body(&mut self, body: &super::RenderingUsageBody) -> io::Result<()> {
        match body {
            super::RenderingUsageBody::Semicolon { .. } => {
                self.writer.write_str("(body semicolon)")
            }
            super::RenderingUsageBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        super::RenderingUsageBodyElement::Dependency(dependency) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_dependency(&dependency.value)?;
                        }
                        super::RenderingUsageBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        super::RenderingUsageBodyElement::ExtendedUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_usage(&member.value)?;
                        }
                        super::RenderingUsageBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        super::RenderingUsageBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        super::RenderingUsageBodyElement::ViewUsage(view) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_view_usage(&view.value)?;
                        }
                        super::RenderingUsageBodyElement::Rendering(nested) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_rendering_usage(&nested.value)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_case_definition(&mut self, definition: &super::CaseDef) -> io::Result<()> {
        self.writer.write_str("(case-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") ")?;
        self.write_use_case_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_analysis_case_definition(
        &mut self,
        definition: &super::AnalysisCaseDef,
    ) -> io::Result<()> {
        self.writer.write_str("(analysis-case-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") ")?;
        self.write_use_case_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_use_case_definition(&mut self, definition: &super::UseCaseDef) -> io::Result<()> {
        self.writer.write_str("(use-case-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") ")?;
        self.write_use_case_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_state_definition(&mut self, definition: &super::StateDef) -> io::Result<()> {
        self.writer.write_str("(state-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") ")?;
        self.write_state_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_enumeration_definition(&mut self, definition: &super::EnumDef) -> io::Result<()> {
        self.writer.write_str("(enum-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.writer.write_str(") ")?;
        self.write_enumeration_body(&definition.body)?;
        self.writer.write_char(')')
    }

    /// `EnumerationBody` is the one production that names `AnnotatingMember` directly, so its
    /// members are projected rather than counted: this scope discarded annotating members
    /// entirely, and a count alone could not show that they are retained in authored order
    /// between the values.
    fn write_enumeration_body(&mut self, body: &super::EnumerationBody) -> io::Result<()> {
        match body {
            super::EnumerationBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::EnumerationBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        super::EnumerationBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        super::EnumerationBodyElement::Value(value) => {
                            self.write_item_prefix(&mut first)?;
                            let value_span = &value.span;
                            let value = &value.value;
                            self.writer.write_str("(enum-value (extensions")?;
                            for keyword in &value.extension_keywords {
                                self.writer.write_char(' ')?;
                                self.write_reference(keyword.value.annotation)?;
                            }
                            self.writer.write_str(") (enum-keyword ")?;
                            self.writer
                                .write_str(if value.enum_keyword_span.is_some() {
                                    "present"
                                } else {
                                    "none"
                                })?;
                            self.writer.write_str(") (visibility ")?;
                            self.writer
                                .write_str(visibility_name(value.membership.visibility))?;
                            self.writer.write_str(") (name ")?;
                            self.write_optional_name(value.identification.name)?;
                            self.writer.write_str(") (short-name ")?;
                            self.write_optional_name(value.identification.short_name)?;
                            self.writer.write_str(") (typing ")?;
                            if let Some(typing) = &value.typing {
                                self.write_typing(&typing.value)?;
                            } else {
                                self.writer.write_str("none")?;
                            }
                            self.writer.write_str(") (multiplicity ")?;
                            self.write_multiplicity_clause(value.multiplicity.as_ref())?;
                            self.writer.write_str(") ")?;
                            self.write_multiplicity_modifiers(&value.multiplicity_modifiers)?;
                            self.writer.write_str(" (subsets ")?;
                            if let Some((subsets, expression)) = &value.subsets {
                                self.write_subsetting(&subsets.value)?;
                                self.writer.write_str(" (value ")?;
                                if let Some(expression) = expression {
                                    self.write_expression(expression)?;
                                } else {
                                    self.writer.write_str("none")?;
                                }
                                self.writer.write_char(')')?;
                            } else {
                                self.writer.write_str("none")?;
                            }
                            self.writer.write_str(") ")?;
                            self.write_optional_subsetting("redefines", value.redefines.as_ref())?;
                            self.writer.write_char(' ')?;
                            self.write_single_target_subsettings("references", &value.references)?;
                            self.writer.write_char(' ')?;
                            self.write_single_target_subsettings("crosses", &value.crosses)?;
                            self.writer.write_char(' ')?;
                            self.write_optional_subsetting(
                                "intersects",
                                value.intersects.as_ref(),
                            )?;
                            self.writer.write_str(" (value ")?;
                            if let Some(initializer) = &value.value {
                                self.write_feature_value(&initializer.value)?;
                            } else {
                                self.writer.write_str("none")?;
                            }
                            self.writer.write_str(") ")?;
                            self.write_ref_body(&value.body)?;
                            self.writer.write_char(' ')?;
                            write_span(self.writer, value_span)?;
                            self.writer.write_char(')')?;
                        }
                        super::EnumerationBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_part_definition(&mut self, definition: &super::PartDef) -> io::Result<()> {
        self.writer.write_str("(part-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_occurrence_definition_modifiers(
            definition.definition_prefix.as_ref(),
            definition.is_individual,
        )?;
        self.writer.write_str(") ")?;
        self.write_part_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_usage_declaration_name(&mut self, name: Option<DeclarationName>) -> io::Result<()> {
        self.write_optional_name(name)
    }

    /// `IncludeUseCaseUsage`'s two alternatives: a reference to an existing use case, or a
    /// declaration introduced by the `use case` keyword pair. Projected as one slot so the
    /// spellings stay distinguishable without a second shape in every owning scope.
    fn write_include_use_case_target(&mut self, include: &super::IncludeUseCase) -> io::Result<()> {
        match include.target {
            Some(reference) => self.write_reference(reference),
            None => {
                self.writer.write_str("(use-case ")?;
                if let Some(declaration) = &include.declaration {
                    self.write_usage_declaration(&declaration.value)?;
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_direction(&mut self, direction: Option<InOut>) -> io::Result<()> {
        match direction {
            Some(InOut::In) => self.writer.write_str("in"),
            Some(InOut::Out) => self.writer.write_str("out"),
            Some(InOut::InOut) => self.writer.write_str("inout"),
            None => self.writer.write_str("none"),
        }
    }

    /// The shared `OccurrenceUsagePrefix`, projected in the production's own slot order.
    ///
    /// One projection for every family that owns the prefix, so a snapshot shows the same
    /// language-level facts wherever it appears. Each slot names the alternative that was
    /// authored -- presence is the grammatical fact, exactly as `(assert true)` is for
    /// `SatisfyRequirementUsage` -- and the extension keywords appear as the references they are,
    /// in authored order, so a snapshot can tell `#a #b` from `#b #a`.
    fn write_occurrence_usage_prefix(
        &mut self,
        prefix: &super::OccurrenceUsagePrefix,
    ) -> io::Result<()> {
        match &prefix.head {
            super::OccurrenceUsagePrefixHead::End(end) => {
                self.writer.write_str("(prefix (end (cross ")?;
                match &end.cross {
                    Some(cross) => {
                        self.writer.write_char('(')?;
                        self.write_basic_usage_prefix(&cross.value.prefix)?;
                        self.writer.write_char(' ')?;
                        self.write_usage_declaration(&cross.value.declaration.value)?;
                        self.writer.write_char(')')?;
                    }
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_str("))")?;
            }
            super::OccurrenceUsagePrefixHead::Basic {
                basic,
                individual_span,
                portion,
            } => {
                self.writer.write_str("(prefix ")?;
                self.write_basic_usage_prefix(basic)?;
                write!(
                    self.writer,
                    " (individual {}) (portion ",
                    individual_span.is_some()
                )?;
                match portion.as_ref().map(|node| node.value) {
                    Some(super::OccurrencePortionKind::Snapshot) => {
                        self.writer.write_str("snapshot")?
                    }
                    Some(super::OccurrencePortionKind::Timeslice) => {
                        self.writer.write_str("timeslice")?
                    }
                    None => self.writer.write_str("none")?,
                }
                self.writer.write_char(')')?;
            }
        }
        self.writer.write_str(" (extensions")?;
        for keyword in &prefix.extension_keywords {
            self.writer.write_char(' ')?;
            self.write_reference(keyword.value.annotation)?;
        }
        self.writer.write_str("))")
    }

    /// `ControlNodePrefix`'s slots, each naming the alternative that was authored.
    fn write_control_node_prefix(&mut self, prefix: &super::ControlNodePrefix) -> io::Result<()> {
        self.writer.write_str("(prefix ")?;
        self.write_ref_prefix(&prefix.ref_prefix)?;
        write!(
            self.writer,
            " (individual {}) (portion ",
            prefix.individual_span.is_some()
        )?;
        match prefix.portion.as_ref().map(|node| node.value) {
            Some(super::OccurrencePortionKind::Snapshot) => self.writer.write_str("snapshot")?,
            Some(super::OccurrencePortionKind::Timeslice) => self.writer.write_str("timeslice")?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (extensions")?;
        for keyword in &prefix.extension_keywords {
            self.writer.write_char(' ')?;
            self.write_reference(keyword.value.annotation)?;
        }
        self.writer.write_str("))")
    }

    /// `BasicUsagePrefix`'s slots, each naming the alternative that was authored.
    fn write_basic_usage_prefix(&mut self, basic: &super::BasicUsagePrefix) -> io::Result<()> {
        self.write_ref_prefix(&basic.ref_prefix)?;
        write!(
            self.writer,
            " (reference {})",
            basic.reference_span.is_some()
        )
    }

    /// `RefPrefix`'s slots, each naming the alternative that was authored.
    fn write_ref_prefix(&mut self, ref_prefix: &super::RefPrefix) -> io::Result<()> {
        self.writer.write_str("(direction ")?;
        self.write_direction(ref_prefix.direction.as_ref().map(|node| node.value))?;
        write!(
            self.writer,
            ") (derived {}) (variance ",
            ref_prefix.derived_span.is_some()
        )?;
        match ref_prefix.variance.as_ref().map(|node| node.value) {
            Some(super::DefinitionPrefix::Abstract) => self.writer.write_str("abstract")?,
            Some(super::DefinitionPrefix::Variation) => self.writer.write_str("variation")?,
            None => self.writer.write_str("none")?,
        }
        write!(
            self.writer,
            ") (constant {})",
            ref_prefix.constant_span.is_some()
        )
    }

    fn write_attribute_usage(&mut self, usage: &super::AttributeUsage) -> io::Result<()> {
        self.writer
            .write_str("(attribute-usage (declaration-name ")?;
        self.write_usage_declaration_name(usage.name)?;
        self.writer.write_str(") (direction ")?;
        self.write_direction(usage.direction)?;
        // BNF `RefPrefix` plus the `ref` of `BasicUsagePrefix`: authored keywords the emitter
        // reproduces, so the projection has to name them or a snapshot cannot tell `derived
        // abstract constant ref attribute x` from a bare `attribute x`.
        write!(self.writer, ") (derived {})", usage.is_derived)?;
        self.writer.write_str(" (usage-prefix ")?;
        match usage.usage_prefix {
            Some(super::DefinitionPrefix::Abstract) => self.writer.write_str("abstract")?,
            Some(super::DefinitionPrefix::Variation) => self.writer.write_str("variation")?,
            None => self.writer.write_str("none")?,
        }
        write!(
            self.writer,
            ") (constant {}) (reference {}) (end {}",
            usage.is_constant, usage.is_reference, usage.is_end
        )?;
        self.writer.write_str(") (typing ")?;
        if let Some(typing) = &usage.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("references", &usage.references)?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("crosses", &usage.crosses)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("intersects", usage.intersects.as_ref())?;
        self.writer.write_str(" (value ")?;
        if let Some(value) = &usage.value {
            self.write_feature_value(&value.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_attribute_body(&usage.body)?;
        self.writer.write_char(')')
    }

    /// Semantic projection of the pinned `DefaultReferenceUsage = RefPrefix Usage` production.
    fn write_default_reference_usage(
        &mut self,
        usage: &super::DefaultReferenceUsage,
    ) -> io::Result<()> {
        self.writer
            .write_str("(default-reference-usage (prefix (direction ")?;
        self.write_direction(usage.prefix.direction.as_ref().map(|node| node.value))?;
        write!(
            self.writer,
            ") (derived {}) (variance ",
            usage.prefix.derived_span.is_some()
        )?;
        match usage.prefix.variance.as_ref().map(|node| node.value) {
            Some(super::DefinitionPrefix::Abstract) => self.writer.write_str("abstract")?,
            Some(super::DefinitionPrefix::Variation) => self.writer.write_str("variation")?,
            None => self.writer.write_str("none")?,
        }
        write!(
            self.writer,
            ") (constant {})) (declaration-name ",
            usage.prefix.constant_span.is_some()
        )?;
        self.write_usage_declaration_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        self.writer.write_str(") (typing ")?;
        if let Some(typing) = &usage.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&usage.multiplicity_modifiers)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("subsets", usage.subsets.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("references", &usage.references)?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("crosses", &usage.crosses)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("intersects", usage.intersects.as_ref())?;
        self.writer.write_str(" (value ")?;
        if let Some(value) = &usage.value {
            self.write_feature_value(&value.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_attribute_body(&usage.body)?;
        self.writer.write_char(')')
    }

    /// A port usage, projected from its pinned production
    /// (`PortUsage = OccurrenceUsagePrefix 'port' Usage`, SysML BNF 645).
    ///
    /// The prefix comes first, exactly as `write_part_usage` shows it, then `Identification`'s
    /// short name and declared name, then `FeatureSpecializationPart`'s typing, multiplicity and
    /// its `ordered`/`nonunique` modifiers, the specialization clauses, and finally
    /// `UsageCompletion`'s value and body. It used to show only the name, the direction and the
    /// clauses, with the body reduced to an element count, so a snapshot could not tell
    /// `individual derived port p;` from `port p;` nor see a single member of a port body.
    fn write_port_usage(&mut self, usage: &super::PortUsage) -> io::Result<()> {
        self.writer.write_str("(port-usage ")?;
        self.write_occurrence_usage_prefix(&usage.prefix)?;
        self.writer.write_str(" (declaration-name ")?;
        self.write_usage_declaration_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        self.writer.write_str(") (typing ")?;
        if let Some(typing) = &usage.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&usage.multiplicity_modifiers)?;
        self.writer.write_str(" (subsets ")?;
        if let Some((subsets, value)) = &usage.subsets {
            self.writer.write_str("(clause ")?;
            self.write_subsetting(&subsets.value)?;
            self.writer.write_str(" (value ")?;
            if let Some(value) = value {
                self.write_expression(value)?;
            } else {
                self.writer.write_str("none")?;
            }
            self.writer.write_str("))")?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("references", &usage.references)?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("crosses", &usage.crosses)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("intersects", usage.intersects.as_ref())?;
        self.writer.write_str(" (value ")?;
        if let Some(value) = &usage.value {
            self.write_feature_value(&value.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_port_body(&usage.body)?;
        self.writer.write_char(')')
    }

    /// A port usage at a member position, with the scope's item separator in front of it.
    ///
    /// Every scope that owns a `PortUsage` routes through here, so the same syntax projects the
    /// same way wherever it is written; three of the nine used to write a bare marker instead.
    /// A `'#' QualifiedName` run owned by a definition or end declaration, as ` (extensions …)`.
    fn write_extension_keywords(
        &mut self,
        keywords: &[super::Node<super::UsageExtensionKeyword>],
    ) -> io::Result<()> {
        self.writer.write_str(" (extensions")?;
        for keyword in keywords {
            self.writer.write_char(' ')?;
            self.write_reference(keyword.value.annotation)?;
        }
        self.writer.write_char(')')
    }

    /// `ConnectionUsage`'s `'connection' UsageDeclaration` alternative.
    fn write_connection_usage(&mut self, usage: &super::ConnectionUsageMember) -> io::Result<()> {
        self.writer.write_str("(connection-usage ")?;
        self.write_occurrence_usage_prefix(&usage.prefix)?;
        self.writer.write_str(" (declaration-name ")?;
        self.write_usage_declaration_name(usage.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(usage.short_name)?;
        self.writer.write_str(") (typing ")?;
        if let Some(typing) = &usage.typing {
            self.write_typing(&typing.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (multiplicity ")?;
        self.write_multiplicity_clause(usage.multiplicity.as_ref())?;
        self.writer.write_str(") ")?;
        self.write_multiplicity_modifiers(&usage.multiplicity_modifiers)?;
        self.writer.write_str(" (subsets ")?;
        if let Some((subsets, value)) = &usage.subsets {
            self.writer.write_str("(clause ")?;
            self.write_subsetting(&subsets.value)?;
            self.writer.write_str(" (value ")?;
            if let Some(value) = value {
                self.write_expression(value)?;
            } else {
                self.writer.write_str("none")?;
            }
            self.writer.write_str("))")?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_optional_subsetting("redefines", usage.redefines.as_ref())?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("references", &usage.references)?;
        self.writer.write_char(' ')?;
        self.write_single_target_subsettings("crosses", &usage.crosses)?;
        self.writer.write_char(' ')?;
        self.write_optional_subsetting("intersects", usage.intersects.as_ref())?;
        self.writer.write_str(" (value ")?;
        if let Some(value) = &usage.value {
            self.write_feature_value(&value.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") (connect")?;
        if let Some(part) = &usage.connector {
            self.writer.write_char(' ')?;
            self.write_connector_part(part)?;
        }
        self.writer.write_str(") ")?;
        self.write_connection_body(&usage.body)?;
        self.writer.write_char(')')
    }

    fn write_port_usage_member(
        &mut self,
        first: &mut bool,
        usage: &super::PortUsage,
    ) -> io::Result<()> {
        self.write_item_prefix(first)?;
        self.write_port_usage(usage)
    }

    /// The members of a port usage body, which used to project as an element count.
    fn write_port_body(&mut self, body: &super::PortBody) -> io::Result<()> {
        match body {
            super::PortBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            super::PortBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        super::PortBodyElement::Dependency(dependency) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_dependency(&dependency.value)?;
                        }
                        super::PortBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        super::PortBodyElement::ExtendedUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_usage(&member.value)?;
                        }
                        super::PortBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        super::PortBodyElement::InOutDecl(_declaration) => {
                            self.write_marker(&mut first, "in-out-declaration")?;
                        }
                        super::PortBodyElement::PortUsage(usage) => {
                            self.write_port_usage_member(&mut first, &usage.value)?;
                        }
                        super::PortBodyElement::OccurrenceUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_occurrence(&usage.value)?;
                        }
                        super::PortBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        super::PortBodyElement::AttributeUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_usage(&usage.value)?;
                        }
                        super::PortBodyElement::PartUsage(usage) => {
                            self.write_part_usage_member(&mut first, &usage.value)?;
                        }
                        super::PortBodyElement::ItemUsage(usage) => {
                            self.write_item_usage_member(&mut first, &usage.value)?;
                        }
                        super::PortBodyElement::RefDecl(declaration) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_ref_declaration(&declaration.value)?;
                        }
                        super::PortBodyElement::VariantUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_variant_usage(&usage.value)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_port_definition(&mut self, definition: &super::PortDef) -> io::Result<()> {
        self.writer.write_str("(port-def (name ")?;
        self.write_optional_name(definition.identification.name)?;
        self.write_definition_modifiers(definition.definition_prefix.as_ref())?;
        self.writer.write_str(") (specializes ")?;
        if let Some(specializes) = &definition.specializes {
            self.write_typing(&specializes.value)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_port_definition_body(&definition.body)?;
        self.writer.write_char(')')
    }

    fn write_port_definition_body(&mut self, body: &PortDefBody) -> io::Result<()> {
        match body {
            PortDefBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            PortDefBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    match &element.value {
                        PortDefBodyElement::Dependency(dependency) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_dependency(&dependency.value)?;
                        }
                        PortDefBodyElement::InOutDecl(_declaration) => {
                            self.write_marker(&mut first, "in-out-declaration")?;
                        }
                        PortDefBodyElement::RefDecl(declaration) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_ref_declaration(&declaration.value)?;
                        }
                        PortDefBodyElement::Annotating(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_annotating_member(member)?;
                        }
                        PortDefBodyElement::ExtendedDefinition(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_definition(&member.value)?;
                        }
                        PortDefBodyElement::ExtendedUsage(member) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_extended_usage(&member.value)?;
                        }
                        PortDefBodyElement::Error(error) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_malformed(&error.value, &element.span)?;
                        }
                        PortDefBodyElement::AttributeDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_definition(&definition.value)?;
                        }
                        PortDefBodyElement::AttributeUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_attribute_usage(&usage.value)?;
                        }
                        PortDefBodyElement::ItemDef(definition) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_item_definition(&definition.value)?;
                        }
                        PortDefBodyElement::ItemUsage(usage) => {
                            self.write_item_usage_member(&mut first, &usage.value)?;
                        }
                        PortDefBodyElement::PartUsage(usage) => {
                            self.write_part_usage_member(&mut first, &usage.value)?;
                        }
                        PortDefBodyElement::EnumerationUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_enumeration_usage(&usage.value)?;
                        }
                        PortDefBodyElement::PortUsage(usage) => {
                            self.write_port_usage_member(&mut first, &usage.value)?;
                        }
                        PortDefBodyElement::MetadataKeywordUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_metadata_keyword_usage(&usage.value)?;
                        }
                        PortDefBodyElement::AliasDef(alias) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_alias_definition(&alias.value)?;
                        }
                        PortDefBodyElement::VariantUsage(usage) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_variant_usage(&usage.value)?;
                        }
                        super::PortDefBodyElement::Unsupported(unsupported) => {
                            self.write_item_prefix(&mut first)?;
                            self.write_unsupported(&unsupported.value, &element.span)?;
                        }
                    }
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_library_package(&mut self, package: &super::LibraryPackage) -> io::Result<()> {
        write!(
            self.writer,
            "(library-package (visibility {}) (name ",
            visibility_name(package.membership.visibility)
        )?;
        self.write_qualified_identification_name(&package.identification)?;
        write!(self.writer, ") (standard {}) ", package.is_standard)?;
        self.write_package_body(&package.body)?;
        self.writer.write_char(')')
    }

    fn write_package(&mut self, package: &super::Package) -> io::Result<()> {
        write!(
            self.writer,
            "(package (visibility {}) (name ",
            visibility_name(package.membership.visibility)
        )?;
        self.write_qualified_identification_name(&package.identification)?;
        self.writer.write_str(") ")?;
        self.write_package_body(&package.body)?;
        self.writer.write_char(')')
    }

    fn write_qualified_identification_name(
        &mut self,
        identification: &super::QualifiedIdentification,
    ) -> io::Result<()> {
        match &identification.name {
            Some(super::NamespaceName::Simple(name)) => self.write_name(*name),
            Some(super::NamespaceName::Qualified(name)) => {
                self.writer.write_str("(qualified-declaration ")?;
                self.write_reference(name.storage_id())?;
                self.writer.write_char(')')
            }
            None => self.writer.write_str("none"),
        }
    }

    fn write_kerml_relationship(
        &mut self,
        relationship: &super::KermlRelationshipDecl,
    ) -> io::Result<()> {
        self.writer.write_str("(kerml-relationship (keyword ")?;
        self.writer.write_str(relationship.keyword.as_str())?;
        write!(
            self.writer,
            ") (declaration-keyword {}) (source ",
            relationship.declaration_keyword_span.is_some()
        )?;
        self.write_reference(relationship.source)?;
        self.writer.write_str(") (target ")?;
        self.write_reference(relationship.target)?;
        self.writer.write_str(") ")?;
        self.write_relationship_body(&relationship.body)?;
        self.writer.write_char(')')
    }

    fn write_package_element(
        &mut self,
        element: &Node<PackageBodyElement>,
        first: &mut bool,
    ) -> io::Result<()> {
        match &element.value {
            PackageBodyElement::Error(error) => {
                self.write_item_prefix(first)?;
                self.write_malformed(&error.value, &element.span)
            }
            PackageBodyElement::Unsupported(unsupported) => {
                self.write_item_prefix(first)?;
                self.write_unsupported(&unsupported.value, &element.span)
            }
            PackageBodyElement::Annotating(member) => {
                self.write_item_prefix(first)?;
                self.write_annotating_member(member)
            }
            PackageBodyElement::Filter(_filter) => self.write_marker(first, "filter"),
            PackageBodyElement::Package(package) => {
                self.write_item_prefix(first)?;
                self.write_package(&package.value)
            }
            PackageBodyElement::LibraryPackage(package) => {
                self.write_item_prefix(first)?;
                self.write_library_package(&package.value)
            }
            PackageBodyElement::Import(import) => {
                self.write_item_prefix(first)?;
                self.write_import(&import.value)
            }
            PackageBodyElement::PartDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_part_definition(&definition.value)
            }
            PackageBodyElement::PartUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_part_usage(&usage.value)
            }
            PackageBodyElement::PortDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_port_definition(&definition.value)
            }
            PackageBodyElement::InterfaceDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_interface_definition(&definition.value)
            }
            PackageBodyElement::AliasDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_alias_definition(&definition.value)
            }
            PackageBodyElement::AttributeDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_attribute_definition(&definition.value)
            }
            PackageBodyElement::ActionDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_action_definition(&definition.value)
            }
            PackageBodyElement::ActionUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_action_usage(&usage.value)
            }
            PackageBodyElement::RequirementDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_requirement_definition(&definition.value)
            }
            PackageBodyElement::RequirementUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_requirement_usage(&usage.value)
            }
            PackageBodyElement::Satisfy(usage) => {
                self.write_item_prefix(first)?;
                self.write_satisfy_requirement_usage(&usage.value)
            }
            PackageBodyElement::UseCaseDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_use_case_definition(&definition.value)
            }
            PackageBodyElement::Actor(_actor) => self.write_marker(first, "actor"),
            PackageBodyElement::StateDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_state_definition(&definition.value)
            }
            PackageBodyElement::StateUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_state_usage(&usage.value)
            }
            PackageBodyElement::ItemDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_item_definition(&definition.value)
            }
            PackageBodyElement::IndividualDef(definition) => self.write_definition_prefix_marker(
                first,
                "individual-def",
                definition.value.definition_prefix.as_ref(),
            ),
            PackageBodyElement::ConstraintDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_constraint_definition(&definition.value)
            }
            PackageBodyElement::ConstraintUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_constraint_usage(&usage.value)
            }
            PackageBodyElement::CalcUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_calculation_usage(&usage.value)
            }
            PackageBodyElement::CalcDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_calc_definition(&definition.value)
            }
            PackageBodyElement::ViewDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_view_definition(&definition.value)
            }
            PackageBodyElement::ViewpointDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_viewpoint_definition(&definition.value)
            }
            PackageBodyElement::RenderingDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_rendering_definition(&definition.value)
            }
            PackageBodyElement::ViewUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_view_usage(&usage.value)
            }
            PackageBodyElement::ViewpointUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_viewpoint_usage(&usage.value)
            }
            PackageBodyElement::RenderingUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_rendering_usage(&usage.value)
            }
            PackageBodyElement::Expose(expose) => {
                self.write_item_prefix(first)?;
                self.writer.write_str("(expose ")?;
                self.write_import_target(&expose.value.target)?;
                self.writer.write_char(' ')?;
                self.write_relationship_body(&expose.value.body)?;
                self.writer.write_char(')')
            }
            PackageBodyElement::ConnectionDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_connection_definition(&definition.value)
            }
            PackageBodyElement::MetadataDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_metadata_definition(&definition.value)
            }
            PackageBodyElement::MetadataUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_metadata_usage(&usage.value)
            }
            PackageBodyElement::EnumDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_enumeration_definition(&definition.value)
            }
            PackageBodyElement::OccurrenceDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_occurrence_definition(&definition.value)
            }
            PackageBodyElement::OccurrenceUsage(occurrence) => {
                self.write_item_prefix(first)?;
                self.write_occurrence(&occurrence.value)
            }
            PackageBodyElement::Dependency(dependency) => {
                self.write_item_prefix(first)?;
                self.write_dependency(&dependency.value)
            }
            PackageBodyElement::AllocationDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_allocation_definition(&definition.value)
            }
            PackageBodyElement::AllocationUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_allocation_usage(&usage.value)
            }
            PackageBodyElement::FlowDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_flow_definition(&definition.value)
            }
            PackageBodyElement::FlowUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_flow_usage(&usage.value)
            }
            PackageBodyElement::ConcernUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_concern_usage(&usage.value)
            }
            PackageBodyElement::CaseDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_case_definition(&definition.value)
            }
            PackageBodyElement::CaseUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_case_usage(&usage.value)
            }
            PackageBodyElement::AnalysisCaseDef(definition) => {
                self.write_item_prefix(first)?;
                self.write_analysis_case_definition(&definition.value)
            }
            PackageBodyElement::AnalysisCaseUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_analysis_case_usage(&usage.value)
            }
            PackageBodyElement::VerificationCaseDef(definition) => {
                self.write_item_prefix(first)?;
                self.writer.write_str("(verification-case-def (name ")?;
                self.write_optional_name(definition.value.identification.name)?;
                self.write_definition_modifiers(definition.value.definition_prefix.as_ref())?;
                self.writer.write_str(") ")?;
                self.write_use_case_body(&definition.value.body)?;
                self.writer.write_char(')')
            }
            PackageBodyElement::VerificationCaseUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_verification_case_usage(&usage.value)
            }
            PackageBodyElement::UseCaseUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_use_case_usage(&usage.value)
            }
            PackageBodyElement::KermlConnector(connector) => {
                self.write_item_prefix(first)?;
                self.write_kerml_connector(&connector.value)
            }
            PackageBodyElement::KermlRelationship(relationship) => {
                self.write_item_prefix(first)?;
                self.write_kerml_relationship(&relationship.value)
            }
            PackageBodyElement::KermlInvariant(invariant) => {
                self.write_item_prefix(first)?;
                self.writer.write_str("(kerml-invariant (negated ")?;
                self.writer.write_str(if invariant.value.is_negated {
                    "true"
                } else {
                    "false"
                })?;
                self.writer.write_str(") (name ")?;
                self.write_optional_name(invariant.value.name)?;
                self.writer.write_char(')')?;
                if !invariant.value.specializations.is_empty() {
                    self.writer.write_char(' ')?;
                    self.write_feature_specializations(&invariant.value.specializations)?;
                }
                self.writer.write_char(')')
            }
            PackageBodyElement::KermlSuccession(succession) => {
                self.write_item_prefix(first)?;
                self.write_kerml_succession(&succession.value)
            }
            PackageBodyElement::KermlFeature(feature) => {
                self.write_item_prefix(first)?;
                self.write_kerml_feature(&feature.value)
            }
            PackageBodyElement::KermlClassifier(declaration) => {
                self.write_item_prefix(first)?;
                self.write_kerml_classifier(&declaration.value)
            }
            PackageBodyElement::KermlBareDeclaration(declaration) => {
                self.write_item_prefix(first)?;
                self.writer.write_str("(kerml-bare-declaration (keyword ")?;
                write_quoted(self.writer, declaration.value.keyword.as_str())?;
                self.writer.write_str(") (name ")?;
                self.write_optional_name(declaration.value.name)?;
                self.writer.write_str(") (multiplicity ")?;
                self.write_multiplicity_clause(declaration.value.multiplicity.as_ref())?;
                self.writer.write_str("))")
            }
            PackageBodyElement::AttributeUsage(_usage) => {
                self.write_marker(first, "attribute-usage")
            }
            PackageBodyElement::ItemUsage(usage) => {
                self.write_item_usage_member(first, &usage.value)
            }
            PackageBodyElement::PortUsage(usage) => {
                self.write_port_usage_member(first, &usage.value)
            }
            PackageBodyElement::ConnectionUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_connection_usage(&usage.value)
            }
            PackageBodyElement::InterfaceUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_interface_usage(&usage.value)
            }
            PackageBodyElement::Ref(declaration) => {
                self.write_item_prefix(first)?;
                self.write_ref_declaration(&declaration.value)
            }
            PackageBodyElement::EnumerationUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_enumeration_usage(&usage.value)
            }
            PackageBodyElement::MetadataKeywordUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_metadata_keyword_usage(&usage.value)
            }
            PackageBodyElement::ExtendedDefinition(definition) => {
                self.write_item_prefix(first)?;
                self.write_extended_definition(&definition.value)
            }
            PackageBodyElement::ExtendedUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_extended_usage(&usage.value)
            }
            PackageBodyElement::Connect(connect) => {
                self.write_item_prefix(first)?;
                self.write_connect(&connect.value)
            }
            PackageBodyElement::DefaultReferenceUsage(usage) => {
                self.write_item_prefix(first)?;
                self.write_default_reference_usage(&usage.value)
            }
            PackageBodyElement::AssertConstraint(constraint) => {
                self.write_item_prefix(first)?;
                self.write_assert_constraint(&constraint.value)
            }
            PackageBodyElement::PerformUsage(perform) => {
                self.write_item_prefix(first)?;
                self.write_perform(&perform.value)
            }
            PackageBodyElement::BindingConnectorUsage(_binding) => {
                self.write_marker(first, "binding-connector-usage")
            }
            PackageBodyElement::Succession(statement) => {
                self.write_item_prefix(first)?;
                self.write_first_statement(&statement.value)
            }
            PackageBodyElement::ExhibitState(exhibit) => {
                self.write_item_prefix(first)?;
                self.write_exhibit_state(&exhibit.value)
            }
            PackageBodyElement::IncludeUseCase(include) => {
                self.write_item_prefix(first)?;
                self.write_include_use_case("include", &include.value)
            }
        }
    }

    fn write_exhibit_state(&mut self, exhibit: &super::ExhibitState) -> io::Result<()> {
        self.writer.write_str("(exhibit (declaration ")?;
        self.write_optional_name(exhibit.name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(exhibit.short_name)?;
        self.writer.write_str(") (state ")?;
        if let Some(reference) = exhibit.state_reference {
            self.write_reference(reference)?;
        } else {
            self.writer.write_str("none")?;
        }
        self.writer.write_str(") ")?;
        self.write_state_body(&exhibit.body)?;
        self.writer.write_char(')')
    }

    /// `IncludeUseCaseUsage`, including the `CaseBody` it owns.
    fn write_include_use_case(
        &mut self,
        kind: &str,
        include: &super::IncludeUseCase,
    ) -> io::Result<()> {
        write!(self.writer, "({kind} (target ")?;
        self.write_include_use_case_target(include)?;
        self.writer.write_str(") ")?;
        self.write_use_case_body(&include.body)?;
        self.writer.write_char(')')
    }

    /// `AssertConstraintUsage`, projected in every owning scope with the constraint body it owns.
    fn write_assert_constraint(
        &mut self,
        assert: &super::AssertConstraintMember,
    ) -> io::Result<()> {
        write!(
            self.writer,
            "(assert-constraint (visibility {}) (negated {}) (target ",
            visibility_name(assert.membership.visibility),
            assert.is_negated
        )?;
        match assert.target {
            Some(reference) => self.write_reference(reference)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") (declaration ")?;
        self.write_optional_name(assert.declaration_name)?;
        self.writer.write_str(") (short-name ")?;
        self.write_optional_name(assert.short_name)?;
        self.writer.write_str(") (type ")?;
        match assert.type_name {
            Some(reference) => self.write_reference(reference)?,
            None => self.writer.write_str("none")?,
        }
        self.writer.write_str(") ")?;
        self.write_constraint_def_body(&assert.body)?;
        self.writer.write_char(')')
    }

    fn write_package_body(&mut self, body: &PackageBody) -> io::Result<()> {
        match body {
            PackageBody::Semicolon { .. } => self.writer.write_str("(body semicolon)"),
            PackageBody::Brace {
                elements, close, ..
            } => {
                let mut first = self.open_brace_body(Some(close))?;
                for element in elements {
                    self.write_package_element(element, &mut first)?;
                }
                self.writer.write_char(')')
            }
        }
    }

    fn write_root(&mut self) -> io::Result<()> {
        self.writer.write_str("(root ")?;
        let mut first = true;
        for element in &self.document.root.elements {
            match &element.value {
                RootElement::Package(package) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_package(&package.value)?;
                }
                RootElement::LibraryPackage(package) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_library_package(&package.value)?;
                }
                RootElement::Namespace(namespace) => {
                    self.write_item_prefix(&mut first)?;
                    self.writer.write_str("(namespace (name ")?;
                    self.write_qualified_identification_name(&namespace.value.identification)?;
                    self.writer.write_str(") ")?;
                    self.write_package_body(&namespace.value.body)?;
                    self.writer.write_char(')')?;
                }
                RootElement::Import(import) => {
                    self.write_item_prefix(&mut first)?;
                    self.write_import(&import.value)?;
                }
                RootElement::Member(member) => {
                    self.write_package_element(member, &mut first)?;
                }
            }
        }
        self.writer.write_char(')')
    }
}

fn write_reference_definition<W: io::Write + ?Sized>(
    document: &ParsedDocument,
    writer: &mut SemanticOutput<'_, W>,
    index: usize,
    id: QualifiedReferenceId,
) -> io::Result<()> {
    let reference = document.qualified_reference(id).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("semantic AST contains dangling reference {id:?}"),
        )
    })?;
    write!(writer, "\n    (reference r{index} (scope ")?;
    writer.write_str(if reference.metadata.is_absolute {
        "absolute"
    } else {
        "relative"
    })?;
    writer.write_str(") ")?;
    write_span(writer, &reference.metadata.span)?;
    writer.write_str(" (segments")?;
    for (segment_index, segment) in reference.segments.iter().enumerate() {
        let separator = match segment.separator_before {
            None => "none",
            Some(ReferenceSeparator::ColonColon) => "colon-colon",
            Some(ReferenceSeparator::Dot) => "dot",
        };
        let authored = reference
            .segment_authored_text(segment_index)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid segment token"))?;
        let decoded = reference
            .segment_decoded_text(segment_index)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid decoded segment"))?;
        write!(writer, " (segment {segment_index} (token ")?;
        write_quoted(writer, authored)?;
        writer.write_str(") (name ")?;
        write_quoted(writer, decoded.as_ref())?;
        write!(writer, ") (separator {separator}) ")?;
        write_span(writer, &segment.source_span)?;
        writer.write_char(')')?;
    }
    writer.write_str("))")
}

fn separator_name(separator: ReferenceSeparator) -> &'static str {
    match separator {
        ReferenceSeparator::ColonColon => "colon-colon",
        ReferenceSeparator::Dot => "dot",
    }
}

fn type_check_name(kind: &TypeCheckKind) -> &'static str {
    match kind {
        TypeCheckKind::Istype => "istype",
        TypeCheckKind::Hastype => "hastype",
        TypeCheckKind::At => "@",
        TypeCheckKind::As => "as",
    }
}

/// A source-backed token whose span does not resolve in its own document.
fn invalid_span(role: &str, span: &Span) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{role} span {span:?} is not in the document"),
    )
}

fn write_optional_quoted<W: io::Write + ?Sized>(
    writer: &mut W,
    value: Option<&str>,
) -> io::Result<()> {
    if let Some(value) = value {
        write_quoted(writer, value)
    } else {
        writer.write_str("none")
    }
}

fn write_quoted<W: io::Write + ?Sized>(writer: &mut W, value: &str) -> io::Result<()> {
    writer.write_char('"')?;
    for character in value.chars() {
        if character == '\\' {
            writer.write_str("\\\\")?;
        } else if character == '"' {
            writer.write_str("\\\"")?;
        } else if character == '\n' {
            writer.write_str("\\n")?;
        } else if character == '\r' {
            writer.write_str("\\r")?;
        } else if character == '\t' {
            writer.write_str("\\t")?;
        } else {
            writer.write_char(character)?;
        }
    }
    writer.write_char('"')
}

/// `MemberPrefix`'s `visibility = VisibilityIndicator`, or `none` when the author wrote no
/// visibility keyword. The membership's own syntax, distinct from the usage's prefix.
fn visibility_name(visibility: Option<Visibility>) -> &'static str {
    match visibility {
        Some(Visibility::Public) => "public",
        Some(Visibility::Private) => "private",
        Some(Visibility::Protected) => "protected",
        None => "none",
    }
}

fn write_span<W: io::Write + ?Sized>(
    writer: &mut SemanticOutput<'_, W>,
    span: &Span,
) -> io::Result<()> {
    let span = if writer.include_source_spans {
        span
    } else {
        &Span::dummy()
    };
    write!(
        writer,
        "(span (offset {}) (line {}) (column {}) (len {}))",
        span.offset, span.line, span.column, span.len
    )
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::WriteSemanticAst;

    struct ShortWriter {
        bytes: Vec<u8>,
        maximum_write: usize,
    }

    impl io::Write for ShortWriter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let length = bytes.len().min(self.maximum_write);
            self.bytes.extend_from_slice(&bytes[..length]);
            Ok(length)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn semantic_ast_streams_through_partial_io_writer() {
        let document = crate::parse(
            r#"package Demo {
                private import Domain::Types;
                use case def Analysis {
                    return part :>> Outputs::choice : Types::Item = Factory(input = Source::value);
                }
                part def Vehicle {
                    perform Actions::run :>> Actions::base {
                        in Inputs::speed = Sensors::speed;
                    }
                    connect Ports::source to Ports::sink; :> Links::base :>> Links::override;
                }
            }"#,
        )
        .expect("parse document");
        let mut writer = ShortWriter {
            bytes: Vec::new(),
            maximum_write: 3,
        };

        document
            .write_semantic_ast(&mut writer)
            .expect("stream semantic AST");

        let rendered = String::from_utf8(writer.bytes).expect("UTF-8 semantic AST");
        assert!(rendered.starts_with("(parsed-document\n  (name-language sysml)\n  (references"));
        assert!(rendered.ends_with("\n)"));
    }
}

//! Span, Node, Expression, and shared AST traits.

use super::{DeclarationName, QualifiedReferenceId, ReferenceSeparator};

/// Source location: byte offset, line, column, and length in the source file.
/// Line and column are **1-based**. Use [`crate::ast::ParsedDocument::range`] when deriving
/// navigation or diagnostic ranges; a span alone cannot correctly calculate a multiline end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Span {
    pub offset: usize,
    pub line: u32,
    pub column: usize,
    pub len: usize,
}

impl Span {
    /// Dummy span for tests or synthetic nodes (offset 0, line 1, column 1, len 0).
    pub fn dummy() -> Self {
        Self {
            offset: 0,
            line: 1,
            column: 1,
            len: 0,
        }
    }

    /// The smallest span containing both `self` and `other`, including any source between them.
    ///
    /// Used where one AST fact is written as several separate source fragments -- a
    /// subsetting-family clause repeated in one usage header, for instance -- so the merged fact
    /// still points at every byte the author wrote for it rather than at the first fragment only.
    pub fn covering(&self, other: &Self) -> Self {
        let (first, second) = if self.offset <= other.offset {
            (self, other)
        } else {
            (other, self)
        };
        let end = second.offset.saturating_add(second.len);
        Self {
            offset: first.offset,
            line: first.line,
            column: first.column,
            len: end.saturating_sub(first.offset),
        }
    }

    /// Legacy single-line projection. Prefer [`crate::ast::ParsedDocument::range`], which uses the
    /// canonical document-owned source index and handles multiline spans.
    #[deprecated(note = "use ParsedDocument::range so multiline ranges use canonical source data")]
    pub fn to_lsp_range(&self) -> (u32, u32, u32, u32) {
        let start_line = self.line.saturating_sub(1);
        let start_char = self.column.saturating_sub(1);
        let end_char = start_char.saturating_add(self.len);
        (start_line, start_char as u32, start_line, end_char as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::Span;

    #[test]
    fn span_dummy() {
        let s = Span::dummy();
        assert_eq!(s.offset, 0);
        assert_eq!(s.line, 1);
        assert_eq!(s.column, 1);
        assert_eq!(s.len, 0);
    }
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Node<T> {
    pub span: Span,
    pub value: T,
}

impl<T: PartialEq> PartialEq for Node<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T: Eq> Eq for Node<T> {}

impl<T> Node<T> {
    pub fn new(span: Span, value: T) -> Self {
        Self { span, value }
    }
}

impl<T> std::ops::Deref for Node<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

/// Trait for generic access to node source span (e.g. visitors).
pub trait AstNode {
    fn span(&self) -> Span;
}

impl<T> AstNode for Node<T> {
    fn span(&self) -> Span {
        self.span
    }
}

/// Classified binary operator for semantic diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BinaryOperator {
    Eq,
    Ne,
    StrictEq,
    StrictNe,
    Lt,
    Le,
    Gt,
    Ge,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Exp,
    Pow,
    And,
    Or,
    Xor,
    Implies,
    Range,
    BitOr,
    BitAnd,
    /// KerML null-coalescing operator `??` (BNF `NullCoalescingExpression`), e.g.
    /// `collection->reduce '+' ?? zero` (Kernel Function Library `DataFunctions.kerml`).
    NullCoalesce,
}

impl BinaryOperator {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Eq => "==",
            Self::Ne => "!=",
            Self::StrictEq => "===",
            Self::StrictNe => "!==",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Mod => "%",
            Self::Pow => "^",
            Self::Exp => "**",
            Self::And => "&&",
            Self::Or => "||",
            Self::Xor => "xor",
            Self::Implies => "implies",
            Self::NullCoalesce => "??",
            Self::Range => "..",
            Self::BitOr => "|",
            Self::BitAnd => "&",
        }
    }
}

/// KerML type-check operator (`istype`, `hastype`, `@`, `as`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TypeCheckKind {
    Istype,
    Hastype,
    At,
    As,
}

/// Classified unary operator.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum UnaryOperator {
    Plus,
    Minus,
    Not,
    BitNot,
}

impl UnaryOperator {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Not => "not",
            Self::BitNot => "~",
        }
    }
}

/// A grammar-owned `SequenceExpressionList`: the comma-separated operand list shared by
/// `SequenceExpression`, `BracketExpression`, and `IndexExpression` (KerML textual BNF
/// 8.2.5.8.2). `comma_before` is absent only on the first element; an optional final comma is
/// retained separately because the grammar admits `OwnedExpression ','?`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SequenceExpressionList {
    pub elements: Vec<SequenceExpressionElement>,
    pub trailing_comma_span: Option<Span>,
}

/// One expression in a [`SequenceExpressionList`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SequenceExpressionElement {
    pub comma_before: Option<Span>,
    pub expression: Node<Expression>,
}

/// The authored spelling of a real literal (`195.3`, `6.022e23`), as a span into the source.
///
/// Resolve through [`crate::ast::ParsedDocument::real_literal`]. The spelling is the fact: a
/// decimal and its scientific-notation equivalent are different authored tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RealLiteral {
    pub(crate) span: Span,
}

impl RealLiteral {
    pub(crate) fn new(span: Span) -> Self {
        Self { span }
    }

    /// The exact source span of the authored token.
    pub fn span(&self) -> &Span {
        &self.span
    }
}

/// An authored `STRING_VALUE` literal, as a span into the source covering the quotes and escapes.
///
/// Resolve through [`crate::ast::ParsedDocument::string_literal`] (authored) or
/// [`crate::ast::ParsedDocument::decoded_string_literal`] (contents with `\"` decoded).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StringLiteral {
    pub(crate) span: Span,
}

impl StringLiteral {
    pub(crate) fn new(span: Span) -> Self {
        Self { span }
    }

    /// The exact source span of the authored token, including its quotes.
    pub fn span(&self) -> &Span {
        &self.span
    }
}

/// Decode an authored `STRING_VALUE` token: strip the delimiting quotes and unescape `\"`.
/// Borrows unless an escape is present. `None` when the token is not a quoted string.
pub(crate) fn decode_string_literal(authored: &str) -> Option<std::borrow::Cow<'_, str>> {
    let inner = authored.strip_prefix('"')?;
    // An unterminated literal keeps everything after the opening quote.
    let inner = inner.strip_suffix('"').unwrap_or(inner);
    if inner.contains("\\\"") {
        Some(std::borrow::Cow::Owned(inner.replace("\\\"", "\"")))
    } else {
        Some(std::borrow::Cow::Borrowed(inner))
    }
}

/// Expression: literals, feature refs, member access, index, bracket/unit, etc.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Expression {
    LiteralInteger(i64),
    LiteralReal(RealLiteral),
    LiteralString(StringLiteral),
    LiteralBoolean(bool),
    /// KerML `LiteralInfinity`, the `*` literal: an unbounded multiplicity bound (`[1..*]`) or
    /// any other expression position (`feature x = *;`).
    LiteralInfinity,
    /// Single name or qualified name.
    FeatureRef(QualifiedReferenceId),
    /// base.member (e.g. engine.fuelCmdPort).
    MemberAccess {
        base: Box<Node<Expression>>,
        member: QualifiedReferenceId,
        separator: ReferenceSeparator,
    },
    /// `base#(operands)`, KerML `IndexExpression`.
    Index {
        base: Box<Node<Expression>>,
        hash_span: Span,
        open_paren_span: Span,
        operands: Box<Node<SequenceExpressionList>>,
        close_paren_span: Span,
    },
    /// `base[operands]`, KerML `BracketExpression`. The operands are ordinary typed
    /// expressions: a unit-looking `SI::mm` remains a source-backed qualified reference and
    /// `N * m` remains a binary expression, rather than being copied into a unit string.
    Bracket {
        base: Box<Node<Expression>>,
        open_bracket_span: Span,
        operands: Box<Node<SequenceExpressionList>>,
        close_bracket_span: Span,
    },
    /// Binary infix operation e.g. `a >= b * c`, `x / y`.
    BinaryOp {
        op: BinaryOperator,
        left: Box<Node<Expression>>,
        right: Box<Node<Expression>>,
    },
    /// Unary prefix: + - ~ not
    UnaryOp {
        op: UnaryOperator,
        operand: Box<Node<Expression>>,
    },
    /// Function-like invocation, e.g. `ComputeMargin(a, b)`.
    Invocation {
        callee: Box<Node<Expression>>,
        args: Vec<Argument>,
    },
    /// Reflective meta cast: `expr meta Metaclass` (e.g. `userActions meta SysML::Usage`).
    MetaCast {
        base: Box<Node<Expression>>,
        metaclass: QualifiedReferenceId,
    },
    /// Metaclassification test: `name @@ Metaclass` (KerML `MetaclassificationTestOperator`).
    MetaClassification {
        operand: QualifiedReferenceId,
        metaclass: QualifiedReferenceId,
    },
    /// Type test: `expr istype Type`, `expr hastype Type`, `expr @ Type`, or `expr as Type`
    /// (or operand-less `istype Type`, `@Type`, etc.).
    TypeCheck {
        kind: TypeCheckKind,
        operand: Option<Box<Node<Expression>>>,
        type_name: QualifiedReferenceId,
    },
    /// Select expression: `base.?selector`.
    Select {
        base: Box<Node<Expression>>,
        selector: QualifiedReferenceId,
    },
    /// Collect expression: `base.**selector`.
    Collect {
        base: Box<Node<Expression>>,
        selector: QualifiedReferenceId,
    },
    /// KerML null or empty sequence ().
    Null,
    /// `(operands)`, KerML `SequenceExpression`. A singleton is still a sequence production;
    /// grouping and comma-list spelling therefore share one source-backed representation.
    Sequence {
        open_paren_span: Span,
        operands: Box<Node<SequenceExpressionList>>,
        close_paren_span: Span,
    },
    /// Constructor/instantiation expression: `new Type(...)` (KerML `ConstructorExpression`,
    /// BNF 8.2.5.8.3). `type_name` is an arena-backed qualified type reference, consistent with
    /// [`Expression::TypeCheck`], [`Expression::MetaCast`], and
    /// [`Expression::MetaClassification`]. `new Foo::Bar(...)` names a type, not a dotted feature
    /// access path.
    Constructor {
        type_name: QualifiedReferenceId,
        args: Vec<Argument>,
    },
    /// Multi-segment dotted feature-chain reference, e.g. `engine.fuelCmdPort.flowRate`.
    /// The arena view preserves each `.`/`::` separator and segment span; a single, unchained
    /// name stays [`Expression::FeatureRef`].
    FeatureChainRef(QualifiedReferenceId),
    /// KerML collection-operator invocation via `->`, e.g. `xs->collect(f)`, `xs->select(p)`,
    /// `xs->size()`, `xs->includes(x)` (PAR-005 item 2). Distinguished from a generic
    /// [`Expression::Invocation`] so the specific operator is recoverable from the AST without
    /// string-matching the callee name.
    CollectionOp {
        op: CollectionOperator,
        base: Box<Node<Expression>>,
        args: Vec<Argument>,
        /// Structured BodyExpression form `->forAll { in ref item : T; predicate }`.
        /// Parenthesized invocation leaves this `None`.
        brace_body: Option<Box<Node<CollectionOperatorBody>>>,
        /// True for the KerML dot shorthand spellings `x.{...}` (collect) and `x.?{...}`
        /// (select), so emission renders the authored form instead of `->collect`/`->select`.
        dot_shorthand: bool,
    },
    /// Metadata-access expression: `expr.metadata` (KerML `MetadataAccessExpression`, BNF
    /// 8.2.5.8.3: `ElementReferenceMember '.' 'metadata'`). Distinct from [`Expression::TypeCheck`]
    /// (`@Type`, classification test), [`Expression::MetaClassification`] (`name @@ Metaclass`),
    /// and [`Expression::MetaCast`] (`expr meta Metaclass`, reflective cast) -- this accesses the
    /// metadata Feature/Element object itself for the referenced element.
    MetadataAccess(Box<Node<Expression>>),
    /// Conditional: `if <test> ? <then> else <else>` (KerML ConditionalExpression; validation
    /// `15_04`, `7b`).
    Conditional {
        test: Box<Node<Expression>>,
        then_expr: Box<Node<Expression>>,
        else_expr: Box<Node<Expression>>,
    },
    /// Extent expression: `all QualifiedName` (KerML; validation `10b`).
    Extent {
        target: QualifiedReferenceId,
    },
    /// Standalone KerML `BodyExpression` used as a primary expression, e.g. the pin
    /// initializers `in whileTest default {true}` / `in untilTest default {false}` (Systems
    /// Library `Actions.sysml`). Shares [`CollectionOperatorBody`]'s `{ parameters* result? }`
    /// shape -- both render the same KerML `ExpressionBody` production -- but stands on its
    /// own instead of following a `->op` collection operator.
    BodyExpr(Box<Node<CollectionOperatorBody>>),
}

/// Structured KerML `BodyExpression` supplied to a collection operator.
///
/// The enclosing [`Node`] spans the complete `{ ... }` form. Exact delimiter and declaration
/// token spans are retained for navigation and diagnostics without scanning the source.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CollectionOperatorBody {
    pub open_brace_span: Span,
    /// Documentation written before the parameters, e.g. `alternatives->minimize { doc /* For a
    /// MinimizeObjective, the best value is the minimum one. */ ... }`
    /// (`sysml.library/Domain Libraries/Analysis/TradeStudies.sysml:88`). A body expression is a
    /// feature body, so it may be documented like any other.
    pub doc: Option<Box<Node<super::DocComment>>>,
    pub parameters: Vec<Node<CollectionOperatorParameter>>,
    /// Members between the parameters and the result. `ExpressionBody = '{' FunctionBodyPart
    /// '}'`, so a body expression owns the same items a calculation body does: `(1..n)->forAll {
    /// in i : Natural; private attribute f = frames#(i); f.valid }` (Geometry Examples/
    /// VehicleGeometryAndCoordinateFrames.sysml).
    pub members: Vec<Node<super::CalcDefBodyElement>>,
    pub result: Option<Box<Node<Expression>>>,
    pub close_brace_span: Span,
}

/// One `UsageDeclaration` parameter in a collection-operator body.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CollectionOperatorParameter {
    /// Direction keyword and its exact authored span. `None` for the undirected form, e.g. `p2`
    /// in `vertices->exists{p2 : Point; ...}` (`sysml.library/Domain Libraries/Geometry/
    /// ShapeItems.sysml:72`) -- a body-expression parameter declares a feature, and a feature
    /// need not be directed.
    pub direction: Option<Node<super::InOut>>,
    /// Exact `ref` keyword span when the parameter is a reference feature.
    pub reference_keyword_span: Option<Span>,
    /// The grammar-owned identification and complete feature-specialization header.
    pub declaration: Node<super::UsageDeclaration>,
    /// How the parameter is terminated: `;` or its own brace body. `in ref a { doc /* ... */ }`
    /// (`TradeStudies.sysml:162`) documents the parameter instead of ending it with `;`.
    pub terminator: CollectionOperatorParameterTerminator,
}

/// What closes a [`CollectionOperatorParameter`] declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CollectionOperatorParameterTerminator {
    /// `p2 : Point;`
    Semicolon { span: Span },
    /// `in ref a { doc /* ... */ }` -- the parameter's own body, holding its documentation.
    Body {
        open_brace_span: Span,
        doc: Option<Box<Node<super::DocComment>>>,
        close_brace_span: Span,
    },
}

/// Move every direct `Node<Expression>` child out of `expr`, replacing each with a cheap
/// non-recursive placeholder, and push it onto `out`. Used by [`Drop for Expression`](Expression)
/// to unwind arbitrarily deep trees (e.g. `((((...))))` or `f(g(h(i(...))))`, which the iterative
/// expression parser now happily accepts instead of stack-overflowing) with an explicit heap `Vec`
/// instead of the native call stack, which Rust's default derived drop glue would otherwise use one
/// frame of per nesting level.
fn take_expression_children(expr: &mut Expression, out: &mut Vec<Node<Expression>>) {
    fn take_box(slot: &mut Box<Node<Expression>>) -> Node<Expression> {
        *std::mem::replace(slot, Box::new(Node::new(Span::dummy(), Expression::Null)))
    }

    match expr {
        Expression::MemberAccess { base, .. }
        | Expression::MetadataAccess(base)
        | Expression::MetaCast { base, .. }
        | Expression::Select { base, .. }
        | Expression::Collect { base, .. } => {
            out.push(take_box(base));
        }
        Expression::Index { base, operands, .. } | Expression::Bracket { base, operands, .. } => {
            out.push(take_box(base));
            out.extend(
                std::mem::take(&mut operands.value.elements)
                    .into_iter()
                    .map(|element| element.expression),
            );
        }
        Expression::BinaryOp { left, right, .. } => {
            out.push(take_box(left));
            out.push(take_box(right));
        }
        Expression::UnaryOp { operand, .. } => {
            out.push(take_box(operand));
        }
        Expression::Invocation { callee, args } => {
            out.push(take_box(callee));
            out.extend(std::mem::take(args).into_iter().map(|arg| arg.value));
        }
        Expression::BodyExpr(body) => {
            if let Some(result) = body.value.result.take() {
                out.push(*result);
            }
        }
        Expression::CollectionOp {
            base,
            args,
            brace_body,
            ..
        } => {
            out.push(take_box(base));
            out.extend(std::mem::take(args).into_iter().map(|arg| arg.value));
            if let Some(body) = brace_body {
                if let Some(result) = body.value.result.take() {
                    out.push(*result);
                }
            }
        }
        Expression::Conditional {
            test,
            then_expr,
            else_expr,
        } => {
            out.push(take_box(test));
            out.push(take_box(then_expr));
            out.push(take_box(else_expr));
        }
        Expression::Constructor { args, .. } => {
            out.extend(std::mem::take(args).into_iter().map(|arg| arg.value));
        }
        Expression::Sequence { operands, .. } => {
            out.extend(
                std::mem::take(&mut operands.value.elements)
                    .into_iter()
                    .map(|element| element.expression),
            );
        }
        Expression::TypeCheck { operand, .. } => {
            if let Some(boxed) = operand.take() {
                out.push(*boxed);
            }
        }
        Expression::LiteralInteger(_)
        | Expression::LiteralReal(_)
        | Expression::LiteralString(_)
        | Expression::LiteralBoolean(_)
        | Expression::LiteralInfinity
        | Expression::FeatureRef(_)
        | Expression::MetaClassification { .. }
        | Expression::Null
        | Expression::FeatureChainRef(_)
        | Expression::Extent { .. } => {}
    }
}

impl Drop for Expression {
    fn drop(&mut self) {
        let mut pending: Vec<Node<Expression>> = Vec::new();
        take_expression_children(self, &mut pending);
        while let Some(mut node) = pending.pop() {
            take_expression_children(&mut node.value, &mut pending);
            // `node` drops here: its children were already moved out above, so this is a shallow,
            // non-recursive drop no matter how deep the original tree was.
        }
    }
}

/// A single invocation/constructor argument: positional or named (KerML `ArgumentList`,
/// BNF 8.2.5.8.3: `PositionalArgumentList | NamedArgumentList`), e.g. `F(a, b)` (positional) vs.
/// `F(x = a, y = b)` (named, via `NamedArgument: ParameterRedefinition '=' ArgumentValue`).
/// PAR-005 item 5: named arguments are real, used syntax in the SysML textual notation (e.g.
/// `new RiskLevel(probability = LevelEnum::low)` in the Systems Library) and previously caused
/// the whole enclosing declaration to fall into parser recovery because only positional
/// expressions were accepted inside `(...)`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Argument {
    /// `Some(parameter)` for a named argument (the redefined parameter reference to the left of
    /// `=`); `None` for a positional argument.
    pub parameter: Option<QualifiedReferenceId>,
    pub value: Node<Expression>,
}

/// Known KerML/SysML collection-operator names reachable via `base->op(...)` (PAR-005 item 2).
/// Not exhaustive of every Kernel/Systems Library function -- `Other` preserves any arrow-invoked
/// name this list doesn't special-case, so no arrow invocation is ever lost or misclassified as a
/// plain member call.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CollectionOperator {
    Collect,
    Select,
    SelectOne,
    Size,
    IsEmpty,
    NotEmpty,
    Includes,
    Including,
    Excludes,
    Excluding,
    ExcludingAt,
    ExcludingOnce,
    Equals,
    ForAll,
    Exists,
    Sum,
    Sort,
    Filter,
    Reduce,
    /// Any other arrow-invoked name not special-cased above, e.g. `->minimize`, `->maximize`,
    /// retained as its authored spelling.
    Other(OperatorSpelling),
}

/// The authored spelling of an operator the grammar does not classify, as a span into the source.
///
/// Resolve through [`crate::ast::ParsedDocument::operator_spelling`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OperatorSpelling {
    pub(crate) span: Span,
}

impl OperatorSpelling {
    pub(crate) fn new(span: Span) -> Self {
        Self { span }
    }

    /// The exact source span of the authored token.
    pub fn span(&self) -> &Span {
        &self.span
    }
}

impl CollectionOperator {
    /// Classify an arrow-invoked name from its authored bytes; an unrecognized name is retained
    /// by `span`.
    pub(crate) fn from_authored(name: &[u8], span: Span) -> Self {
        match name {
            b"collect" => Self::Collect,
            b"select" => Self::Select,
            b"selectOne" => Self::SelectOne,
            b"size" => Self::Size,
            b"isEmpty" => Self::IsEmpty,
            b"notEmpty" => Self::NotEmpty,
            b"includes" => Self::Includes,
            b"including" => Self::Including,
            b"excludes" => Self::Excludes,
            b"excluding" => Self::Excluding,
            b"excludingAt" => Self::ExcludingAt,
            b"excludingOnce" => Self::ExcludingOnce,
            b"equals" => Self::Equals,
            b"forAll" => Self::ForAll,
            b"exists" => Self::Exists,
            b"sum" => Self::Sum,
            b"sort" => Self::Sort,
            b"filter" => Self::Filter,
            b"reduce" => Self::Reduce,
            _ => Self::Other(OperatorSpelling::new(span)),
        }
    }

    /// The classified operator's spelling; `None` for [`Self::Other`], whose spelling lives in
    /// the document.
    pub fn classified_name(&self) -> Option<&'static str> {
        Some(match self {
            Self::Collect => "collect",
            Self::Select => "select",
            Self::SelectOne => "selectOne",
            Self::Size => "size",
            Self::IsEmpty => "isEmpty",
            Self::NotEmpty => "notEmpty",
            Self::Includes => "includes",
            Self::Including => "including",
            Self::Excludes => "excludes",
            Self::Excluding => "excluding",
            Self::ExcludingAt => "excludingAt",
            Self::ExcludingOnce => "excludingOnce",
            Self::Equals => "equals",
            Self::ForAll => "forAll",
            Self::Exists => "exists",
            Self::Sum => "sum",
            Self::Sort => "sort",
            Self::Filter => "filter",
            Self::Reduce => "reduce",
            Self::Other(_) => return None,
        })
    }
}

/// Multiplicity bounds, e.g. `[1..*]`, `[0..1]`, `[3]` (PAR-004/PAR-003 item 5).
///
/// KerML `MultiplicityRange`: `'[' (lowerBound '..')? upperBound ']'`. A bare bound like `[3]`
/// authors only the upper bound, so `lower` is `None`; `[3..3]` authors both. An unbounded `*` is
/// the [`Expression::LiteralInfinity`] bound it is written as.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Multiplicity {
    /// The authored lower bound, e.g. `1` in `[1..*]`; `None` when no `lowerBound '..'` was
    /// written (`[3]`, `[*]`).
    pub lower: Option<Box<Node<Expression>>>,
    /// The upper bound, always authored: `*` in `[1..*]` is [`Expression::LiteralInfinity`],
    /// `3` in `[3]` is the integer literal.
    pub upper: Box<Node<Expression>>,
    /// Span of the whole `[...]` fragment, including the brackets.
    pub span: Span,
}

/// Equality ignores `span`, matching `Node<T>`'s convention elsewhere in this crate: hand-built
/// expected ASTs in tests don't need to reproduce real source spans to compare equal.
impl PartialEq for Multiplicity {
    fn eq(&self, other: &Self) -> bool {
        self.lower == other.lower && self.upper == other.upper
    }
}

impl Eq for Multiplicity {}

/// Whether a [`TypingRelationship`] is a `:` typing/definition relationship or a `:>`
/// subclassification/specialization relationship (PAR-004 item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TypingKind {
    /// `:` / `defined by` / `typed by` — this feature is typed by the target.
    Typing,
    /// `:>` / `specializes` — this definition/usage specializes (subclassifies) the target.
    Subclassification,
}

/// A typing or subclassification relationship target, e.g. the `ISQ::mass` in `attribute mass :
/// ISQ::mass;` (typing) or the `Vehicle` in `part def Car :> Vehicle;` (subclassification)
/// (PAR-004 item 1, folding in PAR-003's conjugation concept from item 4).
///
/// The target is a list of document-local [`QualifiedReferenceId`]s rather than a joined string:
/// a `:` / `:>` clause can name more than one comma-separated target (e.g. `:> Base, Other`), and
/// the shared arena keeps every target's `::`- vs. `.`-separated segments distinct. Almost always
/// has exactly one element -- use [`TypingRelationship::first_target`] for that common case.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TypingRelationship {
    /// The type/supertype target(s), e.g. `[ISQ::mass]`. Always has at least one element.
    pub target: Vec<QualifiedReferenceId>,
    pub kind: TypingKind,
    /// Span of the whole relationship fragment (operator/keyword through target), when known.
    pub span: Span,
    /// True when the target was written with a leading `~` (conjugated typing/definition
    /// identity), e.g. `~PortConjugate` in `port p : ~PortConjugate;`. The `~` is stripped from
    /// `target` once captured here.
    pub is_conjugated: bool,
    /// True for a relationship the parser infers rather than one explicitly written in source.
    /// Always `false` today — nothing in this parser currently produces implied relationships —
    /// but the field exists so a future implied-relationship producer doesn't need another AST
    /// migration.
    pub is_implied: bool,
    /// Which spelling the author wrote for the relationship operator. Emission renders this
    /// spelling instead of canonicalizing `specializes` to `:>` / `defined by` to `:`.
    pub spelling: TypingSpelling,
}

/// The authored spelling of a [`TypingRelationship`]'s operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TypingSpelling {
    /// The symbolic operator: `:` for typing, `:>` for subclassification.
    Operator,
    /// The `specializes` keyword (subclassification).
    Specializes,
    /// The `defined by` keyword pair (typing).
    DefinedBy,
    /// The `typed by` keyword pair (typing).
    TypedBy,
}

/// Equality ignores `span`, matching `Node<T>`'s span-ignoring convention: where a relationship
/// was authored is provenance.
///
/// `spelling` is compared. `specializes B` and `:> B` do name the same relationship, but the
/// spelling is what the author wrote and what emission reproduces
/// ([`crate::emit`] matches on it), so excluding it from equality meant a formatter that swapped
/// one keyword for the other would pass every whole-AST comparison in the suite.
impl PartialEq for TypingRelationship {
    fn eq(&self, other: &Self) -> bool {
        self.target == other.target
            && self.kind == other.kind
            && self.spelling == other.spelling
            && self.is_conjugated == other.is_conjugated
            && self.is_implied == other.is_implied
    }
}

impl Eq for TypingRelationship {}

impl TypingRelationship {
    /// The single target for the overwhelmingly common case of a `:`/`:>` clause naming exactly
    /// one type. Returns the first target when a rare comma-separated multi-target clause is
    /// present, and `None` only if `target` is unexpectedly empty.
    pub fn first_target(&self) -> Option<QualifiedReferenceId> {
        self.target.first().copied()
    }
}

/// Which of a subsetting clause's two interchangeable spellings the author wrote.
///
/// The grammar gives each kind both an operator and a keyword -- `Crossings = ( '=>' | 'crosses' )
/// OwnedCrossSubsetting` and `ReferencesKeyword = '::>' | 'references'` (KerML BNF 615-621) -- and
/// they mean the same thing, so this is emission and provenance information, exactly like
/// [`TypingSpelling`]. Without it the formatter rewrote every authored keyword into its operator:
/// `feature f crosses a;` came back as `feature f => a;`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SubsettingSpelling {
    /// The symbolic operator: `:>`, `::>`, `:>>`, `=>`.
    Operator,
    /// The keyword: `subsets`, `references`, `redefines`, `crosses`, `intersects`.
    Keyword,
}

/// Which subsetting-family clause a [`SubsettingRelationship`] came from (PAR-004 item 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SubsettingKind {
    /// `:>` / `subsets`.
    Subsets,
    /// `::>` / `references` (reference subsetting).
    References,
    /// `:>>` / `redefines`.
    Redefines,
    /// `=>` / `crosses` (cross subsetting).
    Crosses,
    /// `intersects` (KerML `Intersecting`).
    Intersects,
}

/// A relationship clause that can name several targets, such as `subsets` or `redefines`.
///
/// Owners represent the grammar production they accept: fixed-cardinality usage headers keep
/// distinct typed slots, while repeatable KerML feature specializations keep ordered enum
/// alternatives. The relationship itself therefore carries targets and spelling, never the
/// owning header's clause cardinality or order.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SubsettingRelationship {
    /// The subsetted or redefined targets, e.g. `[rearWheel]`. A clause can name more than
    /// one comma-separated target; almost always has exactly one element -- use
    /// [`SubsettingRelationship::first_target`] for that common case.
    pub target: Vec<QualifiedReferenceId>,
    pub kind: SubsettingKind,
    /// Which of the clause's two interchangeable spellings was authored. See
    /// [`SubsettingSpelling`].
    pub spelling: SubsettingSpelling,
    /// Span of the whole relationship fragment (operator/keyword through target).
    pub span: Span,
    /// True for a relationship the parser infers rather than one explicitly written in source.
    /// Always `false` today, matching [`TypingRelationship::is_implied`]'s rationale.
    pub is_implied: bool,
}

/// Equality ignores `span`, matching [`TypingRelationship`]'s convention.
/// `spelling` is compared, for the reason [`TypingRelationship`]'s equality states: excluding it
/// would let a formatter that swapped `crosses` for `=>` pass every whole-AST comparison.
impl PartialEq for SubsettingRelationship {
    fn eq(&self, other: &Self) -> bool {
        self.target == other.target
            && self.kind == other.kind
            && self.spelling == other.spelling
            && self.is_implied == other.is_implied
    }
}

impl SubsettingRelationship {
    /// The single target for the overwhelmingly common case of a subsetting-family clause naming
    /// exactly one target. Returns the first target when a rare comma-separated multi-target
    /// clause is present, and `None` only if `target` is unexpectedly empty.
    pub fn first_target(&self) -> Option<QualifiedReferenceId> {
        self.target.first().copied()
    }
}

impl Eq for SubsettingRelationship {}

/// One authored reference-subsetting or cross-subsetting clause.
/// The owning field or specialization variant determines the relationship kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SingleTargetSubsetting {
    pub target: QualifiedReferenceId,
    pub spelling: SubsettingSpelling,
}

/// A connector/interface endpoint, wrapping the endpoint's path expression with its own span
/// (PAR-004 item 3). Distinguishes an endpoint from an arbitrary standalone
/// [`Expression`]/[`Node<Expression>`] appearing elsewhere in the AST. The endpoint's own `span`
/// runs from its multiplicity or declared name, when present, to the end of the target
/// expression; for an unadorned endpoint it equals the expression's span.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ConnectionEnd {
    /// `( declaredName = Name ReferencesKeyword )?` of `ConnectorEnd` (reference
    /// `SysML.xtext:998-1002`; SysML BNF `ConnectorEnd`): the end's own name ahead of its
    /// `::>` / `references` target, `connect bead references t.bead to mountingRim references
    /// w.rim;` (`09. Connections`). `None` for the far more common bare target.
    pub declared_name: Option<ConnectorEndName>,
    pub expression: Node<Expression>,
    /// Endpoint multiplicity (§6 G24), as in `connect [0..1] a.p1 to [1] b.p2;` from the OMG spec
    /// Annex `7a1-Variant Configuration - General Concept-a.sysml`. `None` for the (far more
    /// common) unadorned endpoint.
    pub multiplicity: Option<Node<Multiplicity>>,
    pub span: Span,
}

/// The `Name ReferencesKeyword` half of a `ConnectorEnd`: a declaration label, never a
/// reference, and the authored spelling of the operator that follows it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ConnectorEndName {
    pub name: DeclarationName,
    pub operator: crate::ast::InterfaceEndReferenceOperator,
}

/// Equality ignores `span`, matching [`TypingRelationship`]'s convention.
impl PartialEq for ConnectionEnd {
    fn eq(&self, other: &Self) -> bool {
        self.declared_name == other.declared_name
            && self.expression == other.expression
            && self.multiplicity == other.multiplicity
    }
}

impl Eq for ConnectionEnd {}

impl Expression {
    /// Whether this expression node is a literal Boolean.
    pub fn is_boolean_literal(&self) -> bool {
        matches!(self, Self::LiteralBoolean(_))
    }

    /// Whether this expression is an `@` classification test: either the operand-less `@Type`
    /// form used by filter conditions or the infix `x @ Type` form.
    ///
    /// Every such expression also satisfies [`Self::is_type_check`]; test this predicate first
    /// when the two must be routed differently. The forms are told apart by the operand:
    /// `TypeCheck { kind: TypeCheckKind::At, operand: None, .. }` is `@Type`, and `Some(_)` is
    /// `x @ Type`. The `@@` metaclassification test is [`Expression::MetaClassification`] and
    /// satisfies neither predicate.
    pub fn is_classification(&self) -> bool {
        matches!(
            self,
            Self::TypeCheck {
                kind: TypeCheckKind::At,
                ..
            }
        )
    }

    /// Whether this expression is a KerML type test (`istype` / `hastype` / `@` / `as`), with or
    /// without an operand. This includes every `@` classification test (operand-less `@Type`
    /// filters and infix `x @ Type`), which [`Self::is_classification`] singles out.
    pub fn is_type_check(&self) -> bool {
        matches!(self, Self::TypeCheck { .. })
    }

    /// Whether a binary operator is a comparison.
    pub fn binary_op_is_comparison(op: &BinaryOperator) -> bool {
        matches!(
            op,
            BinaryOperator::Eq
                | BinaryOperator::Ne
                | BinaryOperator::StrictEq
                | BinaryOperator::StrictNe
                | BinaryOperator::Lt
                | BinaryOperator::Le
                | BinaryOperator::Gt
                | BinaryOperator::Ge
        )
    }

    /// Whether a binary operator is logical (`and` / `or` / `xor` / `implies`).
    pub fn binary_op_is_logical(op: &BinaryOperator) -> bool {
        matches!(
            op,
            BinaryOperator::And
                | BinaryOperator::Or
                | BinaryOperator::Xor
                | BinaryOperator::Implies
        )
    }
}

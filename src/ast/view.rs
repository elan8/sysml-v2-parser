use super::behavior::InOutDecl;
use super::body::Body;
use super::common::DeclarationName;
use super::common::{AnnotatingMember, Identification, ParseErrorNode};
use super::common::{FilterMember, ImportTarget};
use super::feature_value::FeatureValue;
use super::membership::Membership;
use super::package::{LibraryPackage, Package};
use super::requirement::RequirementDefBody;
use super::structure::{DefinitionPrefix, MetadataKeywordUsage};
use crate::ast::core::{
    Expression, Multiplicity, Node, SubsettingRelationship, TypingRelationship,
};
use crate::ast::QualifiedReferenceId;

/// Constraint definition: `constraint def` Identification body.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ConstraintDef {
    /// `BasicDefinitionPrefix = isAbstract ?= 'abstract' | isVariation ?= 'variation'`
    /// (SysML BNF 219; Pilot `SysML.xtext` 490) -- one slot, two alternatives, carrying the
    /// authored keyword's exact span. `ConstraintDefinition` (SysML BNF 1378) reaches it through
    /// `OccurrenceDefinitionPrefix` (SysML BNF 541).
    pub definition_prefix: Option<Node<DefinitionPrefix>>,
    /// `OccurrenceDefinitionPrefix = BasicDefinitionPrefix? ( isIndividual ?= 'individual' ... )?`
    /// (SysML BNF 541; Pilot `SysML.xtext` 804): `individual` is legal on every definition kind
    /// that reaches this prefix, carried the same way as [`super::ActionDef::is_individual`].
    pub is_individual: bool,
    pub identification: Identification,
    pub specializes: Option<Node<TypingRelationship>>,
    pub body: ConstraintDefBody,
    pub membership: Membership,
}

/// Constraint usage: `constraint` name (feature usage header: typing/subsetting/multiplicity/
/// `ordered`/`nonunique`)? body. Package-level only -- mirrors [`ConstraintDef`]'s existing
/// `abstract`/`def`-less real-library forms (`Systems Library/Constraints.sysml`'s
/// `constraintChecks`/`assertedConstraintChecks`/`negatedConstraintChecks`), which previously had
/// no distinct usage-side AST node and folded into `ConstraintDef` (see
/// `parser::constraint::constraint_def`'s doc comment history).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ConstraintUsage {
    /// The complete `OccurrenceUsagePrefix` this usage was written with
    /// (`ConstraintUsage = OccurrenceUsagePrefix 'constraint' ConstraintUsageDeclaration
    /// CalculationBody`, SysML BNF 1382).
    ///
    /// The same shared component `OccurrenceUsage`, `ItemUsage`, `SatisfyRequirementUsage` and
    /// `PartUsage` carry. Nothing was deleted to make room, because nothing was here: the parser
    /// consumed a leading `abstract` and discarded it, and every other slot -- `ref` above all --
    /// was not recognized, so `ref constraint self : ConstraintCheck :>> BooleanEvaluation::self;`
    /// (Systems Library `Constraints.sysml:20`) was shredded into a bare `'ref';` expression plus
    /// a separate constraint usage, with no diagnostic.
    pub prefix: crate::ast::OccurrenceUsagePrefix,
    pub name: Option<DeclarationName>,
    pub short_name: Option<DeclarationName>,
    /// The whole `Typings` clause. `Typings = TypedBy ( ',' FeatureTyping )*`, so `constraint c
    /// : A, B;` has two types; a single `type_name` kept only the first and dropped the rest
    /// without a diagnostic (#174).
    pub typing: Option<Node<crate::ast::TypingRelationship>>,
    pub multiplicity: Option<Node<Multiplicity>>,
    /// Usage-level `:>` subsetting, e.g. `constraint c :> Base;`. Mirrors
    /// `ConnectionUsageMember::subsets`.
    pub subsets: Option<Node<SubsettingRelationship>>,
    /// Usage-level `:>>` redefinition, e.g. `constraint c :>> Base;`. Mirrors
    /// `ConnectionUsageMember::redefines`.
    pub redefines: Option<Node<SubsettingRelationship>>,
    /// Authored reference subsetting (`::>` or `references`).
    pub references: Vec<Node<crate::ast::SingleTargetSubsetting>>,
    pub body: ConstraintDefBody,
    pub membership: Membership,
}

pub type ConstraintDefBody = Body<ConstraintDefBodyElement>;

// `AnnotatingMember` is the whole `AnnotatingElement` production, making it inherently larger
// than sibling variants like `Error`; boxing just this one variant in just this one enum would be
// inconsistent with the ~27 other body-element enums sharing the same `Annotating(AnnotatingMember)`
// shape crate-wide, so the size difference is accepted here rather than partially addressed --
// exactly as `RequirementDefBodyElement` records for `AttributeUsage`. The lint only became
// audible once `Constraint` was boxed, which made this enum smaller, not larger.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ConstraintDefBodyElement {
    /// `Dependency`, a `DefinitionElement` reached through this body's `DefinitionMember`.
    Dependency(Node<crate::ast::Dependency>),
    Error(Node<ParseErrorNode>),
    /// The complete `AnnotatingElement` production; see [`crate::ast::AnnotatingMember`].
    Annotating(AnnotatingMember),
    /// `#Tag` metadata reference: `PrefixMetadataMember` prefixing the next member, or the
    /// `ExtendedUsage` member spelling `#Tag;` / `#Tag { ... }`. This scope reaches both --
    /// every member may carry a prefix, and `ExtendedUsage` is a `NonOccurrenceUsageElement` --
    /// but modelled neither, so a `#` member was reported unsupported here.
    MetadataKeywordUsage(Node<MetadataKeywordUsage>),
    /// `AliasMember`, reached through `CalculationBodyItem -> ActionBodyItem ->
    /// NonBehaviorBodyItem`. The shared source-backed [`crate::ast::AliasDef`] owns its
    /// identification, target, relationship body, and membership.
    AliasDef(Node<crate::ast::AliasDef>),
    InOutDecl(Box<Node<InOutDecl>>),
    /// Terminal ResultExpressionMember, without a semicolon.
    Expression(Node<Expression>),
    /// An explicitly introduced `return expression;` member.
    ReturnExpression(Node<Expression>),
    /// A `constraint` member nested inside a `constraint def { ... }` body (e.g. the Systems
    /// Library's `RequirementConstraintCheck::assumptions`/`::constraints`, redefined/subset
    /// from another constraint). Not boxed: `ConstraintUsage` is a small struct and the
    /// recursion into its own `body: ConstraintDefBody` already passes through a `Vec`.
    /// Boxed because the shared `OccurrenceUsagePrefix` makes `ConstraintUsage` much the largest
    /// member of this scope; the indirection keeps the enum the size of its other variants.
    Constraint(Box<Node<ConstraintUsage>>),
    /// `attribute` usage member (`attribute a : T;`), or the keyword-less `:>> name = …` binding
    /// inside `require name { … }` (validation `10c`).
    AttributeUsage(Box<Node<crate::ast::AttributeUsage>>),
    /// Keyword-less feature declaration (`mass : Real;`): a constraint definition body is a
    /// `DefinitionBody`, so it owns usages as well as the constraint expression.
    FeatureDecl(Box<Node<crate::ast::DefaultReferenceUsage>>),
    /// `require` / `assume` member, e.g. `require viewpointSatisfactions { ... }` inside a
    /// `satisfy requirement ... by that { ... }` body (Systems Library `Views.sysml:43`). The
    /// brace-bodied form previously fell through to the terminal expression arm, which consumed
    /// the name and then could not account for the `{`.
    RequireConstraint(Box<Node<crate::ast::RequireConstraint>>),
    /// `ConstraintDefinition`/`ConstraintUsage` own a `CalculationBody`, which reaches
    /// `ActionBodyItem -> NonBehaviorBodyItem -> StructureUsageMember -> PartUsage` (SysML BNF
    /// 1366, 901, 910, 623). The scope had no variant for one, so `part p : T;` fell through to
    /// the terminal expression arm and was shredded into `'part';` and `p : T;` with no
    /// diagnostic -- input a round trip then wrote back out as two members.
    PartUsage(Box<Node<crate::ast::PartUsage>>),
    /// `ReturnParameterMember`, the second alternative of `CalculationBodyItem = ActionBodyItem
    /// | ReturnParameterMember` (SysML BNF 1366, 1370). `ConstraintDefinition` and
    /// `ConstraintUsage` both end in `CalculationBody` (SysML BNF 1378, 1382, 1359), so a
    /// constraint body owns a `return` member exactly as a calculation body does; the scope
    /// modelled none, so `return result = allTrue(assumptions()) implies
    /// allTrue(constraints()) { doc /* … */ }` (Systems Library `Requirements.sysml:41`) reached
    /// the terminal expression arm, which read the keyword as a name, emitted `'return';` and
    /// `result;` as two invented members, and then reported the remainder of the real member as
    /// `recovered_constraint_body_element`.
    ///
    /// Deliberate duplication, recorded rather than hidden: this enum and
    /// [`CalcDefBodyElement`] model the one `CalculationBody` production, and this variant is
    /// the same node [`CalcDefBodyElement::ReturnDecl`] carries. They are not yet one enum
    /// because this scope also carries `Constraint`, `RequireConstraint` and `FeatureDecl`,
    /// whose membership in a calculation body is its own question. Unifying them is follow-up
    /// work; this variant closes the member gap without deciding it.
    ReturnDecl(Box<Node<ReturnDecl>>),
    /// An `ActionBodyItem`, the first alternative of `CalculationBodyItem = ActionBodyItem |
    /// ReturnParameterMember` (SysML BNF 1366-1368), dispatched exactly as
    /// [`CalcDefBodyElement::ActionMember`] is: the two enums model the one `CalculationBody`
    /// (see [`Self::ReturnDecl`]). Control nodes are the case that matters -- `constraint def C {
    /// fork f; }` is grammatical, and only `validateControlNodeOwningType` rejects it, which is
    /// a semantic rule, not a parse error.
    ActionMember(Box<Node<crate::ast::ActionDefBodyElement>>),
}

/// constraint body {}
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ConstraintBody {
    Semicolon,
    Brace, // Often contains docs or block of expressions
}

/// Calc definition: `calc def` Identification body.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CalcDef {
    /// `BasicDefinitionPrefix = isAbstract ?= 'abstract' | isVariation ?= 'variation'`
    /// (SysML BNF 219; Pilot `SysML.xtext` 490) -- one slot, two alternatives, carrying the
    /// authored keyword's exact span. `CalculationDefinition` (SysML BNF 1351) reaches it through
    /// `OccurrenceDefinitionPrefix` (SysML BNF 541).
    pub definition_prefix: Option<Node<DefinitionPrefix>>,
    /// `OccurrenceDefinitionPrefix = BasicDefinitionPrefix? ( isIndividual ?= 'individual' ... )?`
    /// (SysML BNF 541; Pilot `SysML.xtext` 804): `individual` is legal on every definition kind
    /// that reaches this prefix, carried the same way as [`super::ActionDef::is_individual`].
    pub is_individual: bool,
    pub identification: Identification,
    /// Supertype(s) after `:>`, e.g. `Some(..)` for `calc def X :> Y { }`. Mirrors
    /// `PartDef::specializes`/`ActionDef::specializes`.
    pub specializes: Option<Node<TypingRelationship>>,
    pub body: CalcDefBody,
    pub membership: Membership,
}

/// Calculation usage: `calc` Identification (`:` type)? body.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CalcUsage {
    /// The complete `OccurrenceUsagePrefix` this usage was written with (`CalculationUsage :
    /// CalculationUsage = OccurrenceUsagePrefix 'calc' ActionUsageDeclaration CalculationBody`,
    /// SysML BNF 1388): direction, `derived`, `abstract`/`variation`, `constant`, `ref`,
    /// `individual`, the portion kind and `#Tag` extension keywords. The same shared component
    /// [`ConstraintUsage`] and `PartUsage` carry; it replaces the flattened `is_abstract`,
    /// `direction` and `is_reference` fields, which covered only `RefPrefix` plus `ref`, so
    /// `individual calc c;` was rejected.
    pub prefix: crate::ast::OccurrenceUsagePrefix,
    pub identification: Identification,
    /// `Typings = TypedBy ( ',' FeatureTyping )*`: every authored type, in order. A single
    /// `type_name` used to keep only the first, so `calc c : C1, C2;` lost `C2`.
    pub typing: Option<Node<crate::ast::TypingRelationship>>,
    pub multiplicity: Option<Node<Multiplicity>>,
    /// `MultiplicityPart`'s `ordered`/`nonunique` keyword slots after the multiplicity, e.g.
    /// `abstract calc calculations: Calculation[0..*] nonunique :> actions, evaluations { ... }`
    /// (Systems Library `Calculations.sysml`).
    pub multiplicity_modifiers: crate::ast::MultiplicityModifiers,
    /// `:>` subsets clause, which may name several comma-separated targets.
    pub subsets: Option<Node<SubsettingRelationship>>,
    /// Redefinition targets for `calc :>> name { … }` and multi-target trailing clauses.
    pub redefines: Option<Vec<QualifiedReferenceId>>,
    /// `= expr` / `:= expr` binding (`in calc scenario = cityScenario;`, validation `10c`).
    /// Authored reference subsetting (`::>` or `references`).
    pub references: Vec<Node<crate::ast::SingleTargetSubsetting>>,
    pub value: Option<Node<crate::ast::FeatureValue>>,
    pub body: CalcDefBody,
    pub membership: Membership,
}

pub type CalcDefBody = Body<CalcDefBodyElement>;

/// A `Package` admitted through KerML `TypeBodyElement -> NonFeatureMember`.
///
/// Visibility lives on [`Package::membership`]: every package occurrence is a `PackageMember`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CalcDefBodyPackageMember {
    pub package: Node<Package>,
}

/// A `LibraryPackage` admitted through KerML `TypeBodyElement -> NonFeatureMember`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CalcDefBodyLibraryPackageMember {
    pub package: Node<LibraryPackage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[allow(clippy::large_enum_variant)]
pub enum CalcDefBodyElement {
    /// `Dependency`, a `DefinitionElement` reached through this body's `DefinitionMember`.
    Dependency(Node<crate::ast::Dependency>),
    Error(Node<ParseErrorNode>),
    /// The complete `AnnotatingElement` production; see [`crate::ast::AnnotatingMember`].
    Annotating(AnnotatingMember),
    /// `#Tag` metadata reference: `PrefixMetadataMember` prefixing the next member, or the
    /// `ExtendedUsage` member spelling `#Tag;` / `#Tag { ... }`. This scope reaches both --
    /// every member may carry a prefix, and `ExtendedUsage` is a `NonOccurrenceUsageElement` --
    /// but modelled neither, so a `#` member was reported unsupported here.
    MetadataKeywordUsage(Node<MetadataKeywordUsage>),
    /// `MemberPrefix Package` in a KerML type/function/classifier body.
    Package(CalcDefBodyPackageMember),
    /// `MemberPrefix LibraryPackage` in a KerML type/function/classifier body.
    LibraryPackage(CalcDefBodyLibraryPackageMember),
    /// `CalculationBodyItem = ActionBodyItem | ReturnParameterMember` (SysML 8.2.2.19), so a
    /// calculation body owns every action-body member as well as its own `return`. They arrive
    /// through the action dispatcher rather than as fifteen restated variants, the way
    /// [`crate::ast::DefinitionBodyElement::OccurrenceMember`] delegates its member set.
    ///
    /// Only a SysML calculation body produces this. `calc_def_body` also serves KerML type
    /// bodies, whose `TypeBodyElement` has no action-node alternative, so the calculation
    /// entry point is the only one that dispatches it. Splitting the two scopes into their own
    /// element enums is Phase-4 work; this variant does not make that debt worse.
    ActionMember(Box<Node<crate::ast::ActionDefBodyElement>>),
    /// A KerML explicit relationship declaration admitted through
    /// `TypeBodyElement -> NonFeatureMember`, such as
    /// `subset later.successors subsets earlier.successors;`.
    KermlRelationship(Box<Node<crate::ast::KermlRelationshipDecl>>),
    /// KerML feature member (`derived var feature x : T[mult] redefines y;`, `feature all
    /// s: Occurrence subsets a inverse of b { ... }`); see
    /// [`crate::ast::KermlFeature`].
    KermlFeature(Box<Node<crate::ast::KermlFeature>>),
    /// KerML invariant member (`inv name? { expr }`); see
    /// [`crate::ast::KermlInvariantMember`].
    Invariant(Box<Node<crate::ast::KermlInvariantMember>>),
    /// KerML connector member; see [`crate::ast::KermlConnectorMember`].
    Connector(Box<Node<crate::ast::KermlConnectorMember>>),
    /// KerML binding connector member; see [`crate::ast::KermlBindingMember`].
    Binding(Box<Node<crate::ast::KermlBindingMember>>),
    /// KerML succession member; see [`crate::ast::KermlSuccessionMember`].
    Succession(Box<Node<crate::ast::KermlSuccessionMember>>),
    /// KerML flow member: `flow a.y to b.x1;` inside a `classifier`/`struct`/`class`/`behavior`/
    /// `datatype`/`function` body.
    ///
    /// `TypeBodyElement` (KerML BNF 434) reaches `FeatureMember` (519) -> `OwnedFeatureMember`
    /// (526) -> `FeatureElement` (360), whose alternatives include `Flow` (369, defined at KerML
    /// BNF 1303 as `FeaturePrefix 'flow' FlowDeclaration TypeBody`). `FlowDeclaration` (1311)
    /// has the endpoint-only spelling `FlowEndMember 'to' FlowEndMember`, which is the one this
    /// variant is named for.
    ///
    /// The scope had no arm for it at all: `flow a.y to b.x1;` fell through to the terminal
    /// bare-expression fallback and was shredded into four unrelated members -- `'flow';`,
    /// `a.y;`, `'to';`, `b.x1;` -- with no diagnostic, and a round trip wrote all four back out
    /// (spec42 Gap 61). Modelled by the same [`crate::ast::FlowUsage`] node the SysML sibling
    /// scopes already use, because `FlowUsage` (SysML BNF 825) and KerML `Flow` share this
    /// surface syntax and its typed endpoint pair.
    FlowUsage(Box<Node<crate::ast::FlowUsage>>),
    /// `import` member inside a type body (`private import SequenceFunctions::*;`, Kernel
    /// Function Library `VectorFunctions.kerml`).
    Import(Box<Node<crate::ast::Import>>),
    /// `AliasMember`, admitted directly by KerML `TypeBodyElement` and by a SysML calculation
    /// body through `CalculationBodyItem -> ActionBodyItem -> NonBehaviorBodyItem`.
    ///
    /// The source-backed [`crate::ast::AliasDef`] already owns its identification, target,
    /// relationship body, and membership. Keeping that grammar-owned node here avoids the
    /// expression fallback splitting `alias name for Target;` into unrelated members.
    AliasDef(Node<crate::ast::AliasDef>),
    /// Nested `attribute` usage member (`private attribute position : Natural[1] = ...;`,
    /// Systems Library `Interfaces.sysml`; previously captured opaquely).
    ///
    /// Also the keyword-led-but-nameless redefinition spelling `redefines predecessors [0];`,
    /// which is a `Feature` (KerML BNF 562) whose `FeatureDeclaration` (601) is nothing but a
    /// `FeatureSpecializationPart` (632) = `FeatureSpecialization+ MultiplicityPart?`, with the
    /// specialization being `Redefinitions` (663) -> `Redefines` (666) = `REDEFINES
    /// OwnedRedefinition`. The same node
    /// [`crate::ast::OccurrenceBodyElement::AttributeUsage`] and
    /// [`crate::ast::ConstraintDefBodyElement::AttributeUsage`] already carry it in, from the
    /// same `redefinition_feature_binding` parser (spec42 Gap 61).
    AttributeUsage(Box<Node<crate::ast::AttributeUsage>>),
    /// `assert constraint { ... }` member inside a type body (`ScalarValues.kerml`).
    AssertConstraint(Box<Node<crate::ast::AssertConstraintMember>>),
    /// Nested KerML classifier declaration inside a type body (`struct StructuredSurface
    /// specializes StructuredSpaceObject, Surface { ... }` inside a struct body,
    /// Kernel Semantic Library `Objects.kerml`).
    KermlClassifier(Box<Node<crate::ast::KermlClassifierDecl>>),
    /// Keyword-less feature binding, named (`private instantNum: Natural[1] = ...;`) or the
    /// anonymous leading-redefinition form (`:>> dimension = size(components);`,
    /// `VectorValues.kerml`).
    DefaultReferenceUsage(Box<Node<crate::ast::DefaultReferenceUsage>>),
    ReturnDecl(Box<Node<ReturnDecl>>),
    /// Terminal ResultExpressionMember, without a semicolon.
    Expression(Node<Expression>),
    /// An explicitly introduced `return expression;` member.
    ReturnExpression(Node<Expression>), // formula
    /// Nested `calc` usage inside a calc body (validation `10b` rollups).
    CalcUsage(Box<Node<CalcUsage>>),
    /// Nested `calc def` inside a calc body (Domain Libraries `SampledFunctions.sysml`'s
    /// private `Linear` rollup helper).
    CalcDef(Box<Node<CalcDef>>),
    /// Directed `in part …` parameter (validation `10b`).
    PartUsage(Box<Node<crate::ast::PartUsage>>),
}

/// Return declaration: `return` (`:>>`)? name? (`:`|`:>`) type (`=` expr)? `;`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ReturnDecl {
    /// Kind keyword between `return` and the declaration (`return attribute verdict :
    /// VerdictKind = ...;`, `return feature timeSignal : TimeSignal[1] = ...`, Kernel Semantic
    /// Library `Observation.kerml`/`Triggers.kerml`).
    pub kind_keyword: Option<ReturnKindKeyword>,
    /// Empty for anonymous `return : Type [= expr];` (validation `10c`, `10d`).
    pub name: Option<DeclarationName>,
    pub short_name: Option<DeclarationName>,
    /// `None` for the untyped named forms `return result [1..1];` / `return sampling = ...;`
    /// (Domain Libraries `SampledFunctions.sysml`).
    pub type_name: Option<QualifiedReferenceId>,
    /// True for `return :>> name : Type = …` (validation `10b`).
    pub is_redefine: bool,
    /// True when the type is introduced with `:>` rather than `:` (validation `10b` rollups).
    pub is_subsetting: bool,
    /// Multiplicity clause after the type, e.g. `return : Real[1] = x;` (Kernel Function
    /// Library). Previously unparseable.
    pub multiplicity: Option<Node<Multiplicity>>,
    /// `MultiplicityPart`'s `isOrdered`/`isUnique` keyword slots, each carrying the authored
    /// spelling and its exact span. See [`MultiplicityModifiers`](crate::ast::MultiplicityModifiers).
    pub multiplicity_modifiers: crate::ast::MultiplicityModifiers,
    /// Trailing redefinition targets; repeated `redefines` clauses merge their targets
    /// (`return resultValues : Anything [*] nonunique redefines result redefines values;`,
    /// Kernel Semantic Library `FeatureReferencingPerformances.kerml`).
    pub redefines: Option<Node<crate::ast::SubsettingRelationship>>,
    /// The subsetting that accompanies a typing, in either order: `return y : Real :> base = 2 *
    /// x;` and `return y :> base : Real = 2 * x;`. A lone `return y :> base` is not this: it keeps
    /// `is_subsetting` and carries its target in `type_name`.
    pub subsets: Option<Node<crate::ast::SubsettingRelationship>>,
    /// Value clause: `= expr` or `default (=|:=)? expr` (`return : Real default
    /// NumericalFunctions::sum0(collection, 0.0);`, Kernel Function Library
    /// `RealFunctions.kerml`).
    pub value: Option<Node<crate::ast::FeatureValue>>,
    /// Result body: `;` (`CalcDefBody::Semicolon`) or `{ ... }` following the calc-body member
    /// grammar (`return positionVector : Position3dVector[1] { attribute :>> mRef = ...; }`,
    /// Domain Libraries `SpatialItems.sysml`).
    pub body: CalcDefBody,
}

// ---------------------------------------------------------------------------
// Views and Viewpoints (SysML v2 Clause 8.2.2.26)
// ---------------------------------------------------------------------------

/// The kind keyword after `return` on a [`ReturnDecl`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ReturnKindKeyword {
    /// `attribute`.
    Attribute,
    /// `feature`.
    Feature,
}

impl ReturnKindKeyword {
    /// The authored keyword spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Attribute => "attribute",
            Self::Feature => "feature",
        }
    }
}

/// View definition: `view def` Identification ViewDefinitionBody.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ViewDef {
    pub identification: Identification,
    /// `BasicDefinitionPrefix = isAbstract ?= 'abstract' | isVariation ?= 'variation'`
    /// (SysML BNF 219; Pilot `SysML.xtext` 490) -- one slot, two alternatives, carrying the
    /// authored keyword's exact span. `ViewDefinition` (SysML BNF 1580) reaches it through
    /// `OccurrenceDefinitionPrefix` (SysML BNF 541).
    pub definition_prefix: Option<Node<DefinitionPrefix>>,
    /// `OccurrenceDefinitionPrefix = BasicDefinitionPrefix? ( isIndividual ?= 'individual' ... )?`
    /// (SysML BNF 541; Pilot `SysML.xtext` 804): `individual` is legal on every definition kind
    /// that reaches this prefix, carried the same way as [`super::ActionDef::is_individual`].
    pub is_individual: bool,
    pub specializes: Option<Node<TypingRelationship>>,
    pub body: ViewDefBody,
    pub membership: Membership,
}

pub type ViewDefBody = Body<ViewDefBodyElement>;

// A `RefDecl` carries a typing, several relationship nodes and a body, making it inherently
// larger than the `Doc`/`Error` variants beside it. Boxing just this one variant in just this one
// enum would be inconsistent with the other body-element enums sharing the same
// `RefDecl(Node<RefDecl>)` shape crate-wide -- see `RequirementDefBodyElement`.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ViewDefBodyElement {
    SourceSuccession(ViewSourceSuccession),
    SharedDefinitionBodyItem(ViewDefinitionBodyMember),
    VariantUsage(Box<Node<crate::ast::VariantUsage>>),
    /// AttributeUsage admitted through DefinitionBodyItem (SysML 8.2.2.26).
    AttributeUsage(Node<crate::ast::AttributeUsage>),
    PartUsage(Box<Node<crate::ast::PartUsage>>),
    ItemUsage(Node<crate::ast::ItemUsage>),
    DefaultReferenceUsage(Box<Node<crate::ast::DefaultReferenceUsage>>),
    ExtendedDefinition(Box<Node<crate::ast::ExtendedDefinition>>),
    ExtendedUsage(Box<Node<crate::ast::ExtendedUsage>>),

    /// A spec-valid member of this body that the parser does not model yet, retained with
    /// its authored span and a diagnostic.
    Unsupported(Node<crate::ast::UnsupportedGrammarNode>),
    Error(Node<ParseErrorNode>),
    /// The complete `AnnotatingElement` production; see [`crate::ast::AnnotatingMember`].
    Annotating(AnnotatingMember),
    /// `#Tag` metadata reference: `PrefixMetadataMember` prefixing the next member, or the
    /// `ExtendedUsage` member spelling `#Tag;` / `#Tag { ... }`. This scope reaches both --
    /// every member may carry a prefix, and `ExtendedUsage` is a `NonOccurrenceUsageElement` --
    /// but modelled neither, so a `#` member was reported unsupported here.
    MetadataKeywordUsage(Node<MetadataKeywordUsage>),
    /// `AliasMember`, admitted through `ViewDefinitionBodyItem -> DefinitionBodyItem`.
    AliasDef(Node<crate::ast::AliasDef>),
    Filter(Node<FilterMember>),
    ViewRendering(Node<ViewRenderingUsage>),
    /// Ordinary `RenderingUsage`, distinct from the view-specific `render` spelling above.
    /// `ViewDefinitionBodyItem -> DefinitionBodyItem -> StructureUsageElement` admits it.
    RenderingUsage(Node<RenderingUsage>),
    /// `ref`-prefixed feature declaration, e.g. `ref viewpoint :>> self : ViewpointCheck;` and
    /// `abstract ref rendering subrenderings : Rendering[0..*] :> renderings;` (Systems Library
    /// `Views.sysml`). This scope accepted no `ref` member at all.
    RefDecl(Node<crate::ast::RefDecl>),
    /// Nested viewpoint usage, e.g. `viewpoint viewpointSatisfactions : ViewpointCheck[0..*] :>
    /// ...;` (Systems Library `Views.sysml`). Parsed by the same `viewpoint_usage` that package
    /// and part bodies already dispatch.
    ViewpointUsage(Node<ViewpointUsage>),
    /// Nested view usage -- a subview: `view introduction;`, `view subviews : View[0..*];`,
    /// `view :>> introduction { ... }`. `ViewDefinitionBodyItem -> DefinitionBodyItem -> ... ->
    /// StructureUsageElement -> ViewUsage`; parsed by the same `view_usage` package and part
    /// bodies dispatch (#146).
    ViewUsage(Node<ViewUsage>),
    /// `satisfy requirement X by Y;`, e.g. `satisfy requirement viewpointConformance by
    /// this;` (`Views.sysml`). The same `SatisfyRequirementUsage` node part bodies already accept.
    Satisfy(Box<Node<crate::ast::SatisfyRequirementUsage>>),
}

/// A SysML member shared by package namespaces and view definition bodies. The enclosing
/// view owns its specialized members and recovery, so only the remaining shared alternatives
/// can be wrapped here.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ViewDefinitionBodyMember {
    pub(crate) member: Box<Node<crate::ast::PackageBodyElement>>,
}

impl ViewDefinitionBodyMember {
    pub fn member(&self) -> &Node<crate::ast::PackageBodyElement> {
        &self.member
    }

    pub(crate) fn from_namespace_member(
        member: Box<Node<crate::ast::PackageBodyElement>>,
    ) -> Option<Self> {
        match view_member_membership(&member.value) {
            ViewMemberMembership::SharedOccurrenceUsage
            | ViewMemberMembership::SharedDefinitionOrNonOccurrenceUsage => Some(Self { member }),
            ViewMemberMembership::DirectOccurrenceUsage
            | ViewMemberMembership::DirectDefinitionOrNonOccurrenceUsage
            | ViewMemberMembership::OutsideScope => None,
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ViewDefinitionBodyMember {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let member =
            <Box<Node<crate::ast::PackageBodyElement>> as serde::Deserialize>::deserialize(
                deserializer,
            )?;
        Self::from_namespace_member(member).ok_or_else(|| {
            serde::de::Error::custom("member is not a shared view definition-body alternative")
        })
    }
}

/// A source succession followed by the occurrence usage it introduces in a view body.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ViewSourceSuccession {
    pub then_span: crate::ast::Span,
    pub source_multiplicity: Option<Node<crate::ast::Multiplicity>>,
    pub(crate) usage: Box<Node<crate::ast::PackageBodyElement>>,
}

impl ViewSourceSuccession {
    pub fn usage(&self) -> &Node<crate::ast::PackageBodyElement> {
        &self.usage
    }

    pub(crate) fn new(
        then_span: crate::ast::Span,
        source_multiplicity: Option<Node<crate::ast::Multiplicity>>,
        usage: Box<Node<crate::ast::PackageBodyElement>>,
    ) -> Option<Self> {
        if !is_view_occurrence_usage(&usage.value) {
            return None;
        }
        Some(Self {
            then_span,
            source_multiplicity,
            usage,
        })
    }
}

pub(crate) fn is_view_occurrence_usage(member: &crate::ast::PackageBodyElement) -> bool {
    match view_member_membership(member) {
        ViewMemberMembership::SharedOccurrenceUsage
        | ViewMemberMembership::DirectOccurrenceUsage => true,
        ViewMemberMembership::SharedDefinitionOrNonOccurrenceUsage
        | ViewMemberMembership::DirectDefinitionOrNonOccurrenceUsage
        | ViewMemberMembership::OutsideScope => false,
    }
}

enum ViewMemberMembership {
    SharedOccurrenceUsage,
    SharedDefinitionOrNonOccurrenceUsage,
    DirectOccurrenceUsage,
    DirectDefinitionOrNonOccurrenceUsage,
    OutsideScope,
}

fn view_member_membership(member: &crate::ast::PackageBodyElement) -> ViewMemberMembership {
    use crate::ast::PackageBodyElement::*;
    match member {
        ActionUsage(_)
        | RequirementUsage(_)
        | StateUsage(_)
        | ConstraintUsage(_)
        | CalcUsage(_)
        | OccurrenceUsage(_)
        | AllocationUsage(_)
        | FlowUsage(_)
        | ConcernUsage(_)
        | CaseUsage(_)
        | AnalysisCaseUsage(_)
        | VerificationCaseUsage(_)
        | UseCaseUsage(_)
        | PortUsage(_)
        | ConnectionUsage(_)
        | InterfaceUsage(_)
        | Connect(_)
        | AssertConstraint(_)
        | PerformUsage(_)
        | ExhibitState(_)
        | IncludeUseCase(_) => ViewMemberMembership::SharedOccurrenceUsage,
        Package(_)
        | LibraryPackage(_)
        | Import(_)
        | PartDef(_)
        | PortDef(_)
        | InterfaceDef(_)
        | AttributeDef(_)
        | ActionDef(_)
        | RequirementDef(_)
        | UseCaseDef(_)
        | StateDef(_)
        | ItemDef(_)
        | IndividualDef(_)
        | ConstraintDef(_)
        | CalcDef(_)
        | ViewDef(_)
        | ViewpointDef(_)
        | RenderingDef(_)
        | ConnectionDef(_)
        | MetadataDef(_)
        | MetadataUsage(_)
        | EnumDef(_)
        | OccurrenceDef(_)
        | Dependency(_)
        | AllocationDef(_)
        | FlowDef(_)
        | CaseDef(_)
        | AnalysisCaseDef(_)
        | VerificationCaseDef(_)
        | EnumerationUsage(_)
        | BindingConnectorUsage(_)
        | Succession(_) => ViewMemberMembership::SharedDefinitionOrNonOccurrenceUsage,
        PartUsage(_) | Satisfy(_) | ViewUsage(_) | ViewpointUsage(_) | RenderingUsage(_)
        | ItemUsage(_) => ViewMemberMembership::DirectOccurrenceUsage,
        Annotating(_)
        | AliasDef(_)
        | AttributeUsage(_)
        | Ref(_)
        | MetadataKeywordUsage(_)
        | DefaultReferenceUsage(_)
        | ExtendedDefinition(_)
        | ExtendedUsage(_) => ViewMemberMembership::DirectDefinitionOrNonOccurrenceUsage,
        Error(_)
        | Unsupported(_)
        | Filter(_)
        | Actor(_)
        | Expose(_)
        | KermlClassifier(_)
        | KermlInvariant(_)
        | KermlSuccession(_)
        | KermlConnector(_)
        | KermlRelationship(_)
        | KermlFeature(_)
        | KermlBareDeclaration(_) => ViewMemberMembership::OutsideScope,
    }
}

/// View rendering usage owned by a `ViewRenderingMembership`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ViewRenderingUsage {
    pub form: ViewRenderingForm,
    /// Every authored typing target in source order (`Typings`, SysML 8.2.2.6.5).
    pub typing: Option<Node<crate::ast::TypingRelationship>>,
    pub multiplicity: Option<Node<Multiplicity>>,
    pub multiplicity_modifiers: crate::ast::MultiplicityModifiers,
    pub subsets: Option<Node<SubsettingRelationship>>,
    pub redefines: Option<Node<SubsettingRelationship>>,
    pub body: RenderingUsageBody,
    pub membership: Membership,
}

/// The two grammar alternatives following `render` have different semantics: the short form
/// references an existing rendering, while `render rendering` declares one in the view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ViewRenderingForm {
    Reference(QualifiedReferenceId),
    Inline(DeclarationName),
}

/// Body of a `render`/`rendering` usage: `;` or `{` RenderingUsageBodyElement* `}`. Per BNF
/// Clause 8.2.2.26.1 (`ViewRenderingUsage : RenderingUsage = ownedRelationship +=
/// OwnedReferenceSubsetting FeatureSpecializationPart? UsageBody | ...`), the body is a generic
/// `UsageBody` -- most notably it can own a redefined `columnView` feature of `asElementTable`
/// (`view :>> columnView[N] { render ...; }`, confirmed against real usage in
/// `sysml-v2-release/sysml/src/training/42. Views/Views Example.sysml` and
/// `.../validation/11-View and Viewpoint/11a-View-Viewpoint.sysml`) -- not just a `;`/opaque
/// `{...}` the way the previous `ConnectBody` field type treated it.
pub type RenderingUsageBody = Body<RenderingUsageBodyElement>;

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[allow(clippy::large_enum_variant)]
pub enum RenderingUsageBodyElement {
    /// `Dependency`, a `DefinitionElement` reached through this body's `DefinitionMember`.
    Dependency(Node<crate::ast::Dependency>),
    ExtendedDefinition(Box<Node<crate::ast::ExtendedDefinition>>),
    ExtendedUsage(Box<Node<crate::ast::ExtendedUsage>>),

    Error(Node<ParseErrorNode>),
    /// The complete `AnnotatingElement` production; see [`crate::ast::AnnotatingMember`].
    Annotating(AnnotatingMember),
    /// Nested `view` usage member, e.g. a `columnView` redefinition (`view :>> columnView[1] {
    /// render asTextualNotation; }`).
    ViewUsage(Box<Node<ViewUsage>>),
    /// Nested `rendering` usage member, e.g. the anonymous `rendering :>> subrenderings[0..*] =
    /// columnView.viewRendering;` inside `asElementTable` (Systems Library `Views.sysml`).
    Rendering(Box<Node<RenderingUsage>>),
}

/// Viewpoint definition: `viewpoint def` Identification RequirementBody.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ViewpointDef {
    pub identification: Identification,
    /// `BasicDefinitionPrefix = isAbstract ?= 'abstract' | isVariation ?= 'variation'`
    /// (SysML BNF 219; Pilot `SysML.xtext` 490) -- one slot, two alternatives, carrying the
    /// authored keyword's exact span. `ViewpointDefinition` (SysML BNF 1632) reaches it through
    /// `OccurrenceDefinitionPrefix` (SysML BNF 541).
    pub definition_prefix: Option<Node<DefinitionPrefix>>,
    /// `OccurrenceDefinitionPrefix = BasicDefinitionPrefix? ( isIndividual ?= 'individual' ... )?`
    /// (SysML BNF 541; Pilot `SysML.xtext` 804): `individual` is legal on every definition kind
    /// that reaches this prefix, carried the same way as [`super::ActionDef::is_individual`].
    pub is_individual: bool,
    pub specializes: Option<Node<TypingRelationship>>,
    pub body: RequirementDefBody,
    pub membership: Membership,
}

/// Rendering definition: `rendering def` Definition.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RenderingDef {
    pub identification: Identification,
    /// `BasicDefinitionPrefix = isAbstract ?= 'abstract' | isVariation ?= 'variation'`
    /// (SysML BNF 219; Pilot `SysML.xtext` 490) -- one slot, two alternatives, carrying the
    /// authored keyword's exact span. `RenderingDefinition` (SysML BNF 1642) reaches it through
    /// `OccurrenceDefinitionPrefix` (SysML BNF 541).
    pub definition_prefix: Option<Node<DefinitionPrefix>>,
    /// `OccurrenceDefinitionPrefix = BasicDefinitionPrefix? ( isIndividual ?= 'individual' ... )?`
    /// (SysML BNF 541; Pilot `SysML.xtext` 804): `individual` is legal on every definition kind
    /// that reaches this prefix, carried the same way as [`super::ActionDef::is_individual`].
    pub is_individual: bool,
    pub specializes: Option<Node<TypingRelationship>>,
    pub body: RenderingDefBody,
    pub membership: Membership,
}

pub type RenderingDefBody = Body<RenderingDefBodyElement>;

// A `RefDecl` carries a typing, several relationship nodes and a body, making it inherently
// larger than the `Doc`/`Error` variants beside it. Boxing just this one variant in just this one
// enum would be inconsistent with the other body-element enums sharing the same
// `RefDecl(Node<RefDecl>)` shape crate-wide -- see `RequirementDefBodyElement`.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RenderingDefBodyElement {
    /// `Dependency`, a `DefinitionElement` reached through this body's `DefinitionMember`.
    Dependency(Node<crate::ast::Dependency>),
    ExtendedDefinition(Box<Node<crate::ast::ExtendedDefinition>>),
    ExtendedUsage(Box<Node<crate::ast::ExtendedUsage>>),

    /// A spec-valid member of this body that the parser does not model yet, retained with
    /// its authored span and a diagnostic.
    Unsupported(Node<crate::ast::UnsupportedGrammarNode>),
    Error(Node<ParseErrorNode>),
    /// The complete `AnnotatingElement` production; see [`crate::ast::AnnotatingMember`].
    Annotating(AnnotatingMember),
    Filter(Node<FilterMember>),
    ViewRendering(Node<ViewRenderingUsage>),
    /// `ref`-prefixed feature declaration, e.g. `ref rendering :>> self : Rendering;` and
    /// `abstract ref rendering subrenderings : Rendering[0..*] :> renderings { ... }` (Systems
    /// Library `Views.sysml`).
    RefDecl(Node<crate::ast::RefDecl>),
}

/// View usage (SysML BNF `ViewUsage = OccurrenceUsagePrefix 'view' UsageDeclaration? ValuePart?
/// ViewBody`).
///
/// `UsageDeclaration = Identification FeatureSpecializationPart?` is optional as a whole, and its
/// `Identification` may be empty, so `view;`, `view : V;` and `view :>> columnView[1] { ... }` are
/// all legal; `name` is `None` for them, matching `PartUsage::name`. Every clause of
/// `FeatureSpecializationPart` the grammar admits for a usage -- `Typings`, `Subsettings`,
/// `References`, `Crosses`, `Redefinitions`, and the multiplicity -- is retained, each as the one
/// relationship node carrying all of its authored targets (#148).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ViewUsage {
    /// The complete `OccurrenceUsagePrefix` (`abstract`, `variation`, `derived`, `constant`, a
    /// direction, `ref`, `individual`, a portion kind, and `#Tag` extension keywords), the same
    /// shared component `PartUsage` carries.
    pub prefix: crate::ast::OccurrenceUsagePrefix,
    pub name: Option<DeclarationName>,
    pub short_name: Option<DeclarationName>,
    /// The complete `Typings` clause: its spelling, conjugation, and every comma-separated target.
    pub typing: Option<Node<TypingRelationship>>,
    /// Subsets targets, e.g. `baseView` in `view v :> baseView { ... }`.
    pub subsets: Option<Node<SubsettingRelationship>>,
    /// `References` targets (`::>` / `references`).
    pub references: Vec<Node<crate::ast::SingleTargetSubsetting>>,
    /// `Crosses` targets (`=>` / `crosses`).
    pub crosses: Vec<Node<crate::ast::SingleTargetSubsetting>>,
    /// Redefines targets, e.g. `columnView` in `view :>> columnView[1] { ... }`.
    pub redefines: Option<Node<SubsettingRelationship>>,
    /// Multiplicity, written before or after the specializations, e.g. `[0..*]` in `view
    /// columnView[0..*] ordered { ... }` (Systems Library `Views.sysml`).
    pub multiplicity: Option<Node<Multiplicity>>,
    /// `MultiplicityPart`'s `isOrdered`/`isUnique` keyword slots, each carrying the authored
    /// spelling and its exact span. See [`MultiplicityModifiers`](crate::ast::MultiplicityModifiers).
    pub multiplicity_modifiers: crate::ast::MultiplicityModifiers,
    /// `ValuePart`: `= expr`, `:= expr`, or a `default` value.
    pub value: Option<Node<FeatureValue>>,
    pub body: ViewBody,
    pub membership: Membership,
}

pub type ViewBody = Body<ViewBodyElement>;

// A `RefDecl` carries a typing, several relationship nodes and a body, making it inherently
// larger than the `Doc`/`Error` variants beside it. Boxing just this one variant in just this one
// enum would be inconsistent with the other body-element enums sharing the same
// `RefDecl(Node<RefDecl>)` shape crate-wide -- see `RequirementDefBodyElement`.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ViewBodyElement {
    SourceSuccession(ViewSourceSuccession),
    SharedDefinitionBodyItem(ViewDefinitionBodyMember),
    VariantUsage(Box<Node<crate::ast::VariantUsage>>),
    ViewpointUsage(Node<ViewpointUsage>),
    /// AttributeUsage admitted through DefinitionBodyItem (SysML 8.2.2.26).
    AttributeUsage(Node<crate::ast::AttributeUsage>),
    PartUsage(Box<Node<crate::ast::PartUsage>>),
    ItemUsage(Node<crate::ast::ItemUsage>),
    DefaultReferenceUsage(Box<Node<crate::ast::DefaultReferenceUsage>>),
    ExtendedDefinition(Box<Node<crate::ast::ExtendedDefinition>>),
    ExtendedUsage(Box<Node<crate::ast::ExtendedUsage>>),

    Error(Node<ParseErrorNode>),
    /// The complete `AnnotatingElement` production; see [`crate::ast::AnnotatingMember`].
    Annotating(AnnotatingMember),
    /// `AliasMember`, admitted through `ViewBodyItem -> DefinitionBodyItem`.
    AliasDef(Node<crate::ast::AliasDef>),
    Filter(Node<FilterMember>),
    ViewRendering(Node<ViewRenderingUsage>),
    /// Ordinary `RenderingUsage`, distinct from the view-specific `render` spelling above.
    /// `ViewBodyItem -> DefinitionBodyItem -> StructureUsageElement` admits it.
    RenderingUsage(Node<RenderingUsage>),
    Expose(Node<ExposeMember>),
    /// Nested view usage -- a subview, in authored order among its siblings. `ViewBodyItem ->
    /// DefinitionBodyItem -> ... -> StructureUsageElement -> ViewUsage`; the same `view_usage`
    /// every other body scope dispatches, so every header form it accepts (named, typed, the
    /// anonymous `view :>> x` redefinition) is accepted here too (#146).
    ViewUsage(Node<ViewUsage>),
    /// `SatisfyRequirementUsage` in a view usage body.
    ///
    /// `ViewBodyItem → DefinitionBodyItem → … → BehaviorUsageElement →
    /// SatisfyRequirementUsage`: there is one satisfy production, and a view body reaches it the
    /// same way every other definition or usage body does. This scope used to own a separate
    /// `SatisfyViewMember` node carrying a bare viewpoint reference and a `RelationshipBody`,
    /// which could represent neither the `assert`/`not` prefixes, the `by` clause, the inline
    /// `requirement` declaration, nor a `RequirementBody` member.
    Satisfy(Box<Node<crate::ast::SatisfyRequirementUsage>>),
    /// `ref`-prefixed feature declaration, e.g. `abstract ref rendering :>> viewRendering[0..1];`
    /// inside `view columnView[0..*] ordered { ... }` (Systems Library `Views.sysml`).
    RefDecl(Node<crate::ast::RefDecl>),
}

/// Expose in view body: `expose` (MembershipImport | NamespaceImport) RelationshipBody.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ExposeMember {
    pub target: ImportTarget,
    /// `Expose = 'expose' ( MembershipExpose | NamespaceExpose ) RelationshipBody`. The brace
    /// form used to be skipped wholesale, so its members and both delimiters were discarded.
    pub body: crate::ast::Body<crate::ast::RelationshipBodyElement>,
}

/// Viewpoint usage: `viewpoint` ConstraintUsageDeclaration RequirementBody.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ViewpointUsage {
    pub name: Option<DeclarationName>,
    /// Short name from `< ... >` when present (`Identification`, BNF §8.2.2.2).
    pub short_name: Option<DeclarationName>,
    /// Every authored typing target in source order (`Typings`, SysML 8.2.2.6.5).
    pub typing: Option<Node<crate::ast::TypingRelationship>>,
    /// `:>` subsets clause (spec42 gap 25), mirroring [`ViewUsage::subsets`]. Previously parsed
    /// by the shared usage header and discarded.
    pub subsets: Option<Node<SubsettingRelationship>>,
    /// `:>>` redefines clause, mirroring [`ViewUsage::redefines`].
    pub redefines: Option<Node<SubsettingRelationship>>,
    pub body: RequirementDefBody,
    pub membership: Membership,
}

/// Rendering usage: `rendering` Usage.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RenderingUsage {
    /// Leading `abstract` keyword (BNF `RefPrefix`). Previously parsed and discarded.
    pub is_abstract: bool,
    /// Declared name. `None` for the anonymous redefinition form (`rendering :>>
    /// subrenderings[0..*] = columnView.viewRendering;`, Systems Library `Views.sysml`).
    pub name: Option<DeclarationName>,
    /// Short name from `< ... >` when present (`Identification`, BNF §8.2.2.2).
    pub short_name: Option<DeclarationName>,
    pub type_name: Option<QualifiedReferenceId>,
    /// Multiplicity clause (BNF `MultiplicityPart`), e.g. `asTreeDiagram :
    /// GraphicalRendering[1]` (Systems Library `Views.sysml`). Previously parsed and discarded
    /// inside the shared usage header.
    pub multiplicity: Option<Node<Multiplicity>>,
    /// `MultiplicityPart`'s `isOrdered`/`isUnique` keyword slots, each carrying the authored
    /// spelling and its exact span. See [`MultiplicityModifiers`](crate::ast::MultiplicityModifiers).
    pub multiplicity_modifiers: crate::ast::MultiplicityModifiers,
    /// `:>` subsets clause, e.g. `: GraphicalRendering[1] :> renderings`. Previously parsed and
    /// discarded.
    pub subsets: Option<Node<SubsettingRelationship>>,
    /// `:>>` redefinition clause, e.g. the anonymous `rendering :>> subrenderings[0..*] = ...`
    /// (Systems Library `Views.sysml`).
    pub redefines: Option<Node<SubsettingRelationship>>,
    /// Authored reference subsetting.
    pub references: Vec<Node<crate::ast::SingleTargetSubsetting>>,
    /// Optional value clause (BNF `ValuePart`), e.g. `= columnView.viewRendering`.
    pub value: Option<Node<FeatureValue>>,
    pub body: RenderingUsageBody,
    pub membership: Membership,
}

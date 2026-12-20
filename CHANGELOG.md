# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.63.1] - 2026-12-20

This patch release updates the serialized AST from version **310 to 311**. It accepts a form that
`part` and `action` usages already allowed, and changes nothing else. Reparse cached documents.

### Fixed

- Accept a state usage without a name whose specialization stands in for it (`state :>> logic { … }`, `state redefines logic`, `state :> logic;`), as `part` and `action` usages already do, instead of recovering it as malformed (elan8/spec42#619). The emitter no longer writes a double space before such a clause.
- `PARSE_AST_VERSION` is now 311, because source that was recovered now parses to a typed `StateUsage`.

## [0.63.0] - 2026-12-19

This release updates the serialized AST from version **305 to 310** and moves the grammar pin
from the `2026-04` to the `2026-05` SysML v2 release. Schemas 306 to 309 were intermediate
development versions; 310 is the released schema to target. It adds the `@` and `@@`
classification tests, gives control nodes a full usage declaration, accepts `dependency` members
in many more bodies, and accepts requirement, concern and `satisfy` members in `occurrence def`
and `item def` bodies. Several of these change the AST, and `new` becomes a reserved SysML word.
See the [migration guide](docs/MIGRATION_0_63.md) before updating consumers or reusing cached
documents.

### Added

- Parse, emit and project the infix classification test `x @ T` and the metaclassification test
  `x @@ M`, with KerML operator precedence, in expressions, constraint bodies and
  `select`/`forAll` operands. Deserialization checks the operator text and operand order.
- Accept `requirement` and `concern` usages in `occurrence def` bodies, and `requirement`,
  `concern` and `satisfy` members in the body shared by `item def`, `attribute def` and KerML
  classifiers (elan8/spec42#626).
- Accept `dependency` members in part and reference usage, item, port, attribute, occurrence,
  connection, interface, allocation, flow, state, calculation, constraint, case, analysis,
  verification, use case, rendering and metadata bodies, in the bodies of result declarations,
  enumeration usages, individual definitions and default reference usages, and in KerML type
  bodies.
- Accept a short name, multiplicity and the supported `FeatureSpecializationPart` subset on
  `merge`, `decide`, `join` and `fork`.

### Changed

- **Breaking:** the grammar pin is the SysML v2 `2026-05` release. `new` is a reserved SysML
  keyword: an unquoted `new` declaration or short name reports a reserved-name diagnostic, and
  `#new` and `#Q::new` no longer form a metadata prefix. A constructor expression `new T()` and
  a quoted `'new'` name are unaffected.
- **Breaking:** `Expression::Classification` is removed. An operand-less `@M` is
  `Expression::TypeCheck { kind: TypeCheckKind::At, operand: None, .. }` and `x @ T` is the same
  node with an operand. `TypeCheckKind` gains `At`, `Expression` gains
  `MetaClassification { operand, metaclass }`, and `is_classification()` and `is_type_check()`
  both match every `@` form.
- **Breaking:** `MergeStmt`, `DecisionStmt`, `JoinStmt` and `ForkStmt` carry
  `declaration: Option<Node<UsageDeclaration>>`; `ControlNodeDeclaration` is removed. Control
  node names no longer create reference-arena entries.
- **Breaking:** `UseCaseDefBodyElement`, `PartUsageBodyElement`, `AttributeBodyElement`,
  `PortDefBodyElement`, `PortBodyElement`, `InterfaceDefBodyElement`,
  `InterfaceUsageBodyElement`, `ConnectionDefBodyElement`, `OccurrenceBodyElement`,
  `StateDefBodyElement`, `ConstraintDefBodyElement`, `CalcDefBodyElement`,
  `RenderingDefBodyElement` and `RenderingUsageBodyElement` gain a `Dependency` variant.
- **Breaking:** `OccurrenceBodyElement` gains `RequirementUsage` and `ConcernUsage`, and
  `AttributeBodyElement` gains `RequirementUsage`, `ConcernUsage` and `Satisfy`.
- SysML `@` forms that Pilot rejects are recovered as malformed: `[@part]`, `@Pkg::part`, `@A.b`,
  `@A()`, `Pkg::part @ A`, `n1 + @A` and `not @T`. Quote the name (`[@'part']`) or parenthesize
  (`not (@T)`, `(@A).b`).
- SysML relationship bodies reject KerML-only `feature` members, and dependency client and
  supplier lists reject unquoted reserved keywords. Control nodes reject qualified names such as
  `decide A::d;`, malformed multiplicity bounds and repeated specialization clauses.
- The semantic snapshot projection shows dependency identification, framed concern multiplicity,
  subsets, redefines and value, and more member bodies. It also drops a stray closing parenthesis
  from the flow, collection-operator-body and guarded-succession projections, so consumers that
  parse the S-expression must read the corrected shape.

### Fixed

- Update `serde_json` to 1.0.157 for RUSTSEC-2026-0650 and two more advisories.

## [0.62.0] - 2026-11-30

This release updates the serialized AST from version **295 to 305**. It completes the
"Accept all valid SysML v2" milestone: the parser now agrees with the independent reference
parser on all 403 files of the pinned release corpus. Reference and cross subsettings take one
target per clause, so comma lists that v0.61.0 accepted are now errors. See the
[migration guide](docs/MIGRATION_0_62.md) before updating consumers or reusing cached documents.

### Fixed

- Parse nested calculation constraints and dotted `require` and `verify` members, so the official
  Annex A vehicle example parses and round-trips.
- Keep an ordinary subsetting beside a reference subsetting on connection ends.
- Keep member visibility on `fork`, `join`, `merge` and `decide` in action, calculation and case
  bodies.
- Accept items, connections, views and other structure usages in state bodies.
- Accept standalone n-ary `connect` statements with their occurrence prefixes, and round-trip both
  connector shapes, including a parenthesized list of two ends.
- Accept nested packages and library packages in action, occurrence, state, requirement and part
  usage bodies.
- Accept anonymous KerML feature subsettings and redefinitions followed by further
  specializations in type bodies.
- Parse and format the KerML connector, binding and succession forms of the pinned release, with
  declared end names and authored operator spelling.
- Accept parts, items, keyword-less redefinitions, shared definitions and usages, variants,
  imports and source successions in view definitions and usages.
- Show comments and textual representations in the semantic projection of typed aliases and
  KerML relationship bodies.
- Reject comma lists after `references`/`::>` and `crosses`/`=>`, and keep repeated clauses as
  separate relationships so semantic validation can apply the at-most-one rule (#236).

### Changed

- **Breaking:** `references` and `crosses` fields are `Vec<Node<SingleTargetSubsetting>>`, one
  entry per authored clause.
- **Breaking:** connection usages and `connect` statements expose their ends as `ConnectorPart`
  (`Binary` or `Nary`); `connect` statements gain `prefix` and `membership`.
- **Breaking:** `KermlConnectorMember` uses `identification` and `form: KermlConnectorForm`, and
  `KermlConnectorEnd` has `declared_name` instead of `references`. Successions have an optional
  end pair.
- **Breaking:** control nodes gain `membership`, `EndDecl` gains `subsets`, and several body enums
  gain variants for packages, structure usages, constraint usages and view members.
- Promote three more examples to tracked round trips (88 of 95), and empty the release-corpus
  parser-oracle ratchet.
- Add regression snapshots for typed allocation, enumeration and variability syntax, and for
  keyword-less and directed usage body members.

## [0.61.0] - 2026-11-19

This release updates the serialized AST from version **293 to 295**. Reference subsettings are
retained by nine more usage families, and incomplete bare assertions now report an error. See the
[migration guide](docs/MIGRATION_0_61.md) before updating consumers or reusing cached documents.

### Fixed

- Preserve `::>` / `references` on item, action, state, constraint, allocation and enumeration
  usages through parsing, traversal, semantic projection and formatting.
- Accept and preserve reference subsettings on calculation, interface and rendering usages,
  including anonymous declarations and interface declarations with `connect`.
- Accept explicit reference attribute redefinitions inside part definitions, such as
  `ref attribute :>> quantity = value;`.
- Preserve valid binding members after recovering from an unsupported KerML connector body.
- Report complete state-body member ranges, including prefixed and nested members.
- Reject incomplete bare assertions such as `assert not;`, retaining them as malformed editor
  input while preserving later valid assertions.

### Changed

- `ItemUsage`, `ActionUsage`, `StateUsage`, `ConstraintUsage`, `AllocationUsage`,
  `EnumerationUsage`, `CalcUsage`, `RenderingUsage` and the declaration variants of `InterfaceUsage`
  gain a `references` field. Serialized documents use AST schema 295.
- Add an optional checksum-pinned toolkit grammar audit for the abstract-item and reference-attribute
  regression snapshots. The OMG conformance pin remains unchanged.
- Update the test-only `rustix` lockfile dependency to 1.1.6 to resolve RUSTSEC-2026-0486.

Reference and cross subsettings still accept comma-separated targets and merge repeated clauses.
This pre-existing conformance limitation is tracked in [#236](https://github.com/elan8/sysml-v2-parser/issues/236).

## [0.60.0] - 2026-11-16

This release updates the serialized AST from version **290 to 293**. It accepts four forms the
pinned grammar allows and v0.59.0 rejected; nothing that parsed before is now an error. See the
[migration guide](docs/MIGRATION_0_60.md) before updating consumers or reusing cached documents.

### Added

- View definitions and usages accept attribute members.
- State definitions and usages accept port members. Referential ports in state bodies use the same
  typed syntax and complete spans as ordinary ports.
- A connection usage accepts a multiplicity after its redefinition or subsetting, such as
  `connection :>> lines[3] { ... }`.
- Connection definitions and usages accept action, state, exhibit state, calc, constraint and
  perform members.

### Changed

- `ViewDefBodyElement` and `ViewBodyElement` gain `AttributeUsage`, `StateDefBodyElement` gains
  `PortUsage`, and `ConnectionDefBodyElement` gains `ActionDef`, `ActionUsage`, `StateDef`,
  `StateUsage`, `ExhibitState`, `CalcDef`, `CalcUsage`, `ConstraintDef`, `ConstraintUsage` and
  `Perform`.

## [0.59.0] - 2026-11-01

This release updates the serialized AST from version **284 to 290**. It follows the pinned grammar
more strictly, so some text that used to parse is now an error, and keeps more of a document
while it is being typed. See the [migration guide](docs/MIGRATION_0_59.md) before updating
consumers or reusing cached documents.

### Changed

- A `/* */` comment between the tokens of a declaration is an error. It is a `REGULAR_COMMENT`
  token, so only `//` and `//* */` notes are trivia. At a member position it stays a `Comment`
  member.
- A result expression has no terminator and closes its body. In case, calculation and constraint
  bodies, `1 + 2;` reports `result_expression_semicolon` and an expression before another member is
  malformed.
- `library standard package` is an error; write `standard library package`. Plain `library package`
  stays valid.
- `final name;` and `final state name;` are errors. Neither is in the grammar: declare a state usage
  and transition to `done`.
- A bare `name;` in those bodies is a `DefaultReferenceUsage` rather than an expression.
- `#tag name` with no terminator reports `missing_semicolon`.
- A `;` written directly after a member's closing `}` is reported, as an error or as a warning about
  a likely redundant semicolon. Diagnostic lists can therefore hold non-fatal warnings.
- `emit_sysml` refuses a document with an unterminated body or a bare import;
  `emit_recovered_sysml` still reprints it.
- The formatter writes no `;` after a case result expression, which reparsed as a usage.

### Added

- A body still open at end of input keeps the members written before it, with
  `BodyClose::MissingAtEndOfInput`, instead of turning the whole declaration into one recovery node.
- A bare import stays a typed import with its target and reports `missing_import_visibility` on the
  keyword.
- A nested package or library package keeps its `public`, `private` or `protected` prefix.
- Case bodies accept control nodes, `item` members and structured action nodes, and `include`
  accepts feature chains and a full usage declaration.
- Named assign and terminate action nodes and `then terminate` parse as single nodes.
- `import_alias_clause` explains `import A as B` and suggests an alias membership where the grammar
  accepts one.
- `//` and `//* */` notes may follow a visibility keyword on definitions, aliases and packages.

### Fixed

- Calculation body recovery stops at `attribute` rather than consuming a valid sibling.
- The formatter no longer invents a `}` for an unterminated parameter or KerML relationship body.

## [0.58.0] - 2026-10-17

This release updates the serialized AST from version **260 to 284** and requires **Rust 1.88**.
It removes permissive declaration fallbacks, retains more grammar-owned syntax, and adds a
pinned differential parser oracle. See the [migration guide](docs/MIGRATION_0_58.md) before
updating consumers or reusing cached documents.

### Added

- A pinned differential parser oracle against OpenMBEE sysml-toolkit, with baselines for the
  release corpus and its OpenSysML invalid-model fixtures. Divergences are triaged against the
  pinned grammar; neither parser acts as the normative authority.
- A v0.57.0-to-v0.58.0 migration guide and release checklist. Current documentation now records
  the 56 validation round trips, 85 tracked example round trips and removal of opaque declaration
  fallbacks; historical plans are identified as historical rather than current support claims.

### Changed

- **Retain typed declarations and members across body grammars (#200).** Anonymous `entry/do/exit
  action :>> target;` and valued action declarations preserve their complete `UsageDeclaration`.
  State action alternatives use `StateActionUsage`; the shared perform grammar, emission,
  traversal and semantic projection preserve the declared/reference distinction. A referenced
  action keeps its complete `FeatureSpecializationPart` (`entry ops : A;`, `do ops :> base;`,
  `perform ops [1];`), and accept/send/assign state actions keep their `action` declaration
  (`entry action accept S;`). Breaking AST change: version 284. Action bodies also retain nested part/item/view/rendering/viewpoint
  definitions and case-family usages; calculation bodies admit those usages. Case and state
  bodies retain typed variant membership. State subactions use the canonical action body.
  Item and related usage families retain every typing target, replacing scalar type fields
  with the full `TypingRelationship`; formatting preserves typing operators and conjugation.
  Extended definitions and usages are dispatched in their grammar-permitted owning bodies;
  extension visibility, short names and nested members survive traversal and emission.
  Interface and metadata usage bodies reject disallowed extended usages without splitting them.
  KerML/SysML reserved-name regressions cover their distinct keyword vocabularies.

- **Remove permissive declaration and body-member fallbacks (breaking AST change).**
  Failed grammar now produces source-preserving error recovery. Remove the five opaque
  declaration node kinds, `OpaqueText` and its document accessor; `PARSE_AST_VERSION` is 283.
  Conformance checks count all unstructured nodes through the shared opacity scan.
  Spec-valid forms the fallbacks used to label "unsupported" now have typed parsers instead of
  becoming syntax errors: a KerML feature's `ConjugationPart` (`KermlFeature::conjugates`) and
  feature-chain type-relationship operands; `inv true|false` with a `FeatureDeclaration`, value
  and `;` body (`KermlInvariantMember` gains `is_true`, `specializations`, `multiplicity`,
  `value`; `inv false` is emitted for negation); a package-level KerML `Succession`
  (`PackageBodyElement::KermlSuccession`); an enumeration usage's value
  (`EnumerationUsage::value`); `variation` on verification, use case and state usages
  (`is_variation`); the n-ary `allocate ( ... )` form (`AllocationUsage::nary_ends`); and a KerML
  feature short name (`KermlFeature::short_name`).

- **Action bodies retain typed views and state actions declare semicolon names** (spec42 #285,
  #287). `ActionDefBodyElement` and `ActionUsageBodyElement` gain `ViewUsage`; traversal,
  formatting and serialization retain the complete view. `entry/do/exit action name;` declares
  an action, while the bare-name forms retain references, including names starting with
  `action`. The keyword cannot prefix a qualified reference. Breaking AST change: version 282.

- **SysML definitions reject KerML disjoining headers (spec42#279).** A `disjoint from`
  clause now produces a syntax error and recovery instead of an unsupported-library warning.
  KerML classifier disjoining remains valid.

- **Consumers no longer need a raised `recursion_limit` for AST content.** `Node<T>` implements
  `Send`, `Sync`, `Unpin`, `UnwindSafe` and `RefUnwindSafe` for every AST payload type, so an
  auto-trait proof stops at the first `Node` instead of walking the whole AST type graph (over
  120 types deep, beyond rustc's default limit of 128). This covers documents, retained
  expressions and borrowed views into bodies, and rustdoc's auto-trait synthesis for documented
  types. Each payload's auto traits are asserted structurally in `src/ast/auto_traits.rs`; a
  new AST node type must be listed there, and the document proof fails to compile until it is.
  This replaces the explicit `Send`/`Sync` implementations on `ParsedDocument`. `Node<T>` for a
  non-AST `T` no longer has the auto traits.
- **The opacity report shares the recovery-diagnostic traversal (breaking API change).**
  `opacity_report` is one pass over the AST visitor, the same scan that turns recovered and
  unmodelled nodes into parse diagnostics, replacing a hand-written walk over every body scope
  that ran beside a second visitor pass. A tree is now opaque exactly when parsing found such
  content; across the snapshot, release and oracle corpora this changes no document's
  clean/opaque result, and adds recovery nodes the old walk missed inside KerML connector
  bodies. `OpacityHit::path` and `EmitError::Opaque::path` (tree-path strings such as
  `root[0]/body[1]`) are replaced by the node's source `span`, and the never-produced
  `OpacityKind::RawRhsString` is removed. `opacity_report` is about 3.9x and `emit_sysml` about
  35% faster on the snapshot corpus (`snapshot_emit_corpus` benchmark). An emitter refusal of a
  KerML fallback declaration reports that declaration's own kind instead of always
  `ExtendedLibraryDecl` (#194).
- **Interface bodies retain end-prefixed part usages.** Part usages use the shared declaration
  header and preserve references, crosses and intersects; interface definition and interface
  usage bodies carry them as parts (`InterfaceDefBodyElement::PartUsage` is new) rather than
  misreading `part` as an end name. The shared header accepts a multiplicity and
  `ordered`/`nonunique` after the specializations (`part x : T :> a [1] ordered;`), and
  `part default = 3;` is an anonymous part with a default value, not a reserved name.
- The `result_expression_semicolon` diagnostic is confined to bodies that own a
  `ResultExpressionMember` (calculations, constraints, KerML functions, predicates, `expr` and
  `bool` features, invariants); KerML type bodies such as classifiers no longer report it.
- Recovery diagnostics classify keywords by the document's name language, so in a KerML document
  `feature` or `connector` is an `unexpected_keyword_in_scope` and a SysML-only word such as
  `message` is an `unrecognized_declaration_in_scope`.
- Connector ends written with a multiplicity have the same span in every owner. Semantic
  snapshots project an end's span and multiplicity when either extends it past its target.
- Strict parsing stops at the first root-level failure instead of recovering the rest of the
  document only to discard its diagnostics.
- **Actor usages retain anonymous redefinitions (breaking AST change, `PARSE_AST_VERSION` 280).**
  `ActorUsage::redefines` owns every authored target. Identification is optional, including bare
  actor usages. Redefinitions with values use the same actor node and typed FeatureValue as other
  actor declarations; the overlapping ActorRedefinitionAssignment node is removed. The
  differential oracle selects the source's name language explicitly.

- **Reserved declaration names carry explicit recovery state (breaking AST change,
  `PARSE_AST_VERSION` 279).** Strict and editor parses share exact token diagnostics for unquoted
  reserved names. Quoted names and case-distinct names remain valid. Name-language selection uses
  generated pinned SysML or KerML keyword tables and travels in the serialized document; malformed
  names retain their authored spelling without becoming decoded names. Connector-end spans now
  include their declaration names, and constraint-body `ref` members use the typed action owner.

- Imports require explicit public, private or protected visibility, as specified by both pinned
  grammars. Bare imports become recovery nodes with `missing_import_visibility` on the import
  keyword; source emission retains their statements and valid later siblings. Visibility keywords
  are source-backed tokens, notes may separate import tokens, and serialization validates the
  mandatory prefix. Strict parsing now validates the same parsed document and diagnostics as
  editor parsing, including precise errors on bare root imports.

- **Recovery diagnostics can identify an offending token independently of the retained malformed
  slice (breaking AST change, `PARSE_AST_VERSION` 278).** `ParseErrorNode::diagnostic_span` is
  source-backed and visited by the canonical span validation and normalization boundary.
  Constraint, calculation and KerML function result expressions ending in a semicolon are recovered with the stable
  `result_expression_semicolon` diagnostic on that semicolon; later members remain available.
  Result-expression emission omits semicolons. Explicit return expressions have distinct
  `ReturnExpression` variants and retain their `return` keyword during emission.

- **Succession declaration modifiers survive parsing and emission (breaking AST change,
  `PARSE_AST_VERSION` 277).** `KermlSuccessionMember::multiplicity_modifiers` retains ordering
  and uniqueness keyword slots. Semantic snapshots project the complete succession declaration
  and both ends instead of a marker. Documentation identification, locale and body boundaries
  skip line and block notes while stopping at the member's own regular comment body; snapshots
  also project documentation short names.

- **KerML successions take their whole declaration, and named documentation keeps its body
  (breaking AST change, `PARSE_AST_VERSION` 276).**
  - `SuccessionDeclaration = ( FeatureDeclaration? 'first' )? ...`. Only the ends-only and the
    named `first` forms were parsed; `succession first a then b;` and `succession redefines p :
    L [1] first a then b;` were rejected. `KermlSuccessionMember::specializations` and
    `::first_span` are new. A multiplicity may follow `then` directly (`then[0..1] endShot`)
    (#163).
  - `doc <a> /* text */` lost its text and took the next member's first word as its declared
    name, with no diagnostic. The documentation's `Identification` is now read without
    skipping the member's own body (#164).

- **A constraint usage keeps all its types, and directed and redefinition members keep their
  visibility (breaking AST change, `PARSE_AST_VERSION` 275).**
  - `constraint c : A, B;` kept only `A`, with no diagnostic. `ConstraintUsage::type_name` is
    replaced by `ConstraintUsage::typing: Option<Node<TypingRelationship>>`, the shape `CalcUsage`
    and the other usages have, so every target and the clause's spelling (`:`, `defined by`)
    survive (#174).
  - `private in x : Real;` in a constraint body and `private redefines b = 1;` in constraint
    and calculation bodies were rejected: the nodes had no slot for `MemberPrefix` visibility.
    `InOutDecl::membership` is new, and the keyword-less redefinition binding records its
    visibility on the `AttributeUsage::membership` it already had (#178).

- **Succession members and body expressions from the release corpus (breaking AST change,
  `PARSE_AST_VERSION` 274).** New variants and fields; consumers with exhaustive matches need
  arms (#166, #167).
  - `then accept sig after 10[SI::s];`: `TransitionAccept::NamedTimeTrigger`, a time trigger
    whose payload parameter is named.
  - `then state wait;` and `then message m of M from a to b;`: `StateUsage::then_span` and
    `FlowUsage::then_span`, the `SourceSuccessionMember` slot `PartUsage` already has. `then
    stateful;` stays a reference to a state.
  - `of fuelCommand : FuelCommand = msg.fuelCommand`: `PayloadFeature::value`.
  - `succession first a.start then b.done;` in an interface usage body:
    `InterfaceUsageBodyElement::SuccessionUsage`.
  - `(1..n)->forAll { in i : Natural; private attribute f = frames#(i); f.valid }`:
    `CollectionOperatorBody::members`, the `FunctionBodyPart` items between a body expression's
    parameters and its result. A member is recognised by a leading visibility or `attribute`.

- **Required constraint declarations retain their values and all specializations (breaking AST
  change, `PARSE_AST_VERSION` 273).** `RequireConstraint::specializations` replaces `typing`,
  `subsets` and `redefines` with the ordered `FeatureSpecialization` sequence, retaining references,
  crosses and repeated clauses. `RequireConstraint::value` owns the separate `ValuePart`, including
  `=`, `:=`, `default` and `default :=`; subsetting parsing no longer consumes and drops it.
  Emission, visitors, serde validation and semantic snapshots preserve these facts. Required
  constraints nested in constraint bodies are now projected structurally as well.

- **Body members from the release corpus that their bodies rejected (breaking AST change,
  `PARSE_AST_VERSION` 269).** New variants and fields; consumers with exhaustive matches need
  arms (#165, #168).
  - `actor user = UseSystem::user;`: `ActorUsage::value`.
  - Keyword-less and directed usages in connection definition, occurrence and requirement
    bodies (`:>> info = info1;`, `out :>> fuelEconomy = 35[mph];`, `in massActual :>
    ISQ::mass;`): `DefaultReferenceUsage` on `ConnectionDefBodyElement`,
    `OccurrenceBodyElement` and `RequirementDefBodyElement`.
  - `require constraint c1 :>> c;`, `assume #goal constraint c;` and `require #goal c;`:
    `RequireConstraint::extension_keywords`, `::subsets`, `::redefines`. Extension keywords
    without the `constraint` keyword still select the declared form.
  - `private import X::*;` in a case-family body: `UseCaseDefBodyElement::Import`.
  - `end port p : P;` in a flow definition: `OccurrenceBodyElement::PortUsage`.
  - An interface usage nested in an interface definition or usage body, and `attribute` in an
    interface usage body: `InterfaceDefBodyElement::InterfaceUsage`,
    `InterfaceUsageBodyElement::InterfaceUsage` and `::AttributeUsage`.
  - `port nut :>> nut [5];`: a port's multiplicity may follow its specialization clauses.
  - `.6`: a real literal needs no integer part (KerML `RealValue`).
  - An anonymous keyword-less usage is emitted without the stray space before its first
    clause (`:>> info = info1;`, was ` :>> info = info1;`).

- **Body gates reach five members they used to miss.** No AST type changes.
  - `calc c[2] : C;`: a calculation usage takes its multiplicity before the typing as well as
    after (#181).
  - `individual calc def D;` in a calculation body: the nested-definition gate looks past the
    whole `OccurrenceDefinitionPrefix` (#175).
  - `individual fork f;` and `in fork f;` in calculation and constraint bodies: the action-member
    arm is admitted for a prefixed control node, and a constraint body no longer reads `in fork
    f;` as a parameter named `fork` (#179).
  - `ref :>> x default y;` in action and calculation bodies keeps its value. Only `= expr` was
    read; `default`, `:=` and `default :=` were dropped without a diagnostic, as was the value of
    `ref r :> s = y;` (#173).
  - `#Tag merge m;`, `#Tag interface i ...;` and `#Tag calc c;` stay one member in action, part
    and use case bodies. The `#` metadata arm claimed the tag first and split the member in two
    (#180).

- **An action usage body owns `perform` members, and an action usage carries a value (breaking
  AST change, `PARSE_AST_VERSION` 268).** `ActionUsage` and `ActionDefinition` share one
  `ActionBody`, whose `BehaviorUsageElement` includes `PerformActionUsage`, but only the definition
  body dispatched it: `action g { perform a; }` was recovered as `unexpected keyword perform in
  action body` (spec42 #256). `ActionUsageBodyElement::Perform` is new. `ActionUsageDeclaration =
  UsageDeclaration ValuePart?` was parsed without its `ValuePart`, so `action :>> generate =
  fourCylinder;` failed (#105); `ActionUsage::value` is new. Neighbouring forms from the
  release corpus are fixed with them:
  - `then while ... { }`, `then loop { } until ...;` and `then for n in ... { }` are `ActionNode`
    succession targets, with their `action` prefix (`then action a while ...`): `ThenTarget::While`,
    `::Loop`, `::For` (`StructuredControlTest.sysml`).
  - An occurrence usage body owns `perform` members (`OccurrenceBodyElement::Perform`;
    `timeslice test1 { perform action :>> vehicleMassTest { ... } }`).
  - `perform a redefines b;` is accepted, and the keyword spelling is kept on emission.
  - A keyword-less member led by `:`, `:>` or `:>>` needs no value in an action, calc or
    constraint body, nor in a KerML type body, which shares the rule (`:>> stateSpace :
    CartState;`, `metaclass M { :>> annotatedElement : KerML::Class; }`). A bare identifier still
    does.
  - `action second :> stepB = other;` keeps its value: the subsetting clause no longer takes
    the `= expr` that is the usage's `ValuePart`.
  - A keyword-less reference usage is emitted with its typing and specialization clauses in
    authored order. `:>> elements : Real[3];` was rewritten as ` : Real[3] :>> elements;`.

- **`ref x :> y` in an action body is a subsetting, not a typing (`PARSE_AST_VERSION` 267).**
  `action_ref_decl` kept a legacy branch that read a leading `:>` as `RefDecl::typing`, so
  `protected ref var[0..1] :> seq { ... }` (Systems Library `Actions.sysml`, `ForLoopAction`) was
  a feature *typed by* the feature `seq`. The clause is now `RefDecl::subsets`, as
  `connector::ref_decl` already read it in every other body. The AST types are unchanged.

- **A keyword-less member of a `metadata def` body is a `DefaultReferenceUsage`, not an
  `AttributeUsage` (breaking AST change, `PARSE_AST_VERSION` 266).** `metadata def M { :>
  annotatedElement : SysML::RequirementUsage; }`, `:>> baseType = ...;` and `approved = true;`
  were parsed by a metadata-only `metadata_binding` rule that produced an `AttributeUsage`, the
  node `attribute x;` produces. A consumer could not tell the two apart, and the formatter wrote
  the `attribute` keyword into source that did not have it. A `metadata def` body is a
  `DefinitionBody`, so such a member is the `DefaultReferenceUsage` every other definition body
  already produces (`RefPrefix Usage`, SysML BNF 332--333). `ref :>> annotatedElement : T;` is a
  `RefDecl`; the old rule dropped its `ref`. `metadata_binding` is removed. The same body parser
  serves `#Tag { ... }`, whose members are reference usages as well (`MetadataBodyUsage :
  ReferenceUsage`).

- **`metadata` usages parse `MetadataUsageDeclaration` per the grammar (breaking AST change,
  `PARSE_AST_VERSION` 264).** `metadata Tag about x;` and `metadata Tag { ... }` read the lone name
  as a *declared name* with no typing. Per `( Identification ( ':' | 'typed' 'by' ) )?
  OwnedFeatureTyping`, it is the metadata type, and a name is declared only when `:` or `typed by`
  follows it, the same rule the `@` / `metadata` annotation member already applied.
  `MetadataUsage::type_reference` is now a required `QualifiedReferenceId`, and the emitter writes
  `name : ` only for a declared name.

- **Every `Identification` accepts a short name without a regular name, and `concern`/`case`
  usages are accepted in part bodies (breaking AST change, `PARSE_AST_VERSION` 263; #158, #159).**
  - `UseCaseUsage::name` and `ReturnRef::name` are now `Option<DeclarationName>`, and `ReturnRef`
    gains `short_name`: `use case <'U1'> : UC;`, `use case : UC;` and `return ref <'R'> { }` parse.
  - New `lex::identification_before(follow)` for productions whose next token after
    `Identification` is a keyword. `alias <'A'> for T;`, the anonymous `alias for T;` and
    `message <'M'> of P from a to b;` used to read `for`/`of` as the declared name. A quoted
    `'for'` is still a name, and keyword-spelled names elsewhere (`in item`, `for entry : T`) are
    unaffected.
  - `constraint <'C'> : C;` and the typed anonymous `constraint : C;` parse.
  - `PartDefBodyElement::ConcernUsage`, `PartUsageBodyElement::ConcernUsage` and
    `PartUsageBodyElement::CaseUsage`: `concern` usages in part definition and part usage
    bodies, and `case` usages in part usage bodies, were rejected (#158). Item definition bodies
    still accept only a handful of member kinds; that is a broader gap than `concern`.
  - The part-definition-body emitter writes `case`, `verification` and `use case` usages and the
    occurrence, case, use case and verification definitions; it reported them `Unsupported`
    (#159).
  - `tests/short_name_identification.rs` also derives a short-name-only variant of every case,
    and checks the emitter round trip for all of them (the skip for constructs the emitter could
    not write is gone).
  - The `view_body_rendering_and_alias_recovery` fixture used `alias for AliasTarget;` as its
    malformed alias; that is a valid anonymous alias, so the fixture now uses `alias for ;`.

- Regular names are optional independently of short names in case, analysis, verification,
  concern, viewpoint, enum, allocation, metadata, state and exhibit-state declarations.
  Their parsers consume the existing `Identification` production, and the affected usage AST
  name fields now use `Option<DeclarationName>`. Emitters and semantic snapshots retain
  short-name-only declarations. This updates `PARSE_AST_VERSION` to 262.

- **Short names are accepted wherever SysML's `Identification` allows them (breaking AST change,
  `PARSE_AST_VERSION` 262).** `Identification = ( '<' ShortName '>' )? Name?` is part of every
  `DefinitionDeclaration` and `UsageDeclaration`, but several usage parsers read their name with a
  bare `name`, so `verification <'V1'> v : V;`, `state <'S1'> s;` and the rest fell through to
  recovery (`unsupported_grammar_form`, or an `unexpected keyword` error inside a body) while
  `requirement <'R1'> r;` parsed.
  - The existing `lex::identification` parser (independently optional names) and
    `lex::gap_before_declared_name` (optional name after a short name). The previously failing
    parsers use them instead of reading the name directly.
  - New `short_name: Option<DeclarationName>` on `CaseUsage`, `AnalysisCaseUsage`,
    `VerificationCaseUsage`, `ConcernUsage` (also `concern def`), `StateUsage`, `ExhibitState`,
    `ViewpointUsage`, `RenderingUsage`, `EnumerationUsage`, `AllocationUsage`, `MetadataUsage`,
    `SuccessionUsage`, `BindingConnectorUsage`, `Transition`, `InOutDecl`, `StakeholderMember`,
    `AssertConstraintMember`, and the declared `InterfaceUsage` variants (`TypedConnect`,
    `Declaration`); `succession_short_name` on `FirstStmt` and `binding_short_name` on `Bind`.
  - `dependency <'D1'> d from a to b;` now fills the existing `Dependency::identification`.
  - The emitter writes every short name back; `objective` and `stakeholder` short names, which
    were parsed but dropped, are now retained.
  - The semantic AST projection writes `(short-name …)` next to the declared name for every
    node above whose projection shows its name (85 snapshot files gain `(short-name none)`).
  - `tests/short_name_identification.rs` checks every `Identification`-bearing production (97
    cases across package, definition, state, use case, requirement, connection, action and calc
    bodies): the source without the short name parses cleanly, the source with it parses without
    diagnostics, the AST retains it (via the structural visitor), and it round-trips through the
    emitter.
- **KerML connectors own the full `FeatureSpecializationPart` (breaking AST change,
  `PARSE_AST_VERSION` 265).** `KermlConnectorMember::typing` is replaced by ordered
  `specializations: Vec<FeatureSpecialization>` plus `multiplicity_modifiers`, so
  `connector tern subsets links [1] { end feature e1; ... }`, `connector c :> a redefines b from x
  to y;` and `connector typed by T references r;` parse instead of falling into recovery. The
  multiplicity positions are read by the parser shared with `KermlFeature`. Semantic snapshots now
  project the connector (`kerml-connector`) instead of an opaque marker, and the anonymous typed
  form formats as `connector : T`. `specializes` remains rejected: KerML `FeatureSpecialization`
  has no such spelling.

- **`*` is a `LiteralInfinity` expression, and a multiplicity's lower bound is only the one
  authored (breaking AST change, `PARSE_AST_VERSION` 265).** KerML `LiteralExpression` includes
  `LiteralInfinity`, so `Expression::LiteralInfinity` is now parsed wherever a primary expression
  is written: `feature x = *;` parses instead of falling to the opaque feature fallback.
  `Multiplicity` follows KerML `MultiplicityRange` (`'[' (lowerBound '..')? upperBound ']'`):
  `upper` is a required `Box<Node<Expression>>` (`*` is `LiteralInfinity`), and `lower` is
  `Some` only when `lowerBound '..'` was written. `[3]` used to duplicate its bound into both
  sides, so the emitter rewrote an authored `[1..1]` as `[1]`; both spellings now round-trip.
  The semantic projection writes `(lower none)` and `(infinity)` instead of `unbounded`.

- **Control nodes own `ControlNodePrefix` (breaking AST change, `PARSE_AST_VERSION` 265).**
  `MergeStmt`, `DecisionStmt`, `JoinStmt` and `ForkStmt` gain `prefix: ControlNodePrefix`
  (`RefPrefix`, `individual`, `PortionKind`, `UsageExtensionKeyword*`; `SysML.xtext:1657-1686`),
  so `in fork g;`, `out derived join j;` and `timeslice #Tag fork t;` parse in action bodies and
  as `then` targets instead of being recovered. The semantic projection writes the prefix on
  every control node.

- **`multiplicity` members in KerML type bodies.** `TypeBodyElement` reaches `NonFeatureMember
  -> NonFeatureElement -> Multiplicity` (`KerML.xtext:153-155, 234-239, 754-764`), so
  `classifier Two[1] { multiplicity extra [2]; }` yields a `CalcDefBodyElement::KermlClassifier`
  with keyword `multiplicity` and its bounds -- the node a package body already produces --
  instead of two shredded result expressions. The semantic projection of `kerml-classifier` now
  writes its `(multiplicity …)`.

- **Calculation, constraint and KerML type bodies no longer shred unmodeled members into result
  expressions.** `attribute a : T;` in a `constraint def` body is a
  `ConstraintDefBodyElement::AttributeUsage`, and `protected in c : C;` in a KerML `class` body is
  one directed `KermlFeature` (the direction is looked for past `MemberPrefix`). A member that,
  after its optional visibility, opens with a reserved keyword no arm models and no expression can
  start with is refused by the terminal expression arm and recovered as one node
  (`unexpected_keyword_in_scope`), so `Expression` body elements are exactly authored
  `ResultExpressionMember`s. `calc def K { objective o; }` reported
  `recovered_calc_body_element`; it now reports `unexpected_keyword_in_scope`. A constraint body
  accepts the keyword spelling `redefines partMasses = (…);` of its `:>>` member, which that
  refusal had sent to recovery. `end 'bool' g;` in a type body is recovered as one member rather
  than three silent expressions: a quoted name followed by another name is neither an owned cross
  feature (which needs a following `feature` keyword) nor a `FeatureDeclaration`; the library's
  `end bool constrainedGuard;` and `end y;` are features.

- **Namespace-level `interface X;` and `calc X;` are usages (breaking AST change,
  `PARSE_AST_VERSION` 265).** `InterfaceDefKeyword` and `CalculationDefKeyword` are `interface
  def` and `calc def` (`SysML.xtext:1101-1107, 1938-1945`), but the package-body dispatcher kept
  `def` optional and returned `InterfaceDef`/`CalcDef`, so the usage form was unrepresentable and
  the emitter rewrote `calc ms : MassSum;` as `calc def ms : MassSum;`. `def` is now required in
  every scope (the `def`-optional `calc_def`/`interface_def` parsers are removed), so these are
  `PackageBodyElement::InterfaceUsage`/`CalcUsage`. To carry the Systems Library usage forms
  (`abstract interface interfaces : Interface[0..*] nonunique :> connections { ... }`):
  - every `InterfaceUsage` variant gains `prefix: OccurrenceUsagePrefix`, and `TypedConnect` and
    `Declaration` gain `multiplicity` and `multiplicity_modifiers` (the multiplicity was parsed
    and discarded); the projection writes them.
  - `CalcUsage` gains `multiplicity_modifiers`.
  `connection X;` was already a `ConnectionUsage`.

- **`CalcUsage` carries the full `OccurrenceUsagePrefix` and every authored type (breaking AST
  change, `PARSE_AST_VERSION` 265).** `CalculationUsage = OccurrenceUsagePrefix 'calc' ...`
  (SysML BNF 1388), but `calc_usage` read only `RefPrefix` plus `ref`, so `individual calc c;`,
  `snapshot calc s;` and `#Tag calc c;` were rejected or split, and its single `type_name` kept
  only the first of `calc c : C1, C2;`. Once namespace-level `calc X;` became a usage, both
  regressed from silent misparses (`calc def c : C1;`) to errors.
  - `CalcUsage::prefix: OccurrenceUsagePrefix` replaces `is_abstract`, `direction` and
    `is_reference`; `CalcUsage::typing: Option<Node<TypingRelationship>>` replaces `type_name`.
  - `calc_usage` refuses by lookahead (`kind_keyword_follows`) and parses in a reference
    transaction, like `constraint_usage`. A calculation body gives a prefixed calculation usage
    first refusal, so `#Tag calc c;` is one prefixed usage rather than a metadata member and a
    calculation, and `in calculationParameter` in a KerML type body is no longer read as
    `in calc ulationParameter`.
  - The semantic projection writes calculation usages in calculation and action bodies in full
    instead of a bare `(calc-usage)` marker.

- **Constraint bodies parse action-body members, control nodes included.** `ConstraintDefinition`
  and `ConstraintUsage` end in `CalculationBody`, whose `CalculationBodyItem = ActionBodyItem |
  ReturnParameterMember`, so `constraint def C { fork f; }` is grammatical; only the semantic rule
  `validateControlNodeOwningType` rejects it. New `ConstraintDefBodyElement::ActionMember`,
  dispatched like `CalcDefBodyElement::ActionMember`. `ref` members keep the constraint scope's
  own route, because the action-body `ref` parser drops a `default` feature value.

## [0.57.0] - 2026-09-30

### Changed

- **Preserve the distinction between a `render` reference and an inline `render rendering`
  declaration in `ViewRenderingUsage` (#151).** The short form retains its source-backed
  qualified reference target; the inline `rendering` form retains its declaration name,
  specializations, multiplicity, and body. **`PARSE_AST_VERSION` is now 260.** Prerequisite for
  elan8/spec42#209.

- **Connection usages own the full `OccurrenceUsagePrefix`, and `#`-prefix metadata is no longer a
  fixed derivation role (breaking AST change, `PARSE_AST_VERSION` 259).**
  - `ConnectionUsageMember` replaces `is_abstract`/`by_reference`/`type_reference` with
    `prefix: OccurrenceUsagePrefix`, `short_name`, `typing`, `multiplicity_modifiers`, `subsets`,
    `redefines`, `references`, `crosses`, `intersects` and `value`, parsed before the body as
    `ConnectionUsage` (SysML BNF 667) spells them. `#derivation connection d { … }`,
    `ref connection c;` and the Systems Library's `abstract connection connections :
    Connection[0..*] nonunique :> linkObjects, parts { … }` keep every slot. It is boxed in
    `PackageBodyElement::ConnectionUsage`, `PartDefBodyElement::Connection` and
    `PartUsageBodyElement::Connection`.
  - `connection def` requires `def` in every scope. A `def`-less `connection …` was a
    `ConnectionDef` at package level, which discarded its typing, multiplicity and `nonunique`
    and made the formatter write an invented `def`; it is now a `ConnectionUsage`.
  - `ConnectionDef::derivation_role` and `DerivationConnectionRole` are replaced by
    `ConnectionDef::extension_keywords` (`DefinitionExtensionKeyword*`), so `#multicausation
    connection def` keeps its metadata like `#derivation connection def` does.
  - `EndIdentity::Derivation` and `DerivationEndRole` are removed. `EndDecl::extension_keywords`
    keeps any `#Name` prefix metadata beside the end's name (`ExtendedUsage`, BNF 1699):
    `end #original r1 : Req1;` used to drop `#original`, and `end #cause c : C;` its metadata;
    `end #mystery ::> X;` is valid syntax instead of a malformed member.
  - Prefixed connections get first refusal over the stand-alone `#` member in package, part
    definition, part usage, occurrence and attribute bodies, so `#derivation connection : D { … }`
    inside a part is one usage rather than a stray metadata member and an unsupported declaration.
  - Connection usages are projected structurally in semantic snapshots instead of as a marker.
    `Cause and Effect Examples/MedicalDeviceFailure.sysml` now round-trips.
  - See `planning/connection-usage-prefix-matrix.md`.

- **`ViewUsage` retains its whole declaration (#148).** `view_usage` kept one typing target, the
  subsets and redefines targets, and the multiplicity, and consumed the rest of the clause
  without a trace: `view v : A, B;` came back as `view v : A;` and `view v ::> w;` as `view v;`.
  `ViewUsage` now carries the shared `OccurrenceUsagePrefix` (`prefix`, replacing
  `abstract_span`), the complete `Typings` clause (`typing`, replacing `type_name`),
  `references`, `crosses`, and a `ValuePart` (`value`), alongside the existing subsets,
  redefines and multiplicity fields. Every form the grammar admits now parses, both at package
  level and nested in view bodies: an absent declaration (`view;`), anonymous declarations
  (`view : A;`, `view :>> w : A;`), each prefix slot (`variation`, `derived`, `constant`, a
  direction, `individual`, a portion kind), and `#Tag view v;` inside a view usage body, which
  is now one usage whose prefix carries the extension keyword. An `intersects` clause, which
  SysML's `FeatureSpecialization` does not admit, is refused with a diagnostic. The formatter
  writes `view :>> x` rather than `view  :>> x`. **`PARSE_AST_VERSION` is now 258.**

- **Nested view usages in view and view definition bodies (#146, #147).** `ViewBodyElement` and
  `ViewDefBodyElement` gain a `ViewUsage` variant: `ViewBodyItem` and `ViewDefinitionBodyItem`
  both admit `DefinitionBodyItem`, which reaches `ViewUsage`, but neither body dispatched it,
  so every nested view reported `missing_body_or_semicolon`. `ViewUsage` also retained the
  authored `abstract` keyword for the first time. **`PARSE_AST_VERSION` is now 257.** (#147
  merged without this bump; it is recorded here and the constant moves past it.)
  `Simple Tests/ViewTest.sysml` now round-trips.

- **`UseCaseUsage` retains its short name (#144).** `use case <'S-01'> prepareEquipment { … }`
  previously fell through to opaque body-element recovery because `UseCaseUsage` had no
  `short_name` field, unlike sibling usage kinds. The field is additive; constructors and
  exhaustive matches need `short_name: None` (or the parsed value).

### Fixed

- **A syntax error inside an action or definition body no longer hides later diagnostics in
  that body (#154, [#141](https://github.com/elan8/sysml-v2-parser/issues/141)).** Member recovery
  resyncs at the next `;`, the next member keyword, or the closing `}`, so a second `return` and
  a following sibling are both reported. `return` in an action body now suggests a
  calculation-family body or an `out` parameter. A name the lexer split into a number plus an
  identifier tail (`part def 4WheelDrive`) is reported as `invalid_identifier`, with a
  single-quote suggestion, instead of a missing `;`/`{`.

- **Parsing the SysML v2 spec's own `Vehicle Example/VehicleIndividuals.sysml` example could
  still crash the process with a stack overflow (#142, #145)** on a 2 MiB thread in a debug build.
  The file is only 6 levels deep. The cost is an `individual` redefinition header
  (`individual x : T :>> f, g { ... }`) plus a body whose only member is a `doc` comment.
  Headroom was checked once, at brace-body entry, so that header and the following `doc` chain
  shared one gap and could exhaust the 1 MiB `NESTED_BODY_RED_ZONE` before the next check.
  `with_nested_body_stack` now also runs immediately before each body member, which splits those
  two costs, and the red zone is 1.75 MiB. That is still under the ~2.0 MiB a fresh 2 MiB thread
  has left at the first check, so a flat or shallow document still does not allocate a stack
  segment. Added an always-on regression for the nested repro, on an explicit 2 MiB thread, plus
  the real fixture (gated via `SYSML_V2_RELEASE_DIR`, same as the Annex A test). No AST or
  behavior changes; `PARSE_AST_VERSION` unchanged.

  Two more recursive body loops shared the same exposure and are fixed the same way:
  `occurrence_usage_body_brace` (`individual`/`portion` occurrence usages, e.g. bare
  `individual x : T { doc /* ... */ ... }` with no `part`/`snapshot` at any level) had no
  `with_nested_body_stack` call at all -- not even at body entry -- and a synthetic 30-level
  chain of that shape overflowed an explicit 8 MiB thread. `package_body_element_fallback`'s two
  call sites in `package_body_brace_inner` re-parse a failed primary attempt at the same stack
  depth and now probe before that retry too. Added an always-on regression for the
  `occurrence_usage_body_brace` gap on an explicit 8 MiB thread.

`PARSE_AST_VERSION` moved 256 → 260 across this release. The additions cover nested and fully
declared `ViewUsage` forms (257–258), connection usages owning `OccurrenceUsagePrefix` with
generic `#`-prefix metadata (259), and distinct short versus inline `render` forms (260).
`UseCaseUsage::short_name` is an additive field that landed without its own version bump.
Stack-overflow and body-recovery fixes carry no AST shape change. The serialized-AST wire
envelope rejects any version mismatch on load, so consumers must re-parse against this schema
rather than reuse a cached 0.56.0-era AST.

## [0.56.0] - 2026-09-06

### Changed

- **Use-case / case bodies model `first`/`then` action flow with the shared action-body nodes.**
  A `CaseBody` is a SysML `ActionBody` (`CaseBodyItem : ActionBodyItem`), so `first start;`,
  `then done;`, and any `then <target>;` in a `use case` (or `analysis` / `verification` and
  their `def`s) body now parse into `UseCaseDefBodyElement::FirstStmt` /
  `UseCaseDefBodyElement::ThenAction` -- the same typed nodes `entry`/`do`/`exit` state action
  bodies already use -- instead of the bespoke, sparser `FirstSuccession` / `ThenDone` nodes,
  which are removed. `then done;` now carries its `done` reference (a `ThenTarget::Feature`)
  rather than an empty marker, so a consumer can resolve it. `then use case <name> { … }` keeps
  its dedicated `ThenUseCaseUsage` node. The SysML v2 `18-Use Case` validation fixture parses
  without recovery. **`PARSE_AST_VERSION` is now 256.** elan8/spec42#138.

- **Port definition and usage bodies retain directed reference usages.** Declarations such as
  `private in ref y : A, B { ... }` now preserve their direction, complete multi-target typing,
  and nested usage body instead of being partially consumed as an input/output declaration.
  Port-definition aliases are also represented by the typed `PortDefBodyElement::AliasDef`
  variant. The official `Simple Tests/PartTest.sysml` fixture now round-trips without diagnostics.
  **`PARSE_AST_VERSION` is now 250.**

- **Bare `first … then …` succession usages are accepted in occurrence and item definition
  bodies.** Both spellings use the existing typed `SuccessionUsage`; its optional `succession`
  keyword span preserves authored provenance, malformed members recover before later valid
  siblings, and parser snapshots cover accepted and recovery paths. **AST version 249.**

### Fixed

- **`verify requirement <feature-chain>;` gets a targeted recovery diagnostic.** The `requirement`
  keyword opens the `RequirementVerificationUsage` alternative that needs a
  `ConstraintUsageDeclaration` (a name and/or a `: Type` / `:>>` / `= <ref>` clause), so a bare
  feature chain is invalid (SysML textual BNF 8.2.2.24). It now recovers as a
  `verify_requirement_expects_declaration` node per occurrence — bounded at the next member's
  `verify` keyword, carrying a `verify <chain>;` fix — instead of the generic
  `recovered_requirement_body_element`. The reference form (`verify <chain>;`) and the declared
  form (`verify requirement r : R;`, `verify requirement r :>> outer.inner;`) are unaffected. No
  AST shape change. elan8/spec42#140.

- **`item` usage accepts a `:>` / `:>>` specialization trailing its own brace body.**
  `item concern1 : Concern { doc /* ... */ } :> concerns;` (Apollo 11
  `Purpose/StakeholderPackage.sysml`, 40 occurrences) previously stopped `item_usage` at the
  closing `}` and left `:> concerns;` for the enclosing body to misread as a separate, anonymous
  member. `exhibit_state` already supported this shape for `:>>`; the same precedent now covers
  `:>` and `item` usage, gated to brace bodies only -- a semicolon body already ends the
  statement, so a `:>` immediately after it is unambiguously the next member, not this usage's
  trailing clause. No AST shape change. elan8/spec42#128.

- **`verify` accepts a feature-chain target.** `RequirementVerificationUsage`'s
  `OwnedReferenceSubsetting` alternative is `[QualifiedName] | OwnedFeatureChain`, so
  `verify rss.recoverFromStall;` inside an objective body is a typed member rather than
  `recovered_requirement_body_element`. The optional `:>>` redefinition target uses the same
  source-backed path. Semantic snapshots now walk `objective` requirement bodies so those
  verify members and their typed `.` separators are visible. Unnamed `objective {` emission
  no longer inserts a doubled space before the brace.

- **Nested `action` usages accept a multiplicity written before the typing.** `action
  subfunctions[*] : Function :>> subactions;` (Apollo 11 `abstract action def Function`) now lands
  its typing, multiplicity, and `:>>` redefinition on the typed `ActionUsage` instead of recovering
  as `recovered_action_body_element`, matching BNF `FeatureSpecializationPart`'s `MultiplicityPart
  FeatureSpecialization*` alternative (SysML v2.0 §8.2.2.6.5). No AST shape change. Part of
  elan8/sysml-v2-parser#132 (spec42#100).

- **`entry`/`do`/`exit` action bodies accept `first`/`then` action-flow statements.** These bodies
  are SysML `ActionBody`s, so `do action ops { first start; then done; }` (Apollo 11 `state def
  PrepareForMissionPhase`) now parses into new typed `StateDefBodyElement::FirstStmt` /
  `StateDefBodyElement::ThenAction` members instead of recovering as `recovered_state_body_element`.
  A plain `state` body still rejects them. **AST version 251.** Part of elan8/sysml-v2-parser#132
  (spec42#100).

- **`def`-less `abstract connection` usages accept a multiplicity written before the typing.**
  `abstract connection capabilityToGoals[*] : CapabilityToGoalDerivation;` (Apollo 11) now parses
  as a typed `ConnectionUsageMember` carrying an `is_abstract` flag instead of falling through to
  `ExtendedLibraryDecl` / `unsupported_grammar_form`. **AST version 252.** Part of
  elan8/sysml-v2-parser#132 (spec42#100).

- **Use-case-family bodies (`analysis`, `use case`, `verification`, and their `def`s) accept a
  keyword-less feature usage.** `launchVehicle : SaturnV = apollo11Mission…launchVehicle;` (Apollo
  11 `analysis` body; official Vehicle Analysis Demo) now parses into the shared
  `DefaultReferenceUsage` node -- exposed as `UseCaseDefBodyElement::DefaultReferenceUsage` -- when
  it carries an explicit typing, redefinition, and/or value, instead of recovering as
  `recovered_use_case_body_element`. A bare `name;` still parses as a result expression.
  **AST version 253.** Part of elan8/sysml-v2-parser#132 (spec42#100).

- **`return :>>` accepts a `::`-qualified redefinition target in calc/constraint bodies.**
  `return :>> ISQ::power = system.subparts->select { … }->collect { … }->sum();` (Apollo 11) no
  longer recovers as `recovered_calc_body_element`: `return_decl` parsed the leading `:>>` target
  with a single-identifier `name()` that truncated `ISQ::power` to `ISQ`. The target is now a
  `qualified_reference` stored on `ReturnDecl::redefines` (with no declaration name), matching
  `CaseReturnDecl`. **AST version 254.** Part of elan8/sysml-v2-parser#132 (spec42#100).

- **Anonymous `return :>` (subsetting) accepts a `::`-qualified target.** `return :> ISQ::power =
  system.subparts->select { … }->collect { … }->sum();` (Apollo 11 `rollupPowerGeneration`, the
  spelling the model actually uses) recovered as `recovered_calc_body_element`: `return_decl`'s
  name/anonymous dispatch only excused a bare `:` from `name()`, so `return :>` fell through to
  `name()` and failed to parse `:>` as an identifier -- with or without the chained
  `->select { … }->collect { … }` value. It is now handled by the same anonymous-form branch as
  `return :`. No AST shape change. Part of elan8/sysml-v2-parser#134 (spec42#100 form 2).

- **`do`/`entry`/`exit` `action <name> { <body> }` declares the name instead of referencing it.**
  `do action prepareForMissionPhaseOperations { first start; then done; }` (Apollo 11 `state def
  PrepareForMissionPhase`) parsed `prepareForMissionPhaseOperations` as `DoAction::action_reference`
  because `state_behavior_action_target` only entered its declaration branch when a `: Type` or
  `:>>` clause followed the name. A name written with the `action` keyword and immediately followed
  by a body `{` is now routed to `declared_name`; a bare `do action <name>;` / `do <name> { … }`
  (no `action` keyword) stays a reference. **AST version 255.** Part of elan8/sysml-v2-parser#134
  (spec42#100 form 4).

`PARSE_AST_VERSION` moved 248 → 256 across this release. The additions are localised to the
action-flow families: new `FirstStmt` / `ThenAction` members on the use-case-family, state, and
occurrence/item definition bodies (replacing the bespoke `FirstSuccession` / `ThenDone` nodes,
which are removed); `then done;` now carries its `done` reference; new
`UseCaseDefBodyElement::DefaultReferenceUsage` and `PortDefBodyElement::AliasDef` variants; and
the multiplicity-before-typing and trailing-`:>`/`:>>` acceptance fixes carry no AST shape
change. The serialized-AST wire envelope rejects any version mismatch on load, so consumers must
re-parse against this schema rather than reuse a cached 0.55.0-era AST.

## [0.55.0] - 2026-08-27

### Changed

- **Expose, verification, and view-rendering memberships retain invalid owners for semantic
  validation.** Package bodies now carry typed `ExposeMember`s, while part-definition bodies carry
  typed `VerifyRequirementMember` and `ViewRenderingUsage` nodes, allowing the corresponding SysML
  owning-namespace/owning-type rules to diagnose invalid owners instead of receiving parser
  recovery nodes. The legal Pilot productions remain represented in their view and requirement
  bodies (`SysML.xtext` 2039-2045, 2262-2270, 2328-2377); the added variants are narrow semantic
  validation boundaries and keep view-specific `render` distinct from generic `rendering` usage.
  Semantic snapshots now expose render typings and inline verified-requirement typings, and
  recovery tests prove malformed speculative references do not leak. **AST version 248.**

- **Action bodies retain transitions for invalid-owner semantic validation.** Action definition
  and usage bodies now carry an otherwise fully typed `Transition` member, including source,
  trigger, guard, effect, target, and body, so SysML 8.3.18.9 can diagnose a triggered transition
  whose source is an action rather than receiving `unexpected_keyword_in_scope`. Recovery treats
  `transition` as a body-member boundary and does not leak references from malformed attempts;
  emission, semantic snapshots, traversal, opacity inspection, and serialization are exhaustive
  over both new variants. **AST version 247.**

- **Requirement-constraint memberships retain invalid part-definition owners for semantic
  validation.** `PartDefBodyElement::RequireConstraint` carries the same typed declaration,
  target, typing, and body used in requirement-shaped owners, allowing SysML 8.3.21.7
  `validateRequirementConstraintMembershipOwningType` to diagnose the authored owner instead of
  receiving `unexpected_keyword_in_scope`. Source emission, semantic snapshots, traversal,
  opacity inspection, recovery, and validated serialization consume the new variant. **AST
  version 246.**

- **KerML binding connectors may own connector ends in their type body.**
  `KermlBindingMember` now represents the grammar's optional declaration-level binary end pair
  as one `KermlBindingEndPair`, rather than requiring detached `left` and `right` fields. A
  declaration-only connector such as `binding tern { end feature e1; ... }` therefore retains all
  body-owned end features, while inline `of a = b` remains structurally paired. Authored `all`,
  `of`, and `=` spans are preserved and validated during deserialization. **AST version 245.**

- **KerML feature specializations preserve authored clause boundaries and order.**
  `KermlFeature::specializations: Vec<FeatureSpecialization>` replaces the five optional
  typing/subsetting/redefinition/reference/cross mirrors for this grammar family. Repeated
  `references` and `crosses` clauses now remain distinct from one comma-separated clause, and
  interleaved alternatives retain their source order and exact relationship spelling through
  emission, semantic snapshots, traversal, and validated serialization. **AST version 244.**

- **Flow payload clauses are ordered, source-backed syntax.** The declaration-led
  `FlowDeclaration` now carries `payloads: Vec<Node<FlowPayloadClause>>` instead of one
  `Option<Node<PayloadFeature>>`. Each clause retains its exact `of` span and typed payload
  feature, so `flow of Thing of Other from source to target;` exposes two authored clauses to
  KerML `validateFlowPayloadFeature` rather than becoming generic calc-body recovery. Emission,
  traversal, semantic snapshots, and deserialization validation consume the new owning shape;
  malformed repeated clauses still recover atomically without leaking speculative references.
  **AST version 243.**

- **99.3% fewer speculative arena rollbacks on the snapshot corpus** (133,240 -> 944 per pass;
  attempts 159k -> 29.8k; ~+4.5% throughput). Instead of trying each transaction-wrapped parser
  and rolling back, member dispatch now decides up front wherever a bounded lookahead can be
  exact: `.?`/`.**` are postfix operators in the expression engine; ~50 member parsers refuse by
  kind keyword, leading-word set, or `#`/`@`/`metadata` annotation gate before opening a
  transaction (`kind_keyword_follows`/`hash_extension_follows` scan past trivia, `then`,
  visibility, prefix slots, `#`-extension tags, and -- after `end` only -- multiplicities and
  declared names); the `while`/`loop` spellings share one prefix parse; and a refused branch
  that allocated nothing no longer performs a rollback at all. The 944 remaining rollbacks are
  branches that allocated and were then refused -- malformed-input recovery and marker-ambiguous
  members -- which is the containment speculation requires. Per-file parse results and the corpus
  checksum are identical at every step.
- **Declaration names and short names are typed source spans.** Every `name`, `short_name`,
  `declared_name`, `declaration_name`, `state_name`, `succession_name` and `binding_name` field
  that used to copy the token into a `String` is now a `DeclarationName { span }` resolved through
  the owning document: `ParsedDocument::declaration_name` returns the authored spelling (quotes and
  escapes intact) and `ParsedDocument::decoded_declaration_name` the decoded `NAME` value,
  allocating only for an escaped unrestricted name. The parallel `name_span` fields are gone --
  the name *is* the span -- and so are the `""` sentinels: a usage that admits an anonymous form
  (`part :>> target`, `constraint { … }`, `actor : Person;`, `return : T`, …) now has
  `name: Option<DeclarationName>`. The emitter streams names from their spans instead of
  re-quoting a decoded string, so `format_name` is gone; the semantic projection still shows the
  decoded value. `ast::DeclarationName` (the `Simple | Qualified` namespace-name enum) is renamed
  `ast::NamespaceName`. Standalone `accept`/`send` control nodes were identified by a fabricated
  `ActionUsage.name == "accept"`; they now carry `ActionUsage::keyword: ActionUsageKeyword` and
  no name, and the semantic projection adds a `(keyword …)` slot to `action-usage`. `Span` is
  now `Copy`. **AST version 240.**
- **Real and string literal spelling are typed source spans.** `Expression::LiteralReal` holds a
  `RealLiteral` and `Expression::LiteralString` a `StringLiteral`, resolved through
  `ParsedDocument::real_literal`, `string_literal` (authored, quotes and escapes intact) and
  `decoded_string_literal`. The emitter streams both from the source, which also fixes string
  literals losing their `\"` escapes on round trip.
- **Comment bodies and `locale`/`language` tokens are typed source spans.** `DocComment`,
  `CommentAnnotation` and `TextualRepresentation` carry a `body: CommentBody` span (replacing the
  `text` copy and its parallel `body_span`) and `StringLiteral` spans for `locale` and `language`
  (`TextualRepresentation::language` is now `Option<StringLiteral>`, replacing the
  `language`/`language_span` pair). `ParsedDocument::comment_body` returns the authored body and
  `normalized_comment_body` the pinned-normalized view, borrowing when nothing changes;
  `normalize_comment_body` now returns a `Cow`.
- **Opaque declaration text and operator fallback spellings are typed source spans.** The
  fallback nodes (`KermlSemanticDecl`, `KermlFeatureDecl`, `FeatureDecl`, `ClassifierDecl`,
  `ExtendedLibraryDecl`) carry `text: OpaqueText` and a `keyword_span` for the starter keyword that
  classified them, replacing the copied `text` and `bnf_production`/`keyword` strings
  (`ParsedDocument::opaque_text`). `CollectionOperator::Other` holds an `OperatorSpelling` span
  (`ParsedDocument::operator_spelling`, `CollectionOperator::classified_name`); the never-produced
  `BinaryOperator::Other`/`UnaryOperator::Other` variants and `from_token` constructors are
  removed.
- **Parser throughput up ~40% on the snapshot corpus** (30 -> 42 MiB/s with `parser_profile`).
  Profiling with `samply` drove five targeted changes: the parse result no longer deep-clones the
  whole tree to collect recovery diagnostics, speculative prefix keywords (`private`, `in`,
  `derived`, ...) are refused on their first byte before the `tag` alternations, the delimiter
  prescan and line-start table use `memchr`, trivia skipping rebuilds the located input from the
  byte count it already has instead of re-slicing through `nom_locate`, and the release profile
  enables fat LTO with one codegen unit for the repository's own binaries and benches. No
  observable parser behaviour changes; every snapshot checksum is identical.

### Fixed

- **Directed action parameters retain their usage-kind keyword.** The pinned
  `ActionBodyParameter` spelling `in action body { ... }` previously consumed and discarded
  `action`, making it indistinguishable from `in body { ... }` and causing downstream lowering to
  treat the declared action as a plain parameter. `InOutDecl::kind` now records the exhaustive
  `InOutDeclKind::Action` alternative with its exact keyword span; typed emission and the semantic
  snapshot projection preserve the distinction. **AST version 242.**

- **Explicit KerML relationship declarations remain structured inside type bodies.**
  `TypeBodyElement -> NonFeatureMember` now dispatches `Subsetting`, `Redefinition`,
  `Disjoining`, `FeatureInverting`, `TypeFeaturing`, and the other already-supported explicit
  relationship declarations through `KermlRelationshipDecl`, just as package scope does. They no
  longer fall through to the expression parser and fabricate operand references to relationship
  keywords such as `subset`, `subsets`, and `disjoint`. **AST version 241.**
- **An integer literal that does not fit `i64` is refused instead of silently parsing as `0`.**
  The enclosing expression now recovers with a diagnostic, so an unrepresentable value can no
  longer masquerade as a successfully parsed literal.
- **Three round-trip and dispatch gaps in the last corpus snapshots.** A KerML classifier's
  `ConjugationPart` (`type Conjugate4 ~ Conjugate1;`, `Types.kerml`) was parsed but neither
  emitted nor projected, so it vanished silently; an interface *usage* body did not dispatch the
  `end port` member (`ConjugationTest.sysml`); and an end declaration led by a redefinition
  (`end :>> source ::> producer.publicationPort;`, `ServerSequenceRealization_2.sysml`) was
  refused, and once accepted was re-emitted in an order that did not reparse. Every
  corpus-derived snapshot under `tests/snapshots/spec42` now parses without a diagnostic.
  **AST version 239.**

- **The KerML `Conjugation` declaration.** `( 'conjugation' Identification )? 'conjugate'
  conjugatedType CONJUGATES originalType RelationshipBody` (KerML BNF 463-475) joins the
  relationship declarations, so `conjugation c1 conjugate Conjugate1 conjugates Original;`
  (`Types.kerml`) no longer reaches recovery. `KermlRelationshipKeyword` gains `Conjugate`.
  **AST version 238.**

- **Two KerML corpus spellings.** A keyword-less feature with a comma-separated typing
  (`private y: A, '2'[0..*];`, `Classes.kerml`) was shredded into three expression members
  because the keyword-less member parser took one typing target; it now uses the shared
  multi-target parser. `specialization subtype x :> y;` (`Types.kerml`) read `subtype` as the
  specialization's name; the relationship keywords are excluded from the identification, and
  the authored `specialization` / `disjoining` / `inverting` keyword keeps its span so the
  keyword and the doubled `typing t1 typing …` spelling both round-trip. **AST version 237.**

- **A named connector end.** `ConnectorEnd = OwnedCrossMultiplicityMember? ( declaredName =
  Name ReferencesKeyword )? OwnedReferenceSubsetting` (reference `SysML.xtext:998-1002`), so
  `connect bead references t.bead to mountingRim references w.rim;` (`09. Connections`) lost its
  semicolon to recovery in every `connect` form except an interface's. `ConnectionEnd` gains
  `declared_name` with the authored `::>` / `references` spelling. **AST version 236.**

- **`ExtendedUsage` with a declaration.** `ExtendedUsage = UnextendedUsagePrefix
  UsageExtensionKeyword+ Usage` (SysML BNF 341; reference `SysML.xtext:728-730`) was modelled
  only as a `def`-less `ExtendedDefinition` -- which required a name and gave the member a
  package body -- so `#servicedd :>> serviceDiscovery : ServiceDiscoveryDD { #idd
  serviceDiscovery_HTTP; }` (`AHFCoreLib.sysml`) recovered. A typed `ExtendedUsage` node
  carries the prefix choice, the keyword run, a `UsageDeclaration`, a value and a usage body,
  in package and part-usage bodies; `ExtendedDefinition` requires `def` again and loses
  `has_def_keyword`. **AST version 235.**

- **`#Tag` prefixes after `ref`.** `ExtendedUsage = UnextendedUsagePrefix UsageExtensionKeyword+
  Usage` (reference `SysML.xtext:728-730`), so `private ref #Classified #Security z1;`
  (`MetadataTest.sysml`) recovered in a package body. `RefDecl` gains `extension_keywords`.
  **AST version 234.**

- **`#Tag` prefixes on an enumerated value.** `EnumeratedValue = UsageExtensionKeyword* 'enum'?
  Usage` (reference `SysML.xtext:784-786`; the published BNF 531 omits the run), so `#Security
  enum secret : ClassificationLevel = 2;` (`MetadataTest.sysml`) recovered. `EnumeratedValue`
  gains `extension_keywords`, emitted and projected in authored order. **AST version 233.**

- **Columns are O(1), so a long line is no longer quadratic to parse.** Every span took its
  column from `nom_locate`'s `get_column`, a backward scan to the previous newline, so each node
  on a line cost the whole line and a single 400 KB line (the deeply-nested-parentheses stack
  test) took 240 s in a debug build -- the entire `cargo test` wall clock. `ParseContext` now
  builds a line-start table once per document and every column is one subtraction. The suite
  runs in ~14 s; spans, diagnostics and snapshots are byte-identical.

### Added

- **`end` on every usage family that owns `OccurrenceUsagePrefix`.** The reference grammar
  (`SysML.xtext:836-843`) heads the prefix with `EndUsagePrefix | BasicUsagePrefix …`; the
  published `.kebnf` (564-570) omits the first alternative, and the normative library authors it
  (`Interfaces.sysml:72` `end port source: Port :>> …`, `Flows.sysml:82` `end occurrence source:
  …`), so the parser follows the reference. `OccurrenceUsagePrefix` gains a `head` choice with
  `EndUsagePrefix` carrying an optional `OwnedCrossUsage` (`end [1] part bead : TireBead;`,
  `end theCauses [*] occurrence theCause :> causes;`); `EndDecl::nested_usage` is superseded by
  it and deleted; `EndIdentity` gains `Anonymous` for `end : TireBead[1];`. Closes four corpus
  snapshots and the library's `Interfaces.sysml`/`Flows.sysml` diagnostics. **AST version 232.**

- **`cargo snapshot`.** A cargo alias for the snapshot driver (`cargo snapshot check|update`).

- **`individual` on every `OccurrenceDefinitionPrefix` family.** `OccurrenceDefinitionPrefix =
  BasicDefinitionPrefix? ( isIndividual ?= 'individual' ... )?` (SysML BNF 541; Pilot
  `SysML.xtext` 804) is reached by calc, constraint, requirement, concern, case, verification,
  use case, view, viewpoint and rendering definitions, and only the structural and action families
  accepted it: `individual calc def D8;` fell to package-body recovery and cascaded over every
  later sibling. The nine definition nodes and `ConcernUsage` gain `is_individual`, emitted and
  projected; `StateDef` already carried it but its projection dropped it. Closes the
  `coverage_individual` corpus snapshot. **AST version 231.**

- **Five member forms the reference grammar spells.** Each verified against the Pilot
  Implementation before implementation, not the published BNF alone: the `perform` reference form in
  an action body (`SysML.xtext:1411-1417`), a part member in either port body (604/514/623), the
  declared `require constraint c : C;` with its typing (2066-2071), a trigger on an accept *node*
  (1459-1484), and the `include use case` alternative of `IncludeUseCaseUsage` (2300-2306), which
  previously shredded into a `FeatureRef` naming the keyword `include`. **AST version 229.**

- **A kinded directed parameter parses in a calc body again.** `calculation_body_element`'s
  directed branch committed to `in_out_decl`, so `calc def C { in expr p : Boolean; }` fell to
  recovery; it now falls through to the KerML route the same function already ends in. Regression
  from the previous wave.

### Fixed

- **A subsetting clause keeps its authored spelling.** Each kind has an operator and a keyword
  spelling and the AST carried neither, so the formatter rewrote every authored keyword into its
  operator -- `feature f crosses a;` came back as `feature f => a;`, and corpus fixtures were
  affected. `SubsettingRelationship` gains `spelling`, compared by equality so a formatter that
  swaps spellings cannot pass a whole-AST comparison. **AST version 230.**

### Added

- **`MetadataBody` admits every member the grammar spells.** `MetadataBody = ';' | '{'
  ( DefinitionMember | MetadataBodyUsageMember | AliasMember | Import )* '}'` (SysML BNF 1677) has
  four alternatives and the parser dispatched two, so a nested declaration, an alias and an import
  in a metadata body reached recovery with their declarations and spans lost.
  `MetadataBodyElement` gains `Definition`, `Alias` and `Import`; the declaration member reuses the
  shared `AttributeBodyElement`, as `metadata def` bodies already did. The keyword-less
  `MetadataBodyUsage` is still tried first, so `q = 5;` stays a redefinition (spec42 Gap 70).
  **AST version 226.**

- **KerML conjugation declarations are modelled.** `ConjugationPart = ( 'conjugates' | '~' )
  OwnedConjugation` (KerML BNF 462) had no node -- conjugation existed only as
  `TypingRelationship::is_conjugated`, the `~T` flag on the type a feature is *typed by* -- so
  `classifier One conjugates A;` reported `unsupported_grammar_form`. `ast::Conjugation` is carried
  on `KermlClassifierDecl` beside `specializes`, which `TypeDeclaration` makes its exclusive
  alternative, and `ConjugationSpelling` records which of the two interchangeable spellings was
  authored (spec42 Gap 64). **AST version 225.**

- **The state body modifier is preserved.** `StateDefBody = ';' | ( isParallel ?= 'parallel' )?
  '{' StateBodyItem* '}'` (SysML BNF 1192) was rejected outright on a `state def` and
  accepted-then-discarded on a `state` usage and an `exhibit state`. `ast::StateBodyModifier` is
  now carried on all three as `Option<Node<_>>` over the authored keyword, so
  `StateUsage::isSubstateUsage` and the parallel-subaction library specialization have something to
  read (spec42 Gaps 65 and 80). **AST version 224.**

### Added

- **`end` carries its `RefPrefix` in the keyword-less reference usage.** `DefaultReferenceUsage =
  ( isEnd ?= 'end' )? RefPrefix UsageDeclaration ValuePart? UsageBody` (SysML BNF 630; reference
  `SysML.xtext:630-633`) is the one production that spells `end` beside a `RefPrefix`, so
  `end derived x : T;`, `end in x : T;` and `end constant x : T;` are legal -- and were rejected.
  `EndDecl` gains `ref_prefix`, retained with its spans, re-emitted by the formatter (it was
  silently rewriting `end derived x : T;` as `end x : T;`) and projected as `(prefix ...)`.
  This is the spelling that makes `validateFeatureEndNoDirection` and
  `validateFeatureEndNotDerivedAbstractCompositeOrPortion` reachable from textual notation, which
  is why the Pilot's own textual validator checks them (spec42 Gaps 59/67). **AST version 227.**

### Changed

- **An invalid `end` feature prefix is reported as itself.** `FeaturePrefix` is a choice and
  `EndFeaturePrefix` (KerML BNF 573) spells only `( 'const' )? 'end'`, so `in end feature f;` and
  `derived end feature f;` are correctly refused -- but `composite`/`portion`/`var` beside `end`
  were reported as "`composite` is not a SysML keyword", which is false, and a direction as an
  anonymous "unexpected token in calc body". Both now report the new
  `end_feature_invalid_prefix`, naming the offending keyword and the production that excludes it.
  Two `connection def` port ends previously lost to `recovery_cascade_suppressed` now each report
  their real cause. The classification fires only where no production spells the combination: a
  modifier *before* `end` (wrong in both languages), or a modifier after `end` followed by a
  declaration keyword (the exclusive `UnextendedUsagePrefix`/`FeaturePrefix` choice). Followed by a
  plain name it is the legal `DefaultReferenceUsage` above and is not reported, and each case names
  the rule it actually breaks (spec42 Gaps 59 and 67).

### Changed

- **Flow AST alternatives use proportional indirection.** `FlowDeclaration` boxes only its
  declaration-bearing alternative and the largest FlowUsage-owning package/part/interface body
  variants now box their nodes. This preserves the grammar's discriminated shapes and serde wire
  representation while preventing the endpoint-only and unrelated body alternatives from paying
  for a full flow declaration. **AST version 223.**

- **KerML directed keyword-less Features retain their own production.** In KerML type/classifier/
  function bodies, `in value : T;`, `out result;`, and `in :>> inherited;` now route through the
  existing source-backed `KermlFeature` parser (`BasicFeaturePrefix FeatureDeclaration`) rather
  than the SysML-only `InOutDecl` state. `CalcDefBodyElement::InOutDecl` is removed; the separate
  SysML `CalculationBody` action dispatcher retains it. Semantic snapshots now expose the complete
  KerML feature prefix, declaration typing/multiplicity, relationship clauses, and value/body.
  **AST version 222.**

- **KerML TypeBody packages retain their owning membership.** `CalcDefBodyElement` now has
  distinct source-backed `Package` and `LibraryPackage` members, each carrying the authored
  `MemberPrefix` visibility beside its typed package node. This admits nested packages in KerML
  type/classifier/function bodies without treating `private package` as expressions. **AST version
  221.**

### Fixed

- **Occurrence usages stop at their grammar-owned body.** `OccurrenceUsage` no longer consumes
  a following anonymous `:>>` feature binding as a post-body specialization; `UsageCompletion`
  ends with its body, so that binding remains the enclosing occurrence body's next member.
  Recovery now also synchronizes on the complete typed anonymous-binding prefix set. This retains
  the nested decimal snapshot binding and later outer binding in TimeVaryingAttribute without a
  `done`-specific parser path (SysML textual BNF 305-315, 572-586; pinned Pilot
  `SysML.xtext` 845-858). No AST schema change.

- **Action usages retain the complete accept parameter alternative.** `ActionUsage::accept` now
  uses the existing structured `TransitionAccept` shape, preserving either a typed payload or a
  source-backed bare payload reference and keeping `via` inside the accept parameter rather than
  duplicating it in the send-only action field. Direct accept action nodes and inline `then action`
  usages share one transactional payload boundary; emission, semantic projection, visitors,
  opacity inspection, provenance validation, and serde retain every accepted alternative (SysML
  textual BNF 954-965 and 1002-1020; pinned Pilot `SysML.xtext` 1438-1451). Focused and upstream
  Training 27/ServerSequence snapshots cover typed and bare payloads plus recovery.
  **AST version 220.**

- **Interface usage bodies retain perform members and local recovery.** `InterfaceUsage` now
  owns the existing source-backed `PerformActionUsage` node alongside its already typed flow
  member, and malformed members recover inside the body without discarding the enclosing
  interface or valid later siblings. The recovery boundary rolls back speculative references and
  preserves the malformed source span. Emission, semantic projection, visitors, opacity
  inspection, provenance validation, and serde cover both variants (SysML textual BNF 724-759,
  374-390; pinned Pilot `SysML.xtext` 1109-1144). Flashlight plus semantic and recovery fixtures
  cover the boundary. **AST version 219.**

- **Then successions retain inline conditional action nodes.** `ThenTarget::If` now owns the
  existing typed `IfStmt`, including its condition and braced or shorthand branches, rather than
  recovering `then if ...` as an unrecognized action-body element. The parser dispatches the
  pinned `IfNode` alternative before the feature fallback; emission, semantic projection,
  visitors, opacity inspection, provenance validation, and serde traverse it exhaustively (SysML
  textual BNF 954-965 and 1123-1141; pinned Pilot `SysML.xtext` 1438-1439 and 1596-1612).
  Focused semantic/recovery snapshots and Training 17 cover the source succession boundary.
  **AST version 218.**

- **Perform action usage declarations retain their grammatical alternative.**
  `PerformActionUsageDeclaration` now distinguishes a declared `action` with its shared,
  source-backed `UsageDeclaration` (including an anonymous declaration) from the supported
  reference-subsetting shorthand. This removes the invalid action-name/reference mirror, retains
  typing, multiplicity, modifiers, relationships, value, and body through emission, semantic
  projection, visitors, opacity inspection, provenance validation, and serde. The parser admits
  either branch transactionally without expanding other owners or interface-body dispatch (SysML
  textual BNF 944-952; pinned Pilot `SysML.xtext` 1411-1418). Training 18, retained perform
  corpus examples, and semantic and malformed-recovery snapshots cover both alternatives.
  **AST version 217.**

- **Interface usage parts retain distinct named endpoints.** `InterfacePart` now owns the
  binary and n-ary alternatives from `InterfaceUsageDeclaration`, with source-backed endpoint
  multiplicities, optional declared names, `::>`/`references` operator spans, and ordered dotted
  or qualified reference targets. Both declared-`connect` and bare-interface-part forms parse
  transactionally; formatter, semantic projection, visitors, provenance validation, opacity, and
  serde exhaustively retain the result without reusing `KermlConnectorEnd` or generic `connect`
  expression endpoints. Interface bodies also retain their grammar-valid nested flow usages, so
  VehicleUsages' named `driveShaft` interface no longer recovers as one opaque member (SysML
  textual BNF 727-784; pinned Pilot `SysML.xtext` 1120-1186). VehicleUsages, Training 11/13,
  semantic, and malformed-recovery snapshots cover binary, n-ary, and named-end boundaries.
  **AST version 216.**

- **Metadata bodies retain keyword-less reference usages.** `MetadataAnnotation` and
  `MetadataUsage` now own a distinct, recursive `MetadataBody` whose typed
  `MetadataBodyUsage` members retain the optional authored `ref`, `:>>`/`redefines` operator,
  required redefinition target, value, and nested body. This replaces the incorrect
  `AttributeBody` projection that treated `totalRisk { probability = 0.3; }` as an attribute
  declaration, while leaving unsupported MetadataBody alternatives explicit recovery. Emission,
  semantic projection, visitors, opacity inspection, provenance validation, and serde traverse
  the new source-backed shape (SysML textual BNF 1678-1693; pinned Pilot `KerML.xtext`
  1098-1115). Retained RiskMetadata and extracted SimpleVehicle fixtures, plus malformed-body
  recovery, cover the boundary. **AST version 215.**

- **Action bodies retain guarded successions as their own production.** The pinned
  `GuardedSuccession = ('succession' UsageDeclaration)? 'first' FeatureChainMember
  GuardExpressionMember 'then' TransitionSuccessionMember UsageBody` now has a distinct,
  source-backed AST node in action definition and action usage bodies. It retains the optional
  succession declaration, feature-chain reference, authored `if`/`then` spans, guard expression,
  typed connector-end target, and definition body rather than collapsing them into `FirstStmt`.
  Transactional dispatch precedes that legacy alternative; emission, semantic projection,
  visitors, opacity inspection, recovery, and serde cover the complete shape (SysML textual BNF
  1180-1185; pinned Pilot `SysML.xtext` 1719-1725). **AST version 214.**

- **Collection-operator parameters retain their full usage declaration.** Body-expression
  parameters now carry source-backed feature specialization, including `:>` subsetting, rather
  than a second name-and-typing-only header. **AST version 213.**

- **Usage declarations are source-backed shared grammar.** Action-node declarations, for-loop
  variables, and flow/message usages now embed one typed `UsageDeclaration`, retaining complete
  feature-specialization relationships rather than owner-specific field mirrors. **AST version
  212.**

- **For action nodes retain their complete pinned grammar structure.** `ForLoopNode` now shares
  `ActionNodePrefix` with its loop/while siblings, owns a source-backed typed
  `ForVariableDeclaration` (including the full usage header), a structured `in` node parameter,
  and the mandatory `ActionBodyParameter`. Action definition, action usage, and use-case bodies
  all dispatch and emit the same typed node. Semantic snapshots, recovery, visitors, opacity, and
  serde cover this complete production (SysML textual BNF 954-965 and 1151-1155; pinned Pilot
  `SysML.xtext` 1438-1439 and 1624-1628). **AST version 211.**

- **Loop and while action nodes retain their shared prefix and termination parameter.** The
  grammar-owned `ActionNodePrefix = OccurrenceUsagePrefix ActionNodeUsageDeclaration?` now serves
  both `loop` and `while` forms, retaining the optional source-backed `action`
  `UsageDeclaration` and its complete feature-specialization header ahead of the node keyword.
  `WhileLoopNode`'s empty-parameter `loop` alternative and conditional `while` alternative now
  both retain their mandatory `ActionBodyParameter`, including its separate optional `action`
  declaration before the braces, and optional source-spanned `until` expression tail
  (SysML textual BNF 954-965 and 1143-1149; pinned Pilot `SysML.xtext` 1438-1439 and
  1615-1621). Emission, semantic projection, visitors, opacity inspection, recovery dispatch,
  and serde cover the shared shape; `ForLoopNode` remains a separate follow-up migration despite
  naming the same prefix production. **AST version 210.**

- **Reference-prefixed action and state usages retain their typed owner.** Complete `ref action`
  and `ref state` forms now dispatch to the existing `ActionUsage` and `StateUsage` nodes ahead
  of generic `ReferenceUsage` in action-definition, action-usage, state, package, and requirement
  bodies. Generic `ref name` remains a transactional fallback. Both usage nodes now retain their
  authored `MultiplicityPart` modifier slots, and emission, semantic projection, visitors, and
  recovery expose the complete typed header and body. **AST version 209.**

- **Enumeration values retain their full pin-valid usage declaration.** The pinned
  `EnumerationUsageMember = MemberPrefix EnumeratedValue` and `EnumeratedValue = 'enum'? Usage`
  productions (SysML textual BNF 528-535) now retain visibility, the authored optional `enum`
  token, decoded `Identification` plus its exact authored source span, typed
  feature-specialization relationships, multiplicity modifiers,
  value, and body. This turns MetadataTest's ordinary typed `uncl` and `conf` values into
  structured enum members while intentionally retaining the sibling Pilot-only
  `#Security enum secret ...` extension as exact recovery: Pilot alone adds
  `UsageExtensionKeyword*` before the optional `enum` token. Emission, semantic projection,
  visitors, opacity inspection, recovery synchronization, and serde cover the complete shape.
  **AST version 208.**

- **KerML feature relationship tails retain ordered `featured by` clauses.** `KermlFeature` now
  owns the complete ordered `FeatureRelationshipPart*` tail from `FeatureDeclaration`, including
  source-backed, comma-separated `TypeFeaturingPart` targets. This replaces the lossy fixed
  `chains`, `inverse_of`, and type-relationship slots, so repeated and interleaved `chains`,
  type relationships, `inverse of`, and `featured by` clauses emit in authored order. The slice
  covers the typed Feature/Step/Expression/BooleanExpression owners; connector declarations keep
  their separate, optional `FeatureDeclaration` alternative for the follow-up shared-declaration
  migration. Semantic formatting, visitors, opacity traversal, and serde now cover the exhaustive
  relationship-part representation. **AST version 207.**

- **Concern usage names retain their authored spelling.** `ConcernUsage` now records the exact
  `NAME` span alongside its decoded name and emits it directly, preserving intentional quotes
  around a BASIC_NAME and `\\'` escapes in an UNRESTRICTED_NAME at both package and nested
  requirement-body positions. Its semantic projection is structured rather than a contentless
  marker, and visitor/serde traversal includes the source-backed span. Focused and Training 42
  snapshots cover the package and nested cases. **AST version 206.**

- **Constraint calculation bodies retain aliases.** `ConstraintDefinition` and
  `ConstraintUsage` both own `CalculationBody`, whose `CalculationBodyItem -> ActionBodyItem ->
  NonBehaviorBodyItem` alternative includes `AliasMember` (SysML textual BNF 1359-1368,
  1378-1382, and 901-917; pinned Pilot `SysML.xtext` agrees). The separate
  `ConstraintDefBodyElement` now owns the existing source-backed `AliasDef` for both constraint
  definitions and usages, with exhaustive emission, semantic projection, traversal, opacity
  inspection, and recovery synchronization. Focused semantic and recovery snapshots cover the
  body owners. **AST version 205.**

- **KerML type and SysML calculation bodies retain aliases.** KerML `TypeBodyElement` admits
  `AliasMember` directly (textual BNF 431-438; pinned Pilot `KerML.xtext` 363-370 agrees), and
  SysML `CalculationBody` reaches the same member through `CalculationBodyItem -> ActionBodyItem
  -> NonBehaviorBodyItem` (SysML textual BNF 1359-1368 and 901-917; pinned Pilot
  `SysML.xtext` 1368-1381 and 1947-1959 agrees). `CalcDefBodyElement` now owns the existing
  source-backed `AliasDef` rather than letting the expression fallback split it into bare
  expressions; emission, semantic projection, traversal, opacity inspection, and recovery
  synchronization are exhaustive. Semantic/recovery fixtures and both affected upstream KerML
  examples cover this. **AST version 204.**

- **End declarations retain their immediate `ref` / KerML `feature` introducer.** The pinned
  `ReferenceUsage = ( EndUsagePrefix | RefPrefix ) 'ref' Usage` production (SysML textual BNF
  285-286 and 335-337; pinned Pilot `SysML.xtext` agrees) now stores `EndDeclIntroducer` with the
  keyword's exact source span. The shared connector-end parser, formatter, semantic projection,
  traversal, and opacity inspection preserve both the reference and already-accepted KerML
  feature spellings across connection, interface, occurrence, part/ref-body, and interface-usage
  owners. This remains distinct from rejected Pilot-only occurrence-end prefixes and bare
  DefaultReferenceUsage `end` forms. Semantic/recovery snapshots and the affected upstream
  corpus snapshots cover the result. **AST version 203.**

- **Variant usages retain every shared owning-body form.** `VariantUsageMember` owns the same
  `VariantUsageElement` in `AttributeBody`, `ActionBody`, `PortBody`, and `PortDefBody`; that
  element reaches `ActionUsage` through `BehaviorUsageElement` (SysML textual BNF 237-252,
  374-413, and 894-917; pinned Pilot `SysML.xtext` 518-531, 679-719, and 1361-1381). Those
  scopes now dispatch and recover typed variant members, while `VariantUsage` uses a discriminated
  reference-or-typed form and adds the source-backed `variant action` alternative. Emission,
  semantic projection, visitors, and opacity inspection are exhaustive. **AST version 202.**

- **Action bodies retain direct imports.** `ActionBodyItem` admits `Import` through
  `NonBehaviorBodyItem` (SysML textual BNF 894-917; pinned Pilot `SysML.xtext` 1361-1381), and
  the same `ActionBody` is owned by both `ActionDefinition` and `ActionUsage`. Both typed action
  body enums now retain the existing source-backed import node, including visibility and typed
  import-target shape, through emission, semantic projection, traversal, opacity inspection, and
  recovery synchronization. Focused semantic/recovery fixtures and the upstream
  `Metadata Example-2.sysml` action body cover the direct and visibility-prefixed forms.
  **AST version 201.**

- **Subject usages retain their complete feature-specialization header.** `SubjectUsage` reaches
  `UsageDeclaration FeatureSpecializationPart? UsageCompletion`, including every `Typings`,
  `Subsettings`, `References`, `Crosses`, and `Redefinitions` alternative and a
  `MultiplicityPart` before or after those relationships (SysML textual BNF 305-315 and
  424-480; pinned Pilot `SysML.xtext` 365-467 and 592-605). `SubjectDecl` now owns the complete
  typed relationships and multiplicity modifiers rather than a lossy single type reference and
  redefinition slot; emission, semantic projection, visitors, and opacity traversal retain the
  grammar-owned header together with the existing typed `DefinitionBody` and value. Focused
  semantic/recovery fixtures and separate upstream-context fixtures cover the six reported
  corpus forms. **AST version 200.**

- **Interface-definition bodies retain constraint usages.** `InterfaceBodyItem` admits
  `InterfaceOccurrenceUsageMember -> InterfaceOccurrenceUsageElement -> BehaviorUsageElement ->
  ConstraintUsage` (SysML textual BNF 727-750, 374-389, and 1382-1395; the pinned Pilot
  `SysML.xtext` agrees). The existing source-backed usage node now has an owning
  `InterfaceDefBodyElement` variant with exhaustive emission, semantic projection, opacity
  traversal, visitor support, and recovery synchronization at `constraint`. Fixtures:
  `tests/snapshots/sysml/interface_def_constraint_usage.md` and
  `tests/snapshots/sysml/interface_def_constraint_usage_recovery.md`. **AST version 199.**

- **Analysis case usages retain their complete occurrence prefix.** `AnalysisCaseUsage` now owns
  the shared source-backed `OccurrenceUsagePrefix`, as required by `AnalysisCaseUsage =
  OccurrenceUsagePrefix 'analysis' ConstraintUsageDeclaration CaseBody` (SysML textual BNF
  1533-1535; pinned Pilot `SysML.xtext` 2236). This claims Systems Library
  `AnalysisCases.sysml:21`'s `ref analysis self : AnalysisCase :>> Case::self;` before a body
  expression fallback can consume only `ref`, while leaving `ref case` and `ref verification`
  on their existing `RefDecl` routes. Emission, semantic projection, visitors, and opacity
  traversal retain the resulting typed usage. **AST version 198.**

- **State-definition bodies retain part and constraint usages.** `StateBodyItem` admits
  `NonBehaviorBodyItem -> StructureUsageMember -> PartUsage` and its sibling
  `BehaviorUsageMember -> ConstraintUsage` (SysML textual BNF 1200-1205, 910-920, 262-268,
  356-389, 623, and 1382-1395; the pinned Pilot `SysML.xtext` StateBodyItem agrees). Both
  existing source-backed usage nodes now have owning `StateDefBodyElement` variants, exhaustive
  emission, semantic projection, visitor, and opacity traversal. Recovery synchronizes at both
  kinds and every shared occurrence-prefix starter. Fixtures:
  `tests/snapshots/sysml/state_body_part_and_constraint_usages.md` and
  `tests/snapshots/sysml/state_body_part_and_constraint_usages_recovery.md`. **AST version 197.**

- **Control-node `then` targets retain anonymous declarations.** `merge`, `decide`, `join`, and
  `fork` now share an explicit anonymous-or-named declaration state and retain their mandatory
  `ActionBody` (SysML textual BNF 898-909, 969-998; the zero-width-capable
  `UsageDeclaration` is defined at 42-44 and 308-312, while the pinned Pilot writes it as
  optional at `SysML.xtext` 1650-1685). `then join` is now dispatched alongside the other three
  control kinds; all emit, semantic, visitor, opacity, serialization, and recovery boundaries
  cover it. **AST version 196.**

- **Part-definition bodies retain nested package definitions.** A part definition owns a
  `DefinitionBody`, whose `DefinitionBodyItem → DefinitionMember → DefinitionElement` path
  admits both `Package` and `LibraryPackage` (SysML textual BNF 180-207 and 234-248; the pinned
  Pilot SysML grammar agrees). `PartDefBodyElement` now has separate typed variants for those
  productions, preserving `library`/`standard library` spelling in the existing
  `LibraryPackage` node. Formatting, opacity traversal, semantic snapshots, and visitors recurse
  through their package bodies; recovery synchronizes at `package`, `library`, and `standard`.
  Fixtures: `tests/snapshots/sysml/part_def_nested_packages.md` and
  `tests/snapshots/sysml/part_def_nested_packages_recovery.md`. **AST version 195.**

- **Transition effects retain optional typed action bodies.** `EffectBehaviorUsage` admits the
  perform, accept, send, and assignment alternatives with an optional `ActionBody` (SysML
  textual BNF 1314-1334; Pilot `SysML.xtext` 1909-1919). Their brace bodies are now parsed as
  typed `ActionDefBody` values, emitted, visited, checked for opacity, and projected in semantic
  snapshots. This includes anonymous `do action { ... }`, which previously fell through to a
  bare expression and discarded its body. Fixtures cover the AHF Norway corpus transition and
  malformed-body recovery with a following valid sibling. **AST version 194.**

- **Occurrence bodies retain typed binding connectors.** `DefinitionBodyItem` admits a
  `NonOccurrenceUsageMember`, whose `NonOccurrenceUsageElement` includes
  `BindingConnectorAsUsage` (SysML textual BNF 237-247, 349-353, 702-707); the pinned Pilot
  SysML grammar agrees. `OccurrenceBodyElement::Bind` now owns the existing structured
  connector, including its typed ends and usage body, and emission, opacity traversal, semantic
  snapshots, and visitors handle it exhaustively. Recovery synchronizes on `bind`, preserving a
  later valid connector after malformed content. Fixtures:
  `tests/snapshots/sysml/occurrence_body_bind.md` and
  `tests/snapshots/sysml/occurrence_body_bind_recovery.md`. **AST version 193.**

- **Keyword-less DefaultReferenceUsage now has one source-backed, grammar-owned shape.** The
  pinned SysML grammar defines `DefaultReferenceUsage = RefPrefix Usage`
  (`SysML-textual-bnf.kebnf` 332-333), with the ordinary nullable `Identification`, full
  `FeatureSpecializationPart`, `ValuePart`, and `UsageBody`. Package, part, and attribute-shaped
  bodies now share that parser and retain declaration short names, each `RefPrefix` slot,
  multiplicity modifiers, all five specialization relationships, values, and nested bodies in the
  typed AST. `AttributeBodyElement` now dispatches the production directly rather than promoting
  it to an `AttributeUsage`; older package/value/shorthand parsers and the mirrored `feature`
  boolean/body shape are gone. The Pilot Xtext grammar's optional bare `end` extension is not in
  the authoritative pin, so `end : T;` and `end :>> target;` recover explicitly while later
  members remain intact. Fixtures: `tests/snapshots/sysml/default_reference_usage.md` and
  `tests/snapshots/sysml/default_reference_usage_end_recovery.md`. **AST version 192.**

- **Subject declarations retain their typed usage bodies.** `SubjectUsage` is a
  `ReferenceUsage` (`SysML-textual-bnf.kebnf` 1416-1419), hence it completes through
  `UsageBody = DefinitionBody` (305-315); the sibling Pilot grammar agrees at `SysML.xtext`
  2049-2055 and 592-605. A braced `subject` body is now retained as `SubjectDecl::body`, emitted,
  visited, included in opacity traversal, and projected in semantic snapshots instead of being
  parsed as a constraint-body surrogate and discarded. Fixtures cover regular-comment retention
  and member recovery after malformed subject-body content. **AST version 191.**

- **Bracket, index, and parenthesized expressions now retain the grammar's typed sequence
  operands instead of a unit-string special case.** KerML textual BNF §8.2.5.8.2 defines
  `BracketExpression = PrimaryArgumentMember '[' SequenceExpressionListMember ']'`, and shares
  that `SequenceExpressionList` with `IndexExpression` and `SequenceExpression`. The AST now
  owns those source-spanned operands, comma delimiters, and opening/closing tokens in one form;
  `[SI::mm]` is a qualified reference, `[N * m]` is a binary expression, and neither can become
  a declaration multiplicity after a feature value has begun. The older `Unit`, unary bracket,
  literal-with-unit, tuple, and parenthesized compatibility variants were removed. The sibling
  Pilot grammar confirms the same repeatable primary-expression postfix at
  `KerMLExpressions.xtext:299-323,389-394`. Empty or malformed bracket operands now report the
  structural `invalid_bracket_expression` diagnostic rather than claiming an invalid unit.
  Fixtures include `tests/snapshots/sysml/bracketed_unit_expressions.md` and the affected Spec42
  value-expression corpus. **AST version 190.**

- **View bodies retain their ordinary `rendering` and `alias` members.** `ViewBodyItem` and
  `ViewDefinitionBodyItem` each inherit `DefinitionBodyItem`, which admits `AliasMember` and the
  generic `RenderingUsage` alongside the view-specific `render` member. Both scopes now dispatch
  those existing productions into typed AST variants, emit them, traverse their nested bodies for
  opacity, and project their retained headers, targets, and bodies in semantic snapshots.
  Fixtures: `tests/snapshots/sysml/view_body_rendering_and_alias.md` and
  `tests/snapshots/sysml/view_body_rendering_and_alias_recovery.md`. **AST version 189.**

- **Package attributes, anonymous reference redefinitions, and port-body events retain their
  grammatical identity.** Def-less package `attribute` declarations now produce
  `AttributeUsage`, `ref :>> target;` retains `target` as a redefinition rather than inventing a
  declaration name, and event occurrences nested in port bodies use the typed occurrence node
  instead of recovery. `PortBodyElement` gains `OccurrenceUsage`. **AST version 188.**

- **A KerML type body owns the `flow` and keyword-less `redefines` members its `FeatureElement`
  grants it, and a calculation body owns its `message` member.** Fixtures:
  `tests/snapshots/spec42/kerml_type_body_flow_and_redefinition_members.md`,
  `tests/snapshots/spec42/kerml_type_body_flow_and_redefinition_recovery.md`. **AST version 187.**

  `TypeBodyElement = NonFeatureMember | FeatureMember | AliasMember | Import` (KerML BNF 434), and
  `FeatureMember -> OwnedFeatureMember = MemberPrefix FeatureElement` (KerML BNF 519, 526) reaches
  `FeatureElement` (KerML BNF 360), whose alternatives include `Flow` (KerML BNF 369, defined at
  1303 as `FeaturePrefix 'flow' FlowDeclaration TypeBody`) and, through plain `Feature` (KerML BNF
  361, defined at 562), the nameless redefinition spelling: a `Feature` may be nothing but its
  `FeatureDeclaration` (601), whose second alternative is a bare `FeatureSpecializationPart` (632)
  = `FeatureSpecialization+ MultiplicityPart?`, reaching `Redefinitions` (663) -> `Redefines` (666)
  = `REDEFINES OwnedRedefinition`. `CalcDefBodyElement` -- the element set every KerML type body
  uses, reached from `classifier`, `struct`, `class`, `behavior`, `datatype` and `function` -- had
  a variant for neither.

  Both therefore fell through the scope's keyword chain to its terminal bare-expression arm, which
  reads any unclaimed keyword as an ordinary `FeatureRef`. `flow a.y to b.x1;` was silently
  shredded into four invented members -- `'flow';`, `a.y;`, `'to';`, `b.x1;` -- and `redefines
  predecessors [0];` into two, `'redefines';` and `predecessors ['0'];`. There was no diagnostic in
  either case, and a round trip wrote every invented member back out, so the authored member was
  not rejected, it was replaced.

  The scope now dispatches the parsers its sibling scopes already own for these productions:
  `flow::flow_usage_member` (the same node a `part def` body carries in) behind a `flow`-keyword
  guard, and `attribute::redefinition_feature_binding` (the same node an `attribute` body, an
  occurrence body and a constraint body carry in) behind a `redefines`-keyword guard. Both arms sit
  ahead of the keyword-less `calc_named_binding` and the bare-expression fallback that had been
  eating them, and `flow` and `redefines` join `CALC_DEF_BODY_STARTERS`, so recovery resynchronizes
  on them instead of running past.

  Only the `flow` keyword routes to `flow_usage_member` here. Its `message` spelling is
  `Message : FlowUsage = OccurrenceUsagePrefix 'message' MessageDeclaration DefinitionBody` (SysML
  BNF 805), a SysML-only production that no KerML `FeatureElement` alternative reaches, so a KerML
  type body deliberately gains no `message` member. A SysML calculation body does own one --
  `CalculationBodyItem = ActionBodyItem | ReturnParameterMember` (SysML BNF 1366) -> `ActionBodyItem
  -> NonBehaviorBodyItem` (901, 910) -> `StructureUsageMember` (917, 262) ->
  `StructureUsageElement -> Message` (355, 362, 371) -- and it reached the same shredding, because
  `CALCULATION_ACTION_STARTERS` routed `flow` to the action dispatcher but not `message`, even
  though one parser keyed by `FlowUsageKind` owns both spellings. `message` joins that list, which
  is the only place the calculation scope's extra member set is declared. The third
  `flow_usage_member` spelling, `succession flow`, is not routed here either: `SuccessionFlow` is a
  genuine `FeatureElement` alternative (KerML BNF 370, 1307) but the scope's `succession` arm
  claims the keyword first and reports `unexpected_keyword_in_scope`, which is unchanged.

- **A constraint body owns the `return` member its `CalculationBody` grants it.** Fixtures:
  `tests/snapshots/sysml/constraint_body_return_member.md`,
  `tests/snapshots/sysml/constraint_body_return_member_recovery.md`. **AST version 186.**

  `ConstraintDefinition = OccurrenceDefinitionPrefix 'constraint' 'def' DefinitionDeclaration
  CalculationBody` and `ConstraintUsage = OccurrenceUsagePrefix 'constraint'
  ConstraintUsageDeclaration CalculationBody` (SysML BNF 1378, 1382), and `CalculationBodyItem =
  ActionBodyItem | ReturnParameterMember` (SysML BNF 1359, 1366, 1370). A constraint body is a
  calculation body, so a `ReturnParameterMember` is a member of it. `ConstraintDefBodyElement` had
  no variant for one.

  The member therefore fell through to the scope's terminal expression arm, which read `return` as
  a name. `return totalMass <= massLimit;` was silently shredded into two invented members --
  `'return';` and `totalMass <= massLimit;` -- and formatted back out that way. The library's own
  spelling could not even do that: `return result = allTrue(assumptions()) implies
  allTrue(constraints()) { doc /* ... */ }` (`sysml.library/Systems Library/Requirements.sysml:41`)
  left the `=` unaccounted for after the invented pair and reported
  `recovered_constraint_body_element` across the rest of the member, which was the last diagnostic
  standing between the Systems Library and a clean L2 scorecard.

  The constraint scope now dispatches the same three parsers the calculation scope does, in the
  same order and behind the same named-return guard: `return_decl`, then the return-expression
  statement, then the shared return recovery -- which grew a scope parameter so a malformed
  `return` inside a constraint body reports `recovered_constraint_body_element` rather than
  claiming to be a calc body member. `return` also joins `CONSTRAINT_DEF_BODY_STARTERS`, so
  recovery resynchronizes on it. `ConstraintDefBodyElement` and `CalcDefBodyElement` model the one
  `CalculationBody` production and are still two enums; the new variant records that, and unifying
  them stays follow-up work, because this scope's `Constraint`, `RequireConstraint` and
  `FeatureDecl` variants raise a separate question the coverage gap does not.

- **A keyword-less `/* ... */` member is dispatched before the member set of every scope, not only
  the scopes whose dispatch happened to reach `annotating_member`.** Fixtures:
  `tests/snapshots/spec42/bare_comment_member_dispatch.md`,
  `tests/snapshots/spec42/bare_comment_member_recovery.md`.

  `Comment = ( 'comment' Identification ... )? ( 'locale' ... )? REGULAR_COMMENT` (KerML BNF 199)
  makes every group before the body optional, so a bare block comment at a member position is the
  production's shortest legal spelling. Four scopes dispatch their members by keyword lookup or by
  an ordered `alt` whose alternatives each begin by skipping trivia, and `/*` selects no production
  keyword: the calc-shaped body that KerML type bodies share with a SysML calculation body, an
  action definition body, an action usage body, and a constraint body. In all four the comment fell
  through to a sibling production, which consumed it as trivia and then read the *following*
  member's declaration as its own.

  With a KerML type-relationship tail the member then failed outright -- `/* c */ feature f : T
  unions x;` reported `recovered_calc_body_element` on `": T unions x;"`, for all four of `unions`,
  `intersects`, `differences` and `disjoint from`. Without one the same shredding was silent:
  `/* c */ feature f : T [*];` became an expression statement `'feature';` plus an unrelated
  binding named `f`, with no diagnostic at all, and formatted back out that way.

  `body::starts_bare_comment` is the one place that test is written, so a scope that gains a
  keyword-led dispatch cannot forget it.

- **A requirement body owns the general usage families it inherits from `DefinitionBodyItem`.**
  Fixtures: `tests/snapshots/sysml/requirement_body_usage_members.md`,
  `tests/snapshots/sysml/requirement_body_usage_member_recovery.md`. **AST version 185.**

  `RequirementBodyItem = DefinitionBodyItem | ...` (SysML BNF 1407) and `DefinitionBodyItem`
  admits `NonOccurrenceUsageElement` and `OccurrenceUsageElement` (BNF 237), so a requirement
  definition or usage body legally contains the whole usage zoo, not only the requirement-specific
  members. `RequirementDefBodyElement` had no variant for any of them and each was rejected
  outright with `unexpected_keyword_in_scope` -- not captured as an unsupported or recovery node,
  so nothing downstream could see that legal syntax had been written at all.

  Added, with starters, source-ordered traversal, emission and opacity walking: `ActionUsage`,
  `SuccessionUsage`, `Perform` (both the `perform action a;` declaration and the `perform a;`
  reference), `StateUsage`, `ItemUsage`, `PartUsage`, and both spellings of `ConnectionUsage` --
  the keyword-less `Connect` and the `connection`-led `ConnectionUsageMember`. They are dispatched
  after `ref_decl`, which requires its own `ref` token, so no `ref`-prefixed member moves off the
  node it already parses to.

- **An `intersects` clause on a KerML feature is no longer parsed and thrown away.** Fixture:
  `tests/snapshots/spec42/bare_comment_member_dispatch.md`.

  `intersects` on a `Type` -- and a `Feature` is one -- is `IntersectingPart`, one of the four
  `TypeRelationshipPart` alternatives (KerML BNF 408, 424), alongside `unions`, `differences` and
  `disjoint from`. `specialization_clauses` claimed it first, because the SysML usage headers that
  helper also serves model it as a subsetting-family clause, and `kerml_feature` then read every
  other clause it returns and dropped this one. An authored `feature f : T intersects g;` lost the
  whole clause: no relationship, no subsetting, no diagnostic, and nothing to emit. It now joins
  its three siblings in `type_relationships`, positioned by its authored span so the list's
  documented source order still holds when `intersects` is written first.

- **`first`/`merge`/`decide`/`join`/`fork` bodies share `Body` instead of a body type of their
  own, and their `;` is no longer unlocatable.** **AST version 185.**

  `FirstMergeBody` was `Semicolon | Brace(Node<FirstMergeBraceBody>)`, a hand-rolled duplicate of
  the shared `Body<E>` that cost two things. Its semicolon alternative carried no span, so `first x
  then y;` was the one body in the AST whose terminator could not be located without re-scanning
  the source. Its brace alternative wrapped the delimiters in a second `Node`, making the body
  extent two representations of one fact -- which its own provenance validation then had to
  cross-check against each other. Both are gone: `FirstMergeBody` is now
  `Body<FirstMergeBodyElement>`, `FirstMergeBraceBody` is removed from the public API, and the
  semantic projection reads `(body semicolon (span ...))` and `(body brace (open-brace ...)
  (members ...) (close-brace ...))`.

  The delimiter checks this scope validated for itself are the ones
  `ProvenanceVisitor::visit_body_braces` already applies to every `Body<E>`. The stricter rules it
  added -- ordered non-empty element spans, no unmodeled non-trivia between members, and each
  element's span matching the member it retains -- are kept in
  `ast::behavior::validate_first_merge_body_provenance`. Generalizing the first three to all
  fourteen body families is worthwhile and deliberately not attempted here.

### Changed

- **`ParsedDocument` implements `Send` and `Sync` explicitly, so consumers stop paying to prove
  it.** Policy: `planning/shared-grammar.md`; proof: `ast::root::send_sync_structural_proof`;
  gate: `tests/type_level_cost.rs`.

  The longest simple path through the AST type graph is over 120 distinct types -- fourteen nested
  body levels, each costing a `Body`, an element enum, the owning declaration, and three frames of
  `Vec`/`RawVec`/`PhantomData` plumbing. Proving `ParsedDocument: Send` structurally cost 119
  trait-solver frames before the requirement-body work above and 134 after it, against rustc's
  default `recursion_limit` of 128. Every consumer wanting to move a document between threads paid
  that, and had to raise its own limit to do so.

  The explicit implementations make that obligation O(1) downstream. They are not an exemption from
  the type-level cost gate but a relocation of it: `send_sync_structural_proof` destructures
  `ParsedDocument` exhaustively and walks the whole AST type graph structurally inside this crate,
  which already raises `recursion_limit`. Adding a field without an assertion is an `E0027`; an
  `Rc`, `RefCell` or raw pointer added anywhere beneath it is an `E0277` naming the offending type.
  Both are `cargo check` errors, so no separate lint is required. `tests/type_level_cost.rs`
  continues to compile at the default limit and so still fails if the implementations are removed.

- **KerML's `FeaturePrefix` is modelled as the choice the grammar writes, not as eight independent
  booleans.** Audit and evidence: `planning/kerml-feature-prefix-matrix.md`.
  **AST version 179 -> 184.**

  The merged node is `KermlFeature` (was `KermlFeatureMember`), named for the production it models
  rather than the membership that carries it; `PackageBodyElement::KermlFeatureMember` becomes
  `::KermlFeature`, matching the three sibling body enums that already spelled it that way.

  `KermlFeatureMember` carried `is_derived`, `is_abstract`, `is_composite`, `is_portion`, `is_var`,
  `is_const` and `is_end` as seven separately settable flags, plus `kind` beside a
  `has_kind_keyword` bool that could disagree with it. The pinned grammar writes one production:
  `FeaturePrefix = ( EndFeaturePrefix ( OwnedCrossFeatureMember )? | BasicFeaturePrefix )
  ( PrefixMetadataMember )*` (KerML BNF 584). The new `crate::ast::FeaturePrefix` component models
  it, alongside `BasicFeaturePrefix` (577), `EndFeaturePrefix` (573), `OwnedCrossFeature` (595) and
  the two one-slot alternations `FeaturePortionKind` (581) and `FeatureVariability` (582).

  What this makes unrepresentable rather than merely unparsed:

  - **`var const feature b;` was accepted**, setting `is_var` *and* `is_const`. `var` and `const`
    are two alternatives of one slot, so the merged model has one field and the spelling is gone.
  - **`in end feature x;`** cannot be built: `direction` lives only in `BasicFeaturePrefix`, and
    `EndFeaturePrefix` is the *other* alternative of the choice.
    `tests/snapshots/spec42/end_prefix_recovery.md` already pinned that conclusion for the parser;
    it is now a property of the type.
  - **`composite portion`** likewise collapses to one slot.

  Each independent modifier is an `Option<Span>` carrying the authored keyword's exact position, so
  emission writes a keyword because the author did rather than because a flag says so, and `kind`
  becomes `Option<Node<KermlFeatureKind>>` — presence *is* "the keyword was authored".

  One behaviour change follows from sharing the prefix: a directed feature now parses in every
  scope that already accepted the undirected spelling, so `in newX : Real;` at namespace level is a
  `Feature` (`BasicFeaturePrefix` direction slot, then `FeatureDeclaration`) instead of a second
  recovery diagnostic. `tests/snapshots/spec42/empty_member_after_package.md` records it.

- **The three nodes that spelled one KerML `Feature` production are one node.**
  `TypedParameterMember`, `KermlParameterKind` and `KermlEndMember` are deleted, and
  `CalcDefBodyElement` loses `TypedParameter` and `EndMember`.

  The split was discriminated by *optional slots*, not by grammar. `feature a;` and `in feature b;`
  are the same production with one `?` taken, and the directed node modelled only `direction` plus
  `abstract` — so every other legal combination was refused outright. These four now parse instead
  of reaching `recovered_calc_body_element`, pinned in
  `tests/snapshots/spec42/kerml_feature_prefix_slots.md`:

  ```
  in derived feature q;      in composite feature o;
  in var feature p;          in portion feature s;
  ```

  `KermlEndMember` wrapped a `KermlFeatureMember` while the wrapped node carried its own `is_end`
  and `is_const`, so end-ness was representable twice on one member. It becomes
  `FeaturePrefixHead::End`, and its owned cross feature (`OwnedCrossFeature`, KerML BNF 592/595)
  gains what the wrapper could not hold: its own `BasicFeaturePrefix` and the `MultiplicityPart`
  keyword slots.

  **`FeaturePrefix`'s metadata tail is parsed where the feature parser owns the input.**
  `PrefixMetadataMember*` trails the choice in BNF 584, so `derived #Tag feature z3;` and
  `in var #Tag #Tag2 feature z4;` are legal — and were refused outright, because the feature parser
  stopped dead at the `#`. They now carry their keywords in `FeaturePrefix::metadata_keywords` and
  re-emit them. A `#`-*led* member is unchanged: the owning scopes dispatch their metadata arm
  first, and `feature_prefix` deliberately refuses a run that no kind keyword follows, so
  `#Tag feature z1;` stays a prefix member plus a feature and `#service port def Authorisation
  { … }` keeps parsing as before. `planning/kerml-feature-prefix-matrix.md` §11 records the
  remainder as a metadata-seam change rather than a prefix one.

  **One production leaves rather than merging.** `in calc scenario : NominalScenario;`
  (validation `10c-Fuel Economy Analysis`) is SysML's `CalculationUsage = OccurrenceUsagePrefix
  'calc' …` (SysML BNF 1355) — not a KerML `Feature`, and not `FeaturePrefix`. It reached the
  directed-parameter node only because the direction dispatch arm ran ahead of the `calc` arm.
  `CalcUsage` already models direction, `abstract` and `ref` through `RefPrefix`, so it routes
  there and `KermlParameterKind::Calc` is deleted.

- **`BasicDefinitionPrefix` reaches every definition kind whose production spells it, and the two
  that spell something else are modelled as such.** Audit and evidence:
  `planning/spec42-upstream-gap-audit.md`. **AST version 178 -> 179.**

  A previous slice gave the six connection-like and part definitions the spanned
  `Option<Node<DefinitionPrefix>>` slot but left `variation` refused everywhere else, because the
  other definition nodes stored this slot as a bare `is_abstract` bool that could not hold the
  second alternative. Seventeen nodes now carry the typed slot:

  - **Nine converted from `is_abstract: bool`** -- `RequirementDef`, `CaseDef`, `AnalysisCaseDef`,
    `VerificationCaseDef`, `UseCaseDef`, `ConstraintDef`, `ViewDef`, `RenderingDef`,
    `OccurrenceDef` -- so `variation requirement def V;` and its siblings parse instead of falling
    through to the unimplemented extended-library declaration.
  - **Eight had no field at all and were silently discarding `abstract`** -- `AttributeDef`,
    `ItemDef`, `StateDef`, `ActionDef`, `CalcDef`, `ViewpointDef`, `PortDef`, `IndividualDef`. The
    pinned library itself was losing the keyword on a round trip: `abstract attribute def
    ScalarMeasurementReference`, `abstract calc def Calculation`, `abstract attribute def
    MeasurementUnit` and a dozen more re-emitted without it.

  `DefinitionPrefixOptions`' two loosely-coupled booleans (`abstract_allowed`, `variation_allowed`)
  become one `BasicPrefixSlot` enum naming what each production actually spells, so
  "`variation` but not `abstract`" is unrepresentable, and the `slot_is_abstract` bridging helper
  is deleted.

  **Two productions genuinely differ, and are not forced into uniformity.**
  `EnumerationDefinition` (SysML BNF 518; Pilot `SysML.xtext` 767) reaches neither
  `DefinitionPrefix` nor `OccurrenceDefinitionPrefix`, so it spells no prefix at all.
  `MetadataDefinition` (BNF 1652; Pilot 121) inlines `isAbstract ?= 'abstract'` with no `variation`
  alternative, so its `is_abstract` bool is the accurate shape. Both refuse what they do not spell,
  pinned by `tests/snapshots/sysml/definition_prefix_refusals.md`.

  `IndividualDefinition` (BNF 551) reaches the slot directly and was refusing both keywords; it now
  accepts them.

- **`MultiplicityPart` admits one keyword per slot, and the excess reaches recovery instead of
  being swallowed.** Audit and evidence: `planning/spec42-upstream-gap-audit.md`.

  `MultiplicityPart` (SysML BNF 495-496, KerML BNF 639-640) is an alternation over two *distinct*
  slots: at most one ordering keyword, at most one uniqueness keyword, either order, preceded by at
  most one multiplicity range. The OMG Pilot matches it as an Xtext fragment exactly once, so the
  token after it is a syntax error there.

  This parser looped instead, and every excess spelling was dropped with **no diagnostic and a
  silently different document**: `Real[0..*] ordered ordered` re-emitted as `Real[0..*] ordered`,
  and `[1] ordered [2] nonunique` re-emitted as `[1] ordered nonunique` -- the `[2]` vanished.
  That is the permissive fallback `AGENTS.md` forbids.

  Each slot now fills at most once and any excess is left unconsumed, so the enclosing declaration
  fails at that token and the scope's member recovery captures the whole member by source span with
  a stable code, an exact span, and the valid sibling after it intact.

  - **The cardinality is per declaration, not per parse position.** `FeatureSpecializationPart`
    (SysML BNF 424-426, KerML BNF 632-634) lets the part sit either side of the specializations, so
    the parsers offer the position twice and used to fold the two groups first-wins -- which is how
    `ordered ordered` survived the narrowing, one slot per position. The value is now threaded
    through both positions as an accumulator, so a filled field is what stops the next position
    from consuming. `MultiplicityModifiers::merge` and the first-wins `set_ordering`/`set_uniqueness`
    setters are deleted: that fallback was living in the owning API.
  - **No new diagnostic code.** Every scope that owns member recovery already produces the exact
    contract for this input -- stable code, precise span, `found` equal to the authored slice,
    recovered emission reproducing it verbatim, surviving sibling. A `MultiplicityPart`-specific
    code would duplicate it.

  Corpus evidence for the narrowing being safe: across the pinned release the only authored
  sequences are `nonunique` (440), `ordered` (203), `ordered nonunique` (82) and `nonunique
  ordered` (5) -- all four legal, with no repetition, interleaving or adjacent range anywhere.
  Neither `unique` nor `nonordered` appears in either Pilot grammar; both remain accepted and
  retained here, now subject to the same cardinality as the spellings the production does list.

- **A bare `/* ... */` is a `Comment`, not trivia, and every annotating body keeps its raw span
  and one normalization policy.** Audit and evidence: `planning/spec42-upstream-gap-audit.md`
  (spec42 Gap 55). **AST version 177 -> 178.**

  The pinned grammar defines three lexical forms and only two of them are notes:

  ```text
  SINGLE_LINE_NOTE = '//' LINE_TEXT
  MULTILINE_NOTE   = '//*' COMMENT_TEXT '*/'
  REGULAR_COMMENT  = '/*'  COMMENT_TEXT '*/'
  ```

  (KerML BNF 32-39.) Every group before the body in `Comment = ( 'comment' Identification
  ( 'about' ... )? )? ( 'locale' ... )? body = REGULAR_COMMENT` (BNF 199) is optional, and
  `Comment` is an `AnnotatingElement` (BNF 188), so a bare `/* ... */` at a member position is
  syntax. `/** ... */` is not a separate production: it is a `Comment` whose body happens to begin
  with `*`.

  - **Legal members were deleted.** Both spellings were consumed as lexer trivia and were
    unreachable from any AST node, so `package P { /* why this exists */ part def A; }` re-emitted
    without the comment. They now reach `CommentAnnotation` with `keyword_span: None` -- the state
    that field has documented since it was introduced and no parser had ever produced. Member
    boundaries skip whitespace and notes only (`lex::ws_and_notes`); every other position keeps
    skipping block comments, because the grammar has no member between the tokens of a declaration
    for a comment there to be. A scope whose member set cannot yet hold an annotating element
    still treats one as trivia rather than reporting it, so no previously-parsing document becomes
    a recovered one.
  - **Every consumer had to invent its own normalization.** `DocComment::text` was the raw slice
    between `/*` and `*/` with no leading-`*` stripping and no dedent. The authored bytes still
    live there -- that is what lets the formatter reproduce them -- and `normalize_comment_body`
    now implements the pinned processing rules (KerML BNF 214 note 1, extended to
    `TextualRepresentation` by BNF 231 note 1) once, exposed as `normalized_text()` on all three
    types.
  - **The body had no provenance.** `DocComment`, `CommentAnnotation` and `TextualRepresentation`
    each gained `body_span`, the exact source span of the authored body text.

  The semantic projection for `doc` and `rep` grows from a bare marker to the name, locale or
  language, the body span, and the normalized text.

- **`class` joins the other KerML classifier keywords; the bespoke `ClassDef` node is deleted.**
  Audit and evidence: `planning/spec42-upstream-gap-audit.md` (spec42 Gap 59).
  **AST version 176 -> 177.**

  `class` was the one keyword in `KERML_CLASSIFIER_KEYWORDS` routed to its own `ClassDef` node
  with an attribute body, ahead of the shared `KermlClassifierDecl` that `type`, `struct`,
  `behavior`, `datatype` and the rest reach. Three things followed from that:

  - **A legal member was refused.** `BasicFeaturePrefix` opens with `( direction =
    FeatureDirection )?` (KerML BNF 582), and the Kernel Semantic Library authors `in feature`,
    `out feature` and `inout feature` throughout, but the attribute body has no directed-parameter
    member, so `class C { in feature x : T; }` reached recovery while `struct C { ... }` and
    `behavior C { ... }` accepted the same line.
  - **The formatter invented a keyword.** No production spells `class def`, yet `class C { ... }`
    was re-emitted as `class def C { ... }`.
  - **`abstract` was refused**, because `class_def` was configured `.no_abstract()`.

  The semantic projection also improves from the bare `(class-def)` marker to the full classifier
  declaration with its keyword, abstractness, specialization and body members. `class` and
  `association` are added to the nested-classifier keyword set inside a type body, so
  `class Inner { ... }` nests as its siblings already did.

  This is the reachable half of spec42's Gap 59. The other half -- a direction beside `end` -- is
  unauthorable in the pinned grammar and is pinned as recovery instead; see the audit.

- **`ref`, `subject`, `actor` and namespace-level `calc` reach the declaration surface their
  production gives them.** Audit and evidence: `planning/spec42-upstream-gap-audit.md` (spec42 Gap
  53). **AST version 175 -> 176.**

  `UsageDeclaration = Identification FeatureSpecializationPart?` and
  `Identification = ( '<' declaredShortName '>' )? ( declaredName )?` (SysML BNF 42/308), so every
  usage may carry a short name. Four declarations refused theirs and reached recovery instead:

  - `part_ref_usage` -- the `ReferenceUsage` parser for namespace and part-definition bodies --
    went straight to the declared name, so `ref <rd> rd : T;` was reported as an unrecognized
    declaration even though `connector::ref_decl`, which owns the same production in the
    definition-body scopes, already read it. It also discarded the multiplicity and the
    `ordered`/`nonunique` slots, which the same `FeatureSpecializationPart` admits.
  - `subject`, `actor` in a requirement body, and `actor` in a use-case body all rejected
    `<shortName>`. `SubjectDecl`, `RequirementActorDecl` and `ActorUsage` now carry `short_name`,
    and the use-case actor's multiplicity -- parsed but never projected -- is visible.

  `CalculationUsage` is a `BehaviorUsageElement` and therefore a legal `PackageMember`, but no
  namespace scope dispatched it: `calc estimate [1];` fell through to the unimplemented
  extended-library declaration. `PackageBodyElement::CalcUsage` dispatches it *after* `calc_def`,
  which stays `def`-optional for the bare definitions the Systems Library authors, so this arm
  catches only what that grammar refuses.

- **`BasicDefinitionPrefix` keeps its authored span, and `variation` reaches the connection-like
  definitions.** Audit and evidence: `planning/spec42-upstream-gap-audit.md` (spec42 Gap 58).
  **AST version 174 -> 175.**

  `BasicDefinitionPrefix = isAbstract ?= 'abstract' | isVariation ?= 'variation'` (SysML BNF 219)
  is one slot with two alternatives. `PartDef`, `ExtendedDefinition`, `ConnectionDef`, `FlowDef`,
  `AllocationDef` and `InterfaceDef` stored it as a spanless `Option<DefinitionPrefix>`; all six
  now carry `Option<Node<DefinitionPrefix>>`, so a consumer can point at the keyword instead of
  searching the source for it. The semantic projection shows the authored span alongside the
  spelling.

  - **`variation` was refused on every connection-like definition.**
    `OccurrenceDefinitionPrefix` (SysML BNF 541) opens with `BasicDefinitionPrefix?`, so
    `variation connection def V;` is legal, but it fell through to the unimplemented
    extended-library declaration production. `connection`, `flow`, `allocation` and `interface`
    definitions now accept it in the same slot as `abstract`, with the same span.
  - **Three hand-rolled copies of the slot are now one.** `part_def` and
    `extended_definition_inner` each re-spelled the `abstract`/`variation` alternation; both call
    the shared parser, which is where the span is captured once.

  `variation` remains refused on the definition kinds that still store this slot as a bare
  `is_abstract` bool, because accepting it there would consume the keyword and drop it. That
  narrowing, and the list of nodes it applies to, is recorded in the audit.

- **`MultiplicityPart`'s ordering and uniqueness keywords are retained with their authored spans;
  `unique` and `nonordered` stop being swallowed.** Audit and evidence:
  `planning/spec42-upstream-gap-audit.md` (spec42 Gap 52). **AST version 173 -> 174.**

  `MultiplicityPart` (SysML BNF 495, KerML BNF 639) spells two independent keyword slots after the
  multiplicity range. Thirteen nodes modelled them as an `ordered: bool` + `nonunique: bool` pair;
  all thirteen now carry one `multiplicity_modifiers: MultiplicityModifiers`, whose slots are
  `Option<Node<MultiplicityOrdering>>` and `Option<Node<MultiplicityUniqueness>>`.

  - **An authored keyword was consumed and recorded nowhere.** `unique` and `nonordered` -- the
    explicit spellings of the two metamodel defaults -- were "recognized and consumed, but not
    recorded", so `attribute a : Real[0..*] unique;` re-emitted as `attribute a : Real[0..*];`.
    Both spellings now reach a field, so an authored default is distinguishable from omission and
    the formatter reproduces the document it was given.
  - **A boolean pair could not carry a span.** Presence is now the authored fact and each slot
    keeps the keyword's exact span, so a consumer highlighting or reporting on `nonunique` no
    longer has to find it in the source itself.
  - **Emission imposed its own order on the source.** The two slots are independent, so
    `ordered nonunique` and `nonunique ordered` are both legal; the emitter always wrote `ordered`
    first. It now orders by the authored spans, and `nonunique ordered` survives a round trip.
  - **Modifier keywords matched without a token boundary.** `attribute a : Real[0..*] orderedBy;`
    consumed `ordered` and left `By` behind. Keywords now match on a token boundary.

  `readonly` and SysML `variable`, requested by the same gap, are spelled by no production in the
  2026-04 pin and occur nowhere in its corpus; they continue to reach recovery with a stable
  diagnostic and an exact span, now pinned by
  `tests/snapshots/spec42/multiplicity_modifier_slots.md`.

- **`PortUsage` migrated onto the shared, typed `OccurrenceUsagePrefix`, and `port def` stops
  claiming port usages.** Audit and evidence: `planning/port-usage-prefix-matrix.md`.
  **AST version 172 -> 173.**

  `PortUsage = OccurrenceUsagePrefix 'port' Usage` (SysML BNF 645), so `PortUsage` now carries the
  same `prefix: OccurrenceUsagePrefix` that `OccurrenceUsage`, `ItemUsage`,
  `SatisfyRequirementUsage`, `PartUsage` and `ConstraintUsage` already carry, and the five fields
  that stood in for it -- `direction`, `is_abstract`, `is_derived`, `is_constant`,
  `is_individual` -- are gone. `variation`, `ref`, `snapshot`/`timeslice` and
  `UsageExtensionKeyword*` are represented for the first time, each with its authored span.

  - **An illegal prefix order was accepted and silently rewritten; the legal one was refused.**
    The five fields were probed in the order `individual abstract` direction `derived constant`
    and emitted in the order direction `derived abstract constant individual`, neither of them the
    grammar's. `individual abstract in derived constant port x;` parsed with no diagnostic and
    came back out as `in derived abstract constant individual port x;`, while
    `in derived abstract constant port y;` -- the only order the production allows -- was
    recovered as malformed. Five order-free booleans is the shape in which a whole-AST comparison
    cannot see that.
  - **`port def` requires `def`.** `PortDefinition = DefinitionPrefix 'port' 'def' Definition`
    makes the keyword mandatory; this parser made it optional, so every keyword-less package-scope
    port usage was folded into a definition. `port p1 : T;` came back out as `port def p1 : T;`,
    and `abstract port ports : Port[0..*] nonunique :> objects;`
    (`Systems Library/Ports.sysml:48`) lost `abstract`, the multiplicity and `nonunique` and came
    back out as `port def ports :> objects;` -- on a strict gate that passed, because both sides
    of the round trip lost them identically. `port_def_required` is therefore gone: there is one
    `port_def`, and it requires `def`. `PortUsage` gains `ordered`/`nonunique` (`MultiplicityPart`)
    because the declarations it now claims write them.
  - **`ref port …` is a port usage.** `BasicUsagePrefix` owns the `ref`, so `ref port q;`
    (`Simple Tests/PartTest.sysml:21`), `ref port c2 : C;` and `ref port :>> participant : Port
    [2..*] nonunique ordered { … }` (`Systems Library/Interfaces.sysml:45`) are `PortUsage`s with
    `ref` in their prefix rather than `RefDecl`s. Every scope that owns a port usage gives it
    first refusal through `occurrence_prefix::starts_contended_prefix`, so `#idd port APIS_HTTP
    { … }` (`Arrowhead Framework Example/AHFNorwayTopics.sysml:22`) is one member instead of two,
    and `connector::ref_decl` keeps every other kind it models.
  - **`variation port :>> autoPort { … }` parses.**
    (`Variability Examples/VehicleVariabilityModel.sysml:79`) used to be one recovery node
    covering four lines; it is now a typed port usage. `PortBodyElement` gains the `RefDecl`
    member `UsageBody = DefinitionBody` admits and the pinned library writes -- `protected ref
    thisParticipant :>> self;` inside `Interfaces.sysml`'s `ref port` declaration -- which the
    scope had no variant for at all. Its `variant` members are *not* modelled: that variant closes
    a `PortBody -> VariantUsage -> PortUsage -> PortBody` type cycle that costs a downstream
    consumer its default trait-solver recursion limit, and `tests/type_level_cost.rs` refuses it.
    They remain recovery nodes with precise spans; matrix §10.1 has the evidence.
  - **Projection.** A port usage projected its name, its direction and its clauses, with its body
    reduced to an element count, and three of its nine owning scopes wrote a bare `(port-usage)`
    marker. All nine now project the whole language-level declaration, prefix first, with the body
    members matched exhaustively; `port def` likewise projects its declaration instead of a marker
    in the three scopes that wrote one. `tests/snapshots/sysml/port_usage_prefix_owning_scopes.md`
    shows every scope with the repeated member byte-identical across all of them.
  - **Emission.** `port :>> pe = c1.pb;` came back out as `port  :>> pe = c1.pb;`: the kind
    keyword's trailing space was stranded in front of a clause that supplies its own. Same fix
    `emit_part_usage` and `emit_attribute_usage` already carry.
  - **Recovery in the four brace scopes that own a port usage no longer eats the member after
    malformed content.** `PORT_BODY_STARTERS`, `PORT_DEF_BODY_STARTERS`,
    `INTERFACE_DEF_BODY_STARTERS` and `CONNECTION_DEF_BODY_STARTERS` gain the FIRST tokens each
    lacked -- `INTERFACE_DEF_BODY_STARTERS` had listed four of the dozen members its scope
    dispatches -- *and* all four scopes now actually resynchronize on their table.
    `parse_structured_brace_members` defaults to a skip mode that scans to the next `;` and never
    reads the `starters` argument, so completing a table was decorative in those scopes: an
    unterminated `%%%` followed by `private port p;` produced one malformed node covering both.
    `MemberPrefix` is why the visibility keywords matter as much as the prefix ones -- `port_usage`
    accepts `public`/`private`/`protected` ahead of the occurrence prefix, so the member is lost
    without them even when all thirteen prefix tokens are listed. Both halves are necessary and
    neither is sufficient. Pre-existing rather than introduced here, but in exactly the scopes this
    slice completes; `tests/snapshots/sysml/port_usage_prefix_scope_recovery.md` pins all four.
  - **Breaking AST shape.** `PortUsage::{direction, is_abstract, is_derived, is_constant,
    is_individual}` are replaced by `PortUsage::prefix`; `PortUsage::{ordered, nonunique}` are new;
    the `PortUsage` variant of `PackageBodyElement`, `PartDefBodyElement`, `PartUsageBodyElement`,
    `PortDefBodyElement`, `PortBodyElement`, `InterfaceDefBodyElement` and
    `ConnectionDefBodyElement` is now boxed, which makes six of those enums *smaller* (1240 ->
    1176 bytes); `PortBodyElement` gains `RefDecl` and `VariantUsage`.
  - Still open, recorded rather than assumed closed: `PortDefinition`'s own `DefinitionPrefix` has
    no field, so `abstract port def Port :> Object;` still discards `abstract` and `variation port
    def V;` is still an `ExtendedLibraryDecl` -- that is the definition-prefix seam, not this one;
    `then` before a port usage is still unrecognized (no corpus or fixture evidence for it); and
    the seven definition bodies that the pin lets hold a port usage but this parser does not
    dispatch one from are listed in the matrix §11.

- **Every scope that can hold a part usage now shows it, and three silent-rewrite bugs the
  projection exposed are fixed.** **AST version 170 -> 172.**

  - **Projection.** `AttributeBody` (the body of every attribute, item and metadata definition and
    usage), `OccurrenceUsageBody`, `ActionUsageBody`, `ConstraintDefBody`, `VariantUsage` and
    KerML classifier declarations projected as contentless markers or bare element counts, so
    every member they owned was invisible to the end-to-end contract -- a part usage among them.
    All now match their members exhaustively. `ItemDef`, `AttributeDef`, `MetadataDef`,
    `MetadataUsage`, `ConstraintDef` and `ConstraintUsage` project their declaration and body
    instead of a marker. `tests/snapshots/sysml/part_usage_prefix_owning_scopes.md` shows all
    fifteen scopes, with the repeated member byte-identical across every one.
  - **A contentless projection is not a neutral placeholder: it disables the gates that run
    through it.** Making `ConstraintDefBody` visible immediately failed the round-trip check on
    Systems Library `Constraints.sysml`, which had been passing by comparing two markers.
    `abstract constraint def ConstraintCheck` had been losing its `abstract`, and `ref constraint
    self : ConstraintCheck :>> BooleanEvaluation::self;` had been coming apart into a bare
    `'ref';` expression plus a separate usage. `ConstraintUsage` therefore carries
    `prefix: OccurrenceUsagePrefix` -- the fifth family on that seam, purely additive -- and
    `ConstraintDefinition` carries the `is_abstract` the shared definition-prefix helper already
    parsed and had nowhere to put. Audit: `planning/constraint-usage-prefix-matrix.md`.
  - **`part p;` in a calculation-shaped body** -- `calc def`, `calc` usage, `constraint def`,
    `constraint` usage, and this crate's KerML type bodies, which share the container -- fell
    through to the terminal expression arm and came apart into `'part';` plus `p;`, with no
    diagnostic and a round trip that wrote both back out. `CalculationBodyItem -> ActionBodyItem
    -> NonBehaviorBodyItem -> StructureUsageMember` admits a `PartUsage`; both scopes now dispatch
    one, and their keyword guards look past `MemberPrefix` so `private ref constraint hidden;` is
    claimed rather than shredded.
  - **An incomplete `#` extension keyword swallowed the member behind it.**
    `PrefixMetadataUsage`'s `OwnedFeatureTyping` is a `[QualifiedName]`, whose segments are
    `NAME`s, and a reserved keyword is never a `NAME` -- but the `#` head parsed one anyway, so
    `# part incompleteExtension : Engine;` became a fabricated reference named `part` plus a
    separate member. Now refused with the exact authored span and no reference allocated at all.
    Scoped to the `#` head alone; every other reference keeps the existing lexer, because a type
    reference, a subsetting target and an expression path all legitimately reach reserved words.
    A quoted name is never a keyword, so `#'part'` remains valid.
  - **`then` before an occurrence usage member.**
    `SourceSuccessionMember : FeatureMembership = 'then' ownedRelatedElement += SourceSuccession`
    (BNF 597) precedes the membership, which precedes the prefix. `PartUsage` carries
    `then_span: Option<Span>` -- not a prefix slot -- and `OccurrenceUsage::is_then`, a `bool`
    that kept no provenance for the same keyword, moves to the same shape. That closes the last
    diagnostic on `training/28. Individuals/Individuals and Roles-1.sysml`.
  - Still open, recorded rather than assumed closed: `perform` bodies have no recovery starter
    table; `variation`/`individual`/extension keywords on a *definition* prefix await the
    `OccurrenceDefinitionPrefix` component; `ordered`/`nonunique` on a constraint usage has no
    field, so it is still lost on emission and no round-trip check can see it.

- **`PartUsage` migrated onto the shared, typed `OccurrenceUsagePrefix`.** Audit and evidence:
  `planning/part-usage-prefix-matrix.md`. **AST version 169 -> 170.**

  - `PartUsage = OccurrenceUsagePrefix 'part' Usage` (SysML BNF 623), so `PartUsage` carries one
    `prefix: OccurrenceUsagePrefix` -- the same component `OccurrenceUsage`, `ItemUsage` and
    `SatisfyRequirementUsage` already carry -- and the six fields that stood in for it are
    **removed**: `usage_prefix`, `is_individual`, `is_reference`, `direction`, `is_derived`,
    `is_constant`. Between them they kept no authored span and represented neither a `PortionKind`
    nor a `UsageExtensionKeyword`. This is a breaking public AST and serialized-shape change; a
    consumer reads `usage.prefix.basic.ref_prefix.direction`, `usage.prefix.individual_span` and so
    on, each of which is the authored keyword's span rather than a boolean beside one.
  - **Pinned corpus syntax that did not parse before.** `snapshot part vehicle_1_t0 { … }` and
    `timeslice part …` reached recovery (`training/28. Individuals/Individuals and Roles-1.sysml`,
    `Individuals and Snapshots Example.sysml`); `#logical part vehicleLogical : Vehicle { … }`
    became a metadata member plus a separate unprefixed usage (`Vehicle Example/SysML v2 Spec
    Annex A SimpleVehicleModel.sysml:487`); and at package scope a part usage accepted no
    direction, no `derived` and no `constant`, because `part_def_or_usage` parsed one prefix and
    shared it between `PartDefinition` and `PartUsage` -- two different productions
    (`OccurrenceDefinitionPrefix` vs `OccurrenceUsagePrefix`). It now tries `part_def`, which
    requires `def`, and falls back to `part_usage`, each reading its own `MemberPrefix` and its
    own prefix. `ref part def P;` is consequently no longer read as a usage *named* `def`.
  - **`ref part …` is a `PartUsage` everywhere.** `ReferenceUsage`'s `Usage` opens with an
    `Identification` whose name is a `NAME`, and `part` is a reserved keyword, so `ref part c : C;`
    was never a `ReferenceUsage`. Attribute, item, metadata and use-case bodies read it as a
    `RefDecl` because `connector::ref_decl` ran first; those scopes now give the part-usage parser
    first refusal through `occurrence_prefix::starts_contended_prefix`, as part, occurrence,
    action and connection bodies already did. `connector::ref_decl` keeps every other kind it
    models, and no `*_def`-before-`*_usage` ordering moves: `abstract part def P { … }` still
    reaches `part_def`.
  - **`snapshot`/`timeslice` are a prefix slot, not a production selector.** The package grammar
    table classified them as selecting `OccurrenceDefinition | OccurrenceUsage`, which skipped the
    part dispatch entirely. They are a `PortionKind` that every occurrence-usage family spells, and
    select `PortionUsage` only when no kind keyword follows.
  - **Recovery starter tables** gained the FIRST tokens each scope lacked, so a malformed member
    before a prefixed part usage synchronizes at the first prefix token instead of scanning to
    `part` and consuming the usage: `ATTRIBUTE_BODY_STARTERS`, `METADATA_BODY_STARTERS`,
    `CONNECTION_DEF_BODY_STARTERS`, `USE_CASE_BODY_STARTERS`, `ACTION_BODY_STARTERS`.
  - **The semantic projection is complete in every scope that reaches it.** `write_part_usage`
    showed a name, a typing and two multiplicity modifiers, and in ten of the thirteen owning
    scopes only a contentless `(part-usage)` marker. It now names the whole prefix, the short
    name, the typing, the multiplicity and its modifiers, subsets, redefines, the value and the
    body, through one member entry point, so identical syntax projects identically wherever it is
    written.
  - **Emission** streams `PartUsage::prefix` through `emit_occurrence_usage_prefix`, the typed
    boundary the migrated families already use, and stops emitting a stranded space after `part`
    for the anonymous target-only forms (`ref part  :>> elements : SparePart;`).
  - Coverage: `tests/snapshots/sysml/part_usage_prefix_alternatives.md`,
    `..._owning_scopes.md`, `..._recovery.md`, `..._unterminated.md`, and
    `tests/part_usage_prefix_owning_layer.rs` for arena rollback, strict/editor equivalence,
    round-trip idempotence and validated-envelope rejection.
  - Deliberately **not** done, with grammar evidence in that matrix §11: no other usage family
    moves; `then` (`SourceSuccessionMember`) is not added to `PartUsage`, so `then snapshot part
    …` is still a recovery node; `end part` (Pilot-only, newer than the 2026-04 pin) is not
    accepted; `calc def` body dispatch is not widened; `item def`/`attribute def`/occurrence
    body/action usage body/`variant` projections are still contentless markers of their own; and
    `metadata_keyword_head` still accepts a reserved keyword as a reference segment.

- **Three pre-existing gaps the occurrence-prefix seam surfaced but did not own.**

  - A `connection def` body is an ordinary `DefinitionBody`, so it owns occurrence usages and
    succession usages like any other; neither could be *emitted*, which made it the one legal
    owning scope of those families with no round trip. Systems Library
    `Domain Libraries/Cause and Effect/CausationConnections.sysml` writes both.
    `tests/snapshots/sysml/connection_def_body_occurrence_and_succession.md` pins them.
  - `ViewDef` projected as a contentless `(view-def)` marker in all three scopes that own one, so
    a snapshot could show neither the declaration, nor `abstract`, nor the subclassification
    clause, nor a single body member -- a `view def` was the one definition family whose entire
    contents were invisible to the end-to-end contract. `view_def_body_members.md` now shows them.
  - Two `CANONICAL_OUTPUT_DEBT` pins claimed formatter debt that no longer exists
    (`sysml/ref_declaration_scopes.md`, `spec42/sysml.library/derivation_connections.md`), and the
    first had additionally drifted out of sync with its own fingerprint, which is what made the
    snapshot driver's exemption test fail. Both are removed. The test that guarded one hard-coded
    path is now driven by the table itself and checks each entry both ways -- that it still
    matches its fixture, and that it would not survive a change to it -- so neither a dead pin nor
    a drifted one can go unnoticed again.

- **One shared, typed `OccurrenceUsagePrefix`, and three families migrated onto it.** Audit and
  evidence: `planning/occurrence-usage-prefix-matrix.md`. **AST version 168 -> 169.**

  - `OccurrenceUsagePrefix = BasicUsagePrefix ('individual')? PortionKind?
    UsageExtensionKeyword*`, over `BasicUsagePrefix = RefPrefix ('ref')?` and `RefPrefix =
    FeatureDirection? 'derived'? ('abstract'|'variation')? 'constant'?`. Every production that
    spells this prefix spells all of it in this order, so the components are shared rather than
    re-declared per family. The nesting is the grammar's own, so a later migration of `UsagePrefix`
    or `ControlNodePrefix` reuses the exact sub-component its production names instead of a
    superset that would make `ref merge m;` representable.
  - The three mutually exclusive slots -- `in`/`out`/`inout`, `abstract`/`variation`,
    `snapshot`/`timeslice` -- are one optional field holding an enum each, so an illegal
    combination is unrepresentable rather than validated away. The four independent modifiers are
    `Option<Span>`: presence is the property, so no second boolean can drift from the authored
    span, and emission writes each keyword because the author did.
  - `OccurrenceUsage` loses `direction`, `is_abstract`, `is_constant`, `is_reference`,
    `is_individual` and `portion_kind`; `ItemUsage` loses `is_derived`, `usage_prefix`,
    `is_constant`, `direction` and `is_individual`. Both carry `prefix` instead.
    `SatisfyRequirementUsage` gains `prefix` and the `MemberPrefix` visibility it never modelled.
    `OccurrencePortionKind` moves module but keeps its name; `DefinitionPrefix` gains `Copy`;
    `RefPrefix`, `BasicUsagePrefix`, `OccurrenceUsagePrefix` and `UsageExtensionKeyword` are new
    public types.
  - Five parsers become one. `occurrence_usage`, `individual_usage`, `snapshot_usage`,
    `timeslice_usage`, `then_timeslice_usage` and `directed_occurrence_usage` each accepted a
    different subset of the prefix in a different order; `ItemUsage`'s `directed_item_usage` twin
    is gone for the same reason. What that makes parse, all of it in the pinned corpus and all of
    it previously a recovery node: `individual snapshot s : Ind;` and `individual timeslice t3 :>
    ind;` (`Simple Tests/OccurrenceTest.sysml`), `in individual :>> testVehicle : TestVehicle1 {
    … }` (`training/34. Verification`), `derived` and `variation` on any occurrence usage, `in
    item;`, and every prefix at all on a satisfy usage.
  - `ref individual item :>> driver : Alice;` (`training/28. Individuals/Individuals and Time
    Slices.sysml:10`) was read as an occurrence usage *named* `item` and re-emitted as `ref
    individual 'item' : Alice :>> driver;`. `item` is `ItemUsage`'s kind keyword; a reserved
    keyword is never an unquoted declaration label, and the keyword-less spellings now refuse it.
  - `UsageExtensionKeyword*` is the prefix's last slot, so a `#tag` run followed by a migrated
    head is that usage's prefix rather than a sibling `PrefixMetadataMember`. `ReferenceUsage` and
    a standalone `PrefixMetadataMember` share two of the prefix's FIRST tokens and run first in
    several scopes; the migrated families now get first refusal when the prefix run reaches a
    `ref` or a `#`, which also stops `derived ref item x;` from being read as an anonymous
    `ReferenceUsage` named `item`.
  - Recovery starter tables gain the FIRST tokens the prefix adds (`constant`, `derived`, `in`,
    `inout`, `out`, `variation` and, for the satisfy scopes, the whole set), so a malformed member
    before a prefixed usage no longer scans past the prefix and consumes it.
  - Deserialization rejects a prefix keyword span that covers the wrong token, a direction or
    portion claiming the wrong alternative, slots written out of the production's order, a sigil
    that is not a `#`, an extension identity with no arena entry, and a keyword belonging to a
    different member.
  - A `connection def` body could not re-emit an occurrence usage at all; it can now. An anonymous
    declaration (`ref individual :>> driver : Alice;`) no longer strands the keyword's trailing
    space before a clause that brings its own.

- **Closed the remaining verified parser-owned gaps from the spec42 upstream audit.** KerML
  feature bodies now dispatch the complete pinned `MetadataFeature` production, retaining ordered
  `#` prefixes and the authored `@`/`metadata` introducer instead of lowering `metadata` as an
  expression operand. Anonymous `:>`/`:>>` bindings no longer fabricate declaration names.
  Connection-, interface-, flow-, and allocation-definition prefixes retain `abstract` and
  `individual`. Requirement bodies accept nested requirements, bare requirement usages, ports,
  allocations, and framed concern declarations. Missing multiplicities, `PartUsage.nonunique`,
  and usage short names are retained and emitted. Enumerated values now retain their full usage
  identification, initializer, aggregate span, and body. The semantic snapshots cover each
  owning scope. Claims for `that`, direction-plus-`end`, trivia comments, and
  `readonly`/`variable`/authored-`unique` were rejected after comparison with the pinned 2026-04
  grammar and sibling Pilot grammar because those claimed productions do not exist. **AST version
  167 -> 168.**

- **`SatisfyRequirementUsage` is modelled from its pinned production: typed alternatives, a real
  `RequirementBody`, and no fabricated `by`.** Audit and evidence:
  `planning/satisfy-requirement-usage-matrix.md`. **AST version 166 -> 167.**

  - `SatisfyRequirementUsage = OccurrenceUsagePrefix 'assert' ( isNegated ?= 'not' ) 'satisfy'
    ( OwnedReferenceSubsetting FeatureSpecializationPart? | 'requirement' UsageDeclaration )
    ValuePart? ( 'by' SatisfactionSubjectMember )? RequirementBody`. The two requirement clauses
    are mutually exclusive syntax, so they are a `SatisfiedRequirement` enum -- `Reference {
    reference }` or `Declaration(Node<InlineRequirementDeclaration>)` -- rather than an
    expression beside an `Option`. `Satisfy` and `InlineSatisfyRequirement` are removed.
  - `InlineSatisfyRequirement.name: String` is gone. The inline declaration holds the
    `Identification` node the rest of the parser uses for declaration labels, span-backed by its
    `Node`, and the parser no longer parses the *same* text as both a name and a qualified
    reference: `satisfy requirement myReq : T` used to allocate an arena reference for the
    declaration label `myReq` and store it as `Expression::FeatureRef`.
  - When `by` was absent the parser cloned the satisfied requirement into the target field, and
    the emitter printed ` by ` unconditionally -- so `satisfy 'system structure perspective';`
    re-emitted as `satisfy 'system structure perspective' by 'system structure perspective';` and
    `satisfy requirement sv : SafetyViewpoint;` as `… by sv;`. `subject:
    Option<Node<SatisfactionSubject>>` is absent when nothing was authored, and emission writes
    `by` only when it is present. There is no mirror flag.
  - `assert` was parsed and discarded, so `assert satisfy r by q;` re-emitted without it. It is
    now `assert_span: Option<Span>` beside `not_span`, each keeping its authored token; `is_negated`
    is gone. `assert satisfy` and `assert not satisfy` also parse at package scope now, where
    `assert` had selected `AssertConstraintUsage` and nothing else
    (`Simple Tests/RequirementTest.sysml:27`).
  - The body is `RequirementBody` -- `Body<RequirementDefBodyElement>` -- not `ConstraintDefBody`.
    `subject`, `require`/`assume`, `frame`, `actor`, `stakeholder`, a nested `requirement` usage
    and a nested satisfy usage are members of it; a constraint body could represent none of them,
    so `satisfy Requirements::engineSpecification by vehicle_b.engine { requirement … :>> … { … } }`
    (`Vehicle Example/SysML v2 Spec Annex A SimpleVehicleModel.sysml:652`) parsed as three
    unrelated fragments. `RequirementDefBodyElement` gains a `Satisfy` variant, which also makes
    `requirement def R { satisfy … }` parse.
  - `OwnedReferenceSubsetting` and `FeatureChainMember` are references, not expressions. Both the
    satisfied requirement and the `by` subject are now one arena-backed reference with typed
    `::`/`.` separators. Parsing them as expressions corrupted emission: `satisfy r by p.q::s;`
    re-emitted as `… by p.q::s::s;` and `satisfy r [1] by p;` -- a `MultiplicityPart` -- as
    `satisfy r ['1'] by p;`. `FeatureSpecializationPart?` and `ValuePart?` are now parsed on both
    alternatives, and a KerML `intersects` clause, which is not one of this production's
    `FeatureSpecialization`s, is refused instead of parsed and discarded.
  - `SatisfyViewMember` is removed. A view usage body reaches the one satisfy production through
    `ViewBodyItem -> DefinitionBodyItem -> ... -> BehaviorUsageElement`; the separate node it used
    to own held a bare viewpoint reference and a `RelationshipBody`, so `satisfy VP by w;` and
    `assert satisfy VP;` in a view body were recovery text and a braced body could hold only
    annotations.
  - The semantic snapshot projection showed a contentless `(satisfy)` marker in five scopes and a
    viewpoint-only form in view bodies -- neither the prefixes, the alternative, the `by` clause,
    nor any body member was observable, and the usage's references never appeared in the
    document's reference list. It now projects every field.
  - Deserialization validates the new provenance: the `assert`, `not`, `satisfy`, `requirement`
    and `by` spans must each cover their own token inside their own node, and the prefixes must
    appear in the order the production fixes.
  - Requirement bodies now synchronize recovery on the next member's starter keyword rather than
    on the next `;`, which a malformed member with no terminator of its own used to borrow from
    the valid member after it. This is the boundary part definition and usage bodies already used,
    and it matters here because a satisfy usage owns a requirement body.
  - `UsageHeader` gains `typing: Option<Node<TypingRelationship>>` so a scope whose emitter must
    reproduce the authored `Typings` spelling and every target no longer has to settle for the
    first `type_reference`.
  - Recovery synchronizes on `assert` and `not`, not only on `satisfy`. All three are FIRST tokens
    of one production, but the starter tables listed only `satisfy` -- and `VIEW_DEF_BODY_STARTERS`
    did not list even that -- so in every wired scope a malformed member before a prefixed satisfy
    usage scanned past the prefix and consumed the whole usage, terminator included. The tables now
    carry every accepted leading keyword. One consequence at package scope: the malformed
    `not valid` in `recovery_references.md` now reports `missing_semicolon` rather than
    `unexpected keyword \`not\``, at the same span and with the same recovered content.
  - A comment between the production's keywords is trivia again. `assert /* why */ satisfy r by p;`
    failed because the separator after `assert` was `ws1`, which consumes whitespace but stops at
    `/`, leaving the comment in front of `satisfy`; the shared keyword token now separates with
    `ws_and_notes`. A keyword *abutting* a comment (`satisfy/* c */ r`) is still rejected by the
    crate-wide keyword-boundary predicate, exactly as `part/* c */ a;` is.

- **The `@` and `#` metadata sigils are typed and source-backed; the last opaque annotation node
  and `ConnectBody` are gone.** Audit and evidence: `planning/metadata-sigil-matrix.md`.
  **AST version 165 -> 166.**

  - `MetadataFeatureDeclaration = ( Identification ( ':' | 'typed' 'by' ) )? OwnedFeatureTyping`
    ends at a *required* typing, so the last qualified name after `@` is the type and anything in
    front of the separator is a declared name. `MetadataAnnotation` had this inverted -- the head
    was a `QualifiedReferenceId` and the type an `Option` -- so `@t : Tag` allocated an arena
    reference for the declaration label `t`. It now holds `declared_name:
    Option<Node<MetadataDeclaredName>>` beside a required `type_reference`, and the `typed by`
    spelling parses and round-trips instead of only `:`.
  - `PrefixMetadataFeature = OwnedFeatureTyping`, which is `[QualifiedName]`, so what follows `#`
    is a reference. `MetadataKeywordUsage` stored it as `keyword: String` -- a copied `NAME`, so
    `#ISQ::mass` truncated to `ISQ` -- alongside `type_reference` and `about_targets` fields no
    `#` production can produce. It is now `hash_span` + `reference: QualifiedReferenceId` +
    `body: Option<AttributeBody>`, and those three fields are removed. `#Tag about X;` is no
    longer accepted: no production spells it.
  - The legacy `Annotation` type and `AnnotationHead`, including `AnnotationHead::Opaque(String)`,
    are removed with their parsers (`annotation`, `hash_annotation`) and their variant on eight
    body-element enums. Its `@` branch was unreachable -- `annotating_member` won first at every
    dispatch site -- and its `#` branch captured everything to the next `;`/`{` as opaque text.
    `#refinement dependency PerformCrewIngress to …;` in an action or requirement body was one
    such node, with neither endpoint reaching the reference arena; `ActionBodyItem →
    NonBehaviorBodyItem → DefinitionMember → DefinitionElement → Dependency` admits it, so both
    scopes now dispatch `Dependency` and the tag is a separate typed sibling.
  - `ConnectBody`, `connect_body` and `OpacityKind::OpaqueConnectBrace` are deleted.
    `Bind` was its last owner besides `Annotation`, pairing the `Semicolon | Brace` marker with a
    separate `body_elements` list -- one body fact in two fields, with an authored `{}`
    indistinguishable from a `{ … }` whose members were discarded. `Bind.body` is a
    `PartUsageBody`, matching `BindingConnectorAsUsage`'s `UsageBody`.
  - Six scopes modelled no `#` member at all and reported one as unsupported:
    `OccurrenceBodyElement`, `CalcDefBodyElement`, `ConstraintDefBodyElement`,
    `ViewDefBodyElement`, `InterfaceDefBodyElement` and `ConnectionDefBodyElement`. Each admits
    `ExtendedUsage` through `DefinitionBodyItem → NonOccurrenceUsageMember` and
    `PrefixMetadataMember` on any member, and each now has a typed `MetadataKeywordUsage` variant.
  - Recovery splits `#`/`@` into two states that were one. A sigil followed by something that can
    begin a qualified name keeps `unsupported_annotation_syntax` (warning,
    `UnsupportedGrammarForm`); a sigil with no reference behind it -- `#;`, `@ ;`, `#::x` -- is
    the new `malformed_annotation_head` (error, `ParseError`). Valid-but-unsupported and malformed
    were previously indistinguishable in both the recovery node and the diagnostic.
  - The semantic snapshot projection showed `(metadata-annotation)` and
    `(metadata-keyword-usage)` as contentless markers, and an extended definition's prefixes as
    copied strings. All three now project typed fields: the annotated type as a reference, the
    declared name and its separator spelling, the `about` targets, and the body form.
  - Deserialization validates the new provenance: the `@` and `#` sigil spans must cover their own
    token inside their own node, the `OwnedFeatureTyping` span must sit inside the annotation, and
    a `MetadataTypedBy` variant must agree with the text its span covers.
  - `emit_identification` wrote `"> "` unconditionally, leaving a trailing space on an
    `Identification` written with only its short-name half, which the caller then doubled against
    whatever it wrote next (`@<short>  : Tag`). The separator is now written only between the two
    halves.
  - `Requirements Examples/RequirementDerivationExample.sysml` is promoted into
    `EXAMPLES_ROUNDTRIP_PASS`: `#derivation`/`#original`/`#derive` reach the typed prefix path
    instead of the opaque capture that swallowed the rest of the statement.

- **`transition`, `satisfy` and the three interface-usage forms hold a real body; four spec
  fixtures become formattable.** `TransitionUsage = 'transition' … ActionBody` and
  `InterfaceUsage = … InterfaceBody`; `satisfy` paired its marker with a second element list.
  A `transition t then next { … }` body was an opaque `ConnectBody` marker, and an opaque node
  makes `emit_sysml` refuse the *whole document* -- so `5-State-based Behavior-1`, `-1a`,
  `2a-Parts Interconnection` and `8-Requirements` recorded
  `(unavailable (reason opaque-ast))` for their entire FORMAT section. All four now format, and
  the first two are promoted into `ROUNDTRIP_PASS`. `ConnectBody` now has a single owner left,
  the legacy `Annotation`. **AST version 164 -> 165.**

- **`connect`, `allocate`, `succession` and `binding` usages hold a real body, and a braced
  `connect` can be formatted.** All four end in `UsageBody`, and `UsageBody = DefinitionBody`, so
  each owns the whole usage member set; all four held a `ConnectBody` marker whose brace form was
  parsed by `advance_to_closing_brace` and kept nothing. A braced `connect` body was worse than
  lossy: `emit_connect` aborted with `OpacityKind::OpaqueConnectBrace`, so
  `connect a to b { doc /* … */ }` inside a part definition made the whole document
  unformattable. Each is now a `Body<PartUsageBodyElement>` with its own delimiter spans.
  **AST version 163 -> 164.**

- **`dependency`, `expose` and the view-body `satisfy` hold a real body.** All three carried a
  `ConnectBody` marker -- two variants, no delimiter spans -- whose brace form `expose` and
  `satisfy` skipped wholesale, so members written inside `expose Subject { doc /* ... */ }` were
  discarded with no node and no diagnostic and the body re-emitted as `{}`. `Dependency`
  additionally kept the members in a second field beside the marker, one body fact in two places.
  All three are now one `Body<RelationshipBodyElement>` with its own `;` or brace spans, sharing
  one emitter, one traversal and one projection. Making the body real also surfaced that `expose`
  computed its import-target span the way `import_` explicitly does not -- looking for an absent
  `::*` consumes the trivia before a braced body, so the span claimed a trailing space.
  **AST version 162 -> 163.**

- **A `connect` statement body holds the usage member set, in one field.**
  `ConnectionUsage = OccurrenceUsagePrefix ( … | 'connect' ConnectorPart ) UsageBody` and
  `UsageBody = DefinitionBody`, so `connect a to b { … }` legally holds every definition-body
  member. The parser routed it through `relationship_body`, which admits only the annotating
  subset, so an `attribute`, a nested `part` or a `ref` inside a connect body reached recovery.
  `ConnectStmt` also carried the body twice -- a `ConnectBody` marker (`Semicolon | Brace`, with
  no delimiter spans) beside a separate `body_elements` list -- which is the shape
  `ast::Body` exists to prevent; it is now one `Body<PartUsageBodyElement>` carrying its own `;`
  or brace spans. One of the ten `ConnectBody` owners is gone. **AST version 161 -> 162.**

- **A calculation body owns its action members, and `ref calc` parses as one declaration.**
  `CalculationBodyItem = ActionBodyItem | ReturnParameterMember`, so a calculation body holds every
  action-body member. It held none of them, and the failure was silent rather than a diagnostic:
  the body's keyword-less `DefaultReferenceUsage` fallback read each action keyword as a feature
  name, so `first f;` parsed as two invented members -- `'first';` and `f;` -- and formatted back
  that way. The same fallback swallowed the `ref` of `BasicUsagePrefix = RefPrefix
  ( isReference ?= 'ref' )?`, so `ref calc self : Calculation :>> Action::self;` in the checked-in
  `Calculations.sysml` fixture emitted as `'ref';` on its own line followed by a `calc` usage that
  had lost its prefix. `CalcUsage::is_reference` retains the keyword and the calculation body now
  routes action members to the action dispatcher. Only a calculation reaches it: `calc_def_body`
  also serves KerML type bodies, whose `TypeBodyElement` has no action-node alternative.
  **AST version 160 -> 161.**

- **A part usage body takes the view family, and a part definition body can emit it.**
  `ViewUsage`, `ViewpointUsage` and `RenderingUsage` are usage-element alternatives and their
  three definitions are `DefinitionElement` alternatives, so `UsageBody = DefinitionBody` admits
  all six in a part usage body exactly as in a part definition body. The part usage scope modelled
  none of them -- `rendering r { ... }` inside `part p { ... }` reached recovery -- and the part
  definition scope, which parsed all six, had every one of them in its emitter's `unsupported`
  group, so a document with a nested view definition parsed and then could not be formatted.
  **AST version 159 -> 160.**

- **A declared `interface` usage with no typing parses.** `InterfaceUsageDeclaration`'s
  `UsageDeclaration` makes the `: Type` optional and its `( 'connect' InterfacePart )?` optional
  too, but the parser reached a name only through the typed spelling or the `connect` spelling.
  `interface i;` and `interface i { ... }` left the name unconsumed, the body parser then failed
  on it, and the whole member went to recovery -- while `interface i : I { ... }` parsed.
  **AST version 158 -> 159.**

- **A `flow def` can be formatted.** `FlowDefinition = OccurrenceDefinitionPrefix ( 'flow' |
  'message' ) 'def' Definition` is a `DefinitionElement`, so it is legal at package level and in a
  part definition or part usage body. It parsed into a complete typed node in all three, and all
  three emitters reported it as an unsupported construct -- a document containing one parsed
  cleanly and then could not be emitted at all. Its body is a `DefinitionBody`, the same shape
  `emit_allocation_def` already wrote.

### Added

- **Two more `examples/` files round-trip.** `Simple Tests/TextualRepresentationTest.sysml` and
  `Metadata Examples/VerificationMetadataExample.sysml` are promoted into
  `EXAMPLES_ROUNDTRIP_PASS`: the first needed a textual representation to be dispatched in action
  and KerML type bodies at all, the second needed `@` metadata annotations to emit from the scopes
  that own them and a comment to keep the elements its `about` clause names.

- **A comment's `about` clause is parsed instead of scanned past.**
  `Comment = ( 'comment' Identification ( 'about' Annotation ( ',' Annotation )* )? )? …`, and the
  clause was skipped with `take_until("/*")` -- a raw substring search with no bound. It ran past
  the comment's own end, past the enclosing `}`, and through however many later declarations it
  took to reach a block comment, discarding every one of them with no diagnostic:
  `comment about` with no target consumed the `attribute mass;` after it, the closing brace, and
  the whole next `part def`. The annotated elements were dropped too, and so was a `locale` that
  followed them. `CommentAnnotation::about_targets` holds them as the qualified references they
  are, emission reproduces them, and an incomplete clause is a recovery node with an exact span
  that later siblings survive. Three checked-in spec fixtures get their annotated elements back.
  **AST version 157 -> 158.**

- **An `enum def` body keeps its annotating members instead of silently dropping them.**
  `EnumerationBody` is the one production that names the membership directly -- `';' | '{'
  ( ownedRelationship += AnnotatingMember | ownedRelationship += EnumerationUsageMember )* '}'` --
  and the body parser recognised `doc` and `comment` only to discard them: no node, no span, no
  diagnostic. `rep` and `@` were not recognised at all, and on any member it could not parse it
  ran to the closing brace and dropped everything in between, still with no diagnostic. A body
  with four annotating members and three values parsed clean and kept two values. It now goes
  through the shared brace-member routine, so annotating members are retained in authored order
  beside the values and a malformed member becomes an `Error` node with an exact span that later
  values survive. Documentation reappears in the checked-in library fixtures that had it --
  `RiskMetadata`, `15.10-Primitive Data Types`, `documentation_in_bodies`. `EnumerationBody` is
  now `Body<EnumerationBodyElement>` rather than `Body<EnumeratedValue>`, and the semantic
  projection names each member instead of the definition as a whole. **AST version 156 -> 157.**

- **Package bodies use the shared annotating family.** No new syntax -- this scope already
  accepted all four -- but its four variants collapse into `Annotating(AnnotatingMember)`, so the
  emitter, the projection and the traversal reach the production through one path here too. The
  per-production FIRST-set guards are kept: each alternative still dispatches under its own
  `PackageProduction` tag, so scope drift is still detected per alternative.

- **Requirement, case, constraint, calculation, view and rendering bodies accept the whole
  annotating production, and a KerML type body stops shredding a `rep`.** `RequirementBodyItem`
  extends `DefinitionBodyItem`, `CaseBodyItem` and `CalculationBodyItem` extend `ActionBodyItem`,
  and `ViewDefinitionBodyItem`/`ViewBodyItem` extend `DefinitionBodyItem`, so all nine scopes own
  the production; between them they accepted eight of the thirty-six alternative-scope pairs. The
  worst case was the KerML type body, which shares `CalcDefBodyElement`: `rep x language "text"
  /* … */` was not dispatched at all, and the fallback member parser broke it into four invented
  members -- `'rep'; x; 'language'; "text";` -- with no diagnostic, so the document parsed clean
  and formatted back as something else. A constraint or calculation body containing an `@`
  metadata annotation parsed but could not be formatted at all. **AST version 155 -> 156.**

- **Action, action-usage, state and control-node bodies accept the whole annotating production,
  and can emit it.** `ActionBodyItem` and `StateBodyItem` both start at `NonBehaviorBodyItem`,
  which reaches `AnnotatingElement` through `DefinitionMember`, so `comment /* ... */` belongs in
  all of them and was a parse error in all of them. The other three alternatives parsed but could
  not be formatted: `emit_action_def_body`, `emit_action_usage_body` and `emit_state_def_body`
  each reported a metadata annotation or a textual representation as an unsupported construct, so
  a document was parseable and unformattable at the same time. All four now go through the shared
  annotating emitter. Control-node bodies (`first`, `merge`, `decide`, `join`, `fork`) inherit the
  change with the action-body member set they already share. **AST version 154 -> 155.**

- **Eleven structural body scopes accept the whole annotating production.** Part, attribute, port,
  connection, interface and occurrence definitions, port, interface and perform usages, KerML
  feature bodies, and metadata bodies each admitted documentation and nothing else -- or, for part
  definitions, everything but a textual representation -- while the grammar reaches
  `AnnotatingElement` in all of them through `DefinitionBodyItem -> DefinitionMember ->
  DefinitionElement` (`NonFeatureMember -> MemberElement` on the KerML side). They now carry
  `Annotating(AnnotatingMember)` and dispatch through the one parser, so `comment`, `rep` and the
  `@` metadata spelling parse, emit and traverse identically wherever the production is legal. The
  derived evidence is `planning/annotating-member-matrix.md`. **AST version 153 -> 154.**

- **A comment's keyword span is validated on deserialization.** `comment` is optional in the
  production and its presence is the only thing separating a member from a bare block comment,
  which reparses as trivia and disappears -- so emission reads the span, and a wire document could
  redirect it at another comment's keyword and silently change what the document says. It is now
  checked like a delimiter: it must slice to `comment`, and it must lie inside the comment that
  owns it rather than merely inside the enclosing declaration.

### Removed

- **`DefinitionBodyElement::Doc`, which the parser could not build.** Documentation in a flow,
  allocation or message body has always arrived as
  `OccurrenceMember(OccurrenceBodyElement::Doc)`; the sibling variant had no construction site
  anywhere, so it was an unreachable state in a public enum and a second representation of the
  same syntactic fact.

### Fixed

- **An anonymous connection definition no longer emits a doubled space.** The trailing space was
  written with the `connection def` keyword rather than with the identification, so
  `#derivation connection { ... }` formatted as `#derivation connection def  {`.

- **Two adjacent comment members no longer fuse into one.** A comment's optional `locale`
  lookahead skipped block comments as trivia, so it walked past the member's own body and found
  the *next* member's `locale`: `comment named /* two */` followed by `locale "en_US" /* three */`
  parsed as a single comment named `named`, in locale `en_US`, whose text was ` three `. The
  second member's text was discarded with no diagnostic. `doc_comment` had the identical
  lookahead and is fixed with it.

- **An action-body `ref` declaration keeps its kind keyword, multiplicity and `:>` clause.**
  `action_ref_decl_inner` parsed the `action` keyword and the multiplicity only to discard them,
  never parsed a subsetting clause at all, and ended with a skip-to-terminator that swallowed
  whatever was left -- so `derived ref action deferred : ActionUsage :> Metadata::metadataItems;`
  formatted back as `derived ref deferred : ActionUsage;`. **AST version 152 -> 153.**

### Changed

- **An empty part-usage brace body formats as `{}`.** `emit_ref_decl` already wrote that form for
  the same `Body<PartUsageBodyElement>`, so `part p {}` and the `ref x {}` beside it disagreed.

- **A `connect` statement projects its body.** It was a bare `(connect)` marker, so no snapshot
  could show that the body holds members -- which is how the missing member set stayed invisible.

- **A calculation definition projects its body.** It was a bare `(calc-def)` marker, so no
  snapshot could show whether a calculation body member survived parsing -- which is how the
  shredding above stayed invisible. Action members reuse the exhaustive `ActionDefBodyElement`
  writer rather than restating it.

- **A package-level part usage projects its typing and its body.** It was a bare `(part-usage)`
  marker, so a snapshot could not show any member of `part p { ... }` written at package level,
  and the usage's own type reference never appeared in the projection's reference table.
  `PartUsageBody` and `RefBody` are both `Body<PartUsageBodyElement>`, so the exhaustive element
  match that ref bodies already used covers this scope unchanged -- nothing called it. 112 fixtures
  gain body detail; the reference tables renumber because the table is built from what the
  projection reaches, in the order it reaches it.

- **Ref and attribute usage projections name the `RefPrefix` chain.** The semantic projection
  recorded neither `derived`/`abstract`/`variation`/`constant` nor the direction, so a snapshot
  could not distinguish `derived abstract constant ref attribute x` from a bare `attribute x`,
  and the fields added for those keywords had no structural coverage at all.

- **Body expressions accept undirected parameters, leading documentation, and parameter bodies.**
  `vertices->exists{p2 : Point; ...}` (`sysml.library/Domain Libraries/Geometry/ShapeItems.sysml`)
  declares an undirected parameter, which the grammar allows and the parser required a direction
  for; `alternatives->minimize { doc /* ... */ ... }` opens with documentation; and
  `selectOne {in ref a { doc /* ... */ } ...}` terminates a parameter with its own documented
  body instead of `;` (both `TradeStudies.sysml`). `CollectionOperatorParameter::direction`
  became optional and its `semicolon_span` became a typed `terminator`.
- **`abstract calc` keeps its keyword and its `:>` clause.** `CalcUsage` had neither field, so
  `abstract calc subcalculations : Calculation :> calculations, subactions { ... }`
  (Systems Library `Calculations.sysml`) emitted as `calc subcalculations : Calculation`.
  **AST version 151 -> 152.**

- **Calc usages take the `RefPrefix` and are requirement-body members.** `in calc eval :
  EvaluationFunction { ... }` (`sysml.library/Domain Libraries/Analysis/TradeStudies.sysml:61`)
  had no arm in requirement bodies, and `calc_usage` parsed neither the direction nor `abstract`
  -- `CalcUsage::direction` existed but nothing ever populated it, and the `abstract` keyword was
  consumed and dropped. Both now come from the shared `ref_prefix`.
  **AST version 150 -> 151.**

- **Occurrence bodies accept directed occurrence usages and connection usages.**
  `directed_occurrence_usage` was dispatched only in action bodies, and it required the
  `occurrence` keyword immediately after the direction, so `in event occurrence sourceEvent [1]
  default that.sourceEvent;` (`sysml.library/Systems Library/Flows.sysml`) failed twice over.
  `connection :HappensDuring connect sourceEvent to [1] self;` had no arm in this scope either.
- **Concern usages are requirement-body members, and keep their `abstract` and multiplicity.**
  `abstract concern concerns[0..*] :> concernChecks { ... }` (`Requirements.sysml`) was only
  reachable at package level, and `ConcernUsage` had no field for either the keyword or the
  multiplicity, both of which the parser consumed and discarded. **AST version 149 -> 150.**

- **A brace-bodied `require` / `assume` member is a constraint-body member.** The constraint body's
  terminal arm falls through to `expression`, which read `require viewpointSatisfactions` as an
  expression and then could not account for the `{` that followed
  (`sysml.library/Systems Library/Views.sysml:43`). A typed arm now precedes it.
- **Part usage bodies accept bare end declarations.** `ref :>> outgoingTransfersFromSelf :> ...
  { end ref source; end ref target; }` (`Ports.sysml:37`) puts connector ends in a usage body;
  occurrence bodies already modelled the member, part usage bodies did not.
  **AST version 148 -> 149.**

- **View definition bodies accept viewpoint usages and `satisfy requirement ... by ...`.** Both
  are parsed by the same productions package and part bodies already dispatch; this scope had no
  arm for them (`sysml.library/Systems Library/Views.sysml`).
- **`abstract view def` and `abstract rendering def` keep the keyword.** `ViewDef` and
  `RenderingDef` had no `is_abstract` field, so the definition prefix parser produced the flag
  and emission dropped it. **AST version 147 -> 148.**
- **A subject declaration accepts a multiplicity before a trailing `:>>`.** `subject subj :
  View[1] :>> RequirementCheck::subj;` (`Views.sysml`) failed because the redefinition was
  parsed first and the `[1]` blocked it. Emission also placed the multiplicity after the
  redefinition target, where it would reparse as the *target's* multiplicity; it now precedes
  the clause, as authored.
- **A connection end may be declared by name alone.** `end ref source;` (`Ports.sysml`) has no
  typing, reference subsetting or nested usage, and every branch of `end_decl` required one of
  those.

- **Nested case usages are members of case-family bodies, and keep their declaration tail.**
  `abstract case subcases : Case[0..*] :> cases, subcalculations { ... }` (`sysml.library/Systems
  Library/Cases.sysml:56`) and its `use case` / `verification` siblings had no member arm in these
  bodies, so they were recovered text. Worse, the parsers that did handle them elsewhere ran
  `usage_header` and then skipped to the body with `take_until_terminator`, discarding the
  multiplicity and, for `UseCaseUsage`, the subsets targets. All three now parse a real feature
  usage header; `CaseUsage`, `VerificationCaseUsage` and `UseCaseUsage` gained the fields to
  hold it. `Simple Tests/VerificationTest.sysml` round-trips as a result.
  **AST version 146 -> 147.**

- **A `return` declaration keeps a `:>>` clause written after its type.** `return verdict :
  VerdictKind :>> result;` (`sysml.library/Systems Library/VerificationCases.sysml:22`) only had
  a path for the leading anonymous form (`return :>> result;`), where the target stands in for
  the declaration name; a trailing clause on a named declaration was recovered text.
  `CaseReturnDecl` gained a `redefines` field, and the semantic projection shows it, so a
  regression that dropped it would be visible in the AST rather than only in the emitted string.
  **AST version 145 -> 146.**

- **Two more members that had nowhere to go.** `RefDeclKind` gained `case` and `verification`
  (`ref case self : Case :>> Calculation::self;`, `sysml.library/Systems Library/Cases.sysml`),
  matched after the two-word `use case` keyword so that form still wins. Part usage bodies gained
  the `InOutDecl` member that port and action bodies already had, so the keyword-less `in :>>
  MessageTransfer::payload, MessageAction::payload;` inside a `ref` body
  (`Actions.sysml`) is structured rather than an unexpected keyword. **AST version 144 -> 145.**

- **The `in`/`out`/`inout` direction is part of the shared `RefPrefix`.** BNF
  `RefPrefix = FeatureDirection? 'derived'? ('abstract' | 'variation')? 'constant'?` puts the
  direction first, but it was parsed ad hoc by a few callers, so `in ref alternatives :
  Anything[1..*] { ... }` (`sysml.library/Domain Libraries/Analysis/TradeStudies.sysml`) had no
  path in the scopes that had not hand-rolled one. It is now a slot of the shared prefix, and
  `RefDecl` finally records it instead of hardcoding `None`. One consequence: `out attribute
  :>> a_out : T = v;` is now the `AttributeUsage` its `attribute` keyword says it is, carrying
  the direction on `AttributeUsage::direction`, rather than an `InOutDecl`; the keyword-less
  `in x : Real;` is still an `InOutDecl`.

- **Occurrence-style definition bodies no longer swallow members behind a visibility prefix.**
  `DefinitionBody` -- shared by `flow def`, `occurrence def`, `allocation def` and the rest --
  tried its opaque unsupported-member capture *before* the structured dispatch, the reverse of
  every other body. Any member starting with `private`, `ref`, `abstract`, `in` or `connection`
  was captured whole even when the parser directly below handled it, so `private attribute
  seBeforeNum : Natural[1] = ...;` (`sysml.library/Systems Library/Flows.sysml`) was
  unsupported grammar while the same line without `private` parsed. These bodies also now
  dispatch `ref` members. **AST version 143 -> 144.**

- **`ref` members are accepted in every body whose grammar allows them.** Five scopes never
  dispatched `connector::ref_decl` at all -- port definitions, requirement definitions, view
  definitions, rendering definitions and view usages -- so `ref self : Port :>> Object::self;`
  (`sysml.library/Systems Library/Ports.sysml`) and its siblings were captured as unsupported
  grammar even though the same member parsed one scope over. `RefDeclKind` also gained the
  `concern`, `viewpoint`, `rendering`, `view` and `action` keywords, each from a library line
  that previously had nowhere to go. **AST version 142 -> 143.**

- **The `RefPrefix` modifier chain is accepted on every usage that allows it.** BNF `RefPrefix
  = 'derived'? ('abstract' | 'variation')? 'constant'?` may precede any usage keyword, but each
  parser had hand-rolled whichever subset it happened to need, so a legal prefix was a parse gap
  in the scopes that had not adopted it. `derived ref item receiverArgument : Expression[0..1]
  subsets Metadata::metadataItems;` (`sysml.library/Systems Library/SysML.sysml`) and every one
  of its 190 siblings fell through to unsupported-grammar capture. The chain is now parsed in
  one place (`parser::usage::ref_prefix`) and used by all four `RefDecl` parsers plus
  `item_usage` and `attribute_usage`. `RefDecl` and `ItemUsage` gained `is_derived`,
  `usage_prefix` and `is_constant` to hold it; `ItemUsage::is_abstract` became `usage_prefix`,
  which can also represent the `variation` alternative. **AST version 141 -> 142.**
- **A repeated specialization clause keeps every target.** Writing a subsetting-family clause
  kind twice in one header (`subsets parameter, usage subsets Metadata::metadataItems`) kept
  only the last clause, dropping the earlier targets with no diagnostic. Repeated clauses now
  accumulate into the one relationship they describe, and its span covers every authored
  fragment.
- **The `abstract` prefix on a `ref` declaration survives emission.** It was parsed and
  discarded because `RefDecl` had nowhere to put it, so `abstract ref :>> trailerHitch[1];`
  formatted as `ref :>> trailerHitch;`.
- **One emission order for the `RefPrefix` keywords.** The part, port and attribute emitters
  each spelled the chain inline and had drifted into three different orders, so `derived
  abstract x` could come back out as `abstract derived x`.

### Added

- **`ast::Body<E>`, one container for every declaration body.** Twenty-seven per-family body
  enums -- `PackageBody`, `PartDefBody`, `ActionDefBody`, and the rest -- were the same two
  alternatives written out again for each scope: `;` or `{ member* }`. They are now type
  aliases for one generic container, so the shape is stated once while the member set stays
  typed per scope: `Body<PartDefBodyElement>` and `Body<ActionDefBodyElement>` remain different
  types and a member still cannot appear in a scope whose grammar does not accept it. The
  container carries shared accessors (`is_semicolon`, `braced_elements`, `members`), and
  `braced_elements` returns `None` for a semicolon body so the `;`/`{}` distinction stays
  visible rather than flattening to an empty list.
- **One owning AST traversal boundary: `ast::visit`.** `ast::visit::Visitor` (borrowing) and
  `ast::visit::mutable::VisitorMut` (in-place transformation) cover every node reachable from
  `RootNamespace`. Both expand from a single inventory that destructures every struct without
  `..` and matches every enum without `_`, so a new field or variant is a compile error at the
  traversal until a deliberate decision is made about it -- and neither traversal direction can
  drift from the other. Consumers implement only the node kinds they have a rule for; the
  default methods walk children.

### Added

- **Body delimiters are retained.** `Body::Semicolon` keeps the `;` span and `Body::Brace` keeps
  both brace spans, captured where the parser consumes them rather than recomputed. The one
  hand-rolled reconstruction of those positions (arithmetic over consumed lengths, in the
  `first`/`merge` body) is gone, and the shared brace-member routine now returns the delimiters
  along with the members, so no scope has to consume `{` and `}` correctly on its own. There is
  Deserialization validates them against the tree, not just against themselves: a delimiter must
  slice to the token it claims, lie inside the declaration that owns it, and -- for a brace pair --
  wrap that body's own members in order. Pointing a body's delimiters at another well-formed
  `{ ... }` pair elsewhere in the document is therefore rejected. The traversal grew `enter_node`
  and `leave_node` hooks so a consumer can tell which declaration it is inside. Both alternatives require an authored token, so the container cannot represent a
  declaration with no body at all; the two places that accept one -- a `#Name` metadata keyword
  used as a prefix, and an action usage whose terminator is inferred -- hold `Option<Body<_>>`,
  which confines that state to them instead of offering it to every scope. There is deliberately
  no state for a missing closing brace: an unterminated body does not currently
  produce a body at all -- the enclosing declaration becomes a recovery node -- so a typed close
  outcome would be an unreachable variant until recovery can retain the members it read.
- **`ast::AnnotatingMember`, the grammar's annotating production as one type.** `AnnotatingElement
  = Comment | Documentation | TextualRepresentation | MetadataFeature` is a single production in
  both the KerML and SysML grammars, so the scopes that accept all of it -- relationship bodies
  and `ref` bodies -- now hold one `Annotating(AnnotatingMember)` variant instead of four parallel
  ones. One parser dispatches the production, one emitter renders it, and a `ref` body reuses both
  directly rather than translating relationship-body members into its own. Scopes that accept only
  part of the production keep their own variants until the parser supports the rest, so the type
  never claims coverage the parser lacks. `#Name` prefix metadata stays separate: it is
  `PrefixMetadataMember`, a prefix on a declaration rather than a body member.

### Changed

- **`ref` declarations project their structure in semantic snapshots.** Every scope rendered one
  as a bare `(ref)` marker, so the snapshot could not show which members a `ref` body held, in what
  order, or with what typing -- the invariant that one `ref` body parser exists to guarantee. One
  projection now serves every owner, recursing into nested `ref` declarations, and reference
  labels appear for the identities inside them, which were previously absent from the snapshot's
  reference list entirely.

### Fixed

- **AST equality compares authored syntax that emission depends on.** Three hand-written
  `PartialEq` impls excluded fields that are not provenance: `AttributeUsage` ignored the `ref` and
  `abstract` prefixes, `RefDecl` ignored its direction, and `TypingRelationship` ignored whether the
  author wrote `:>` or `specializes`. All three drive emitted output, so a formatter that dropped or
  swapped one would have passed every whole-AST comparison in the suite -- including the round-trip
  tests whose purpose is to catch exactly that. Span exclusion is unchanged: position is still not
  identity.
- **A constraint body accepts a feature declaration.** `constraint c { mass : Real; }` parsed
  `mass` as a bare expression and left `: Real;` for recovery, which the opaque capture then hid.
  A constraint definition body is a `DefinitionBody`, so it owns usages as well as the constraint
  expression. Two more release examples now round-trip: `Analysis Examples/Dynamics.sysml` and
  `Simple Tests/ConstraintTest.sysml`.
- **A redundant `;` between body members is separator punctuation.** It reached the member parser
  and was reported as unrecognized content; it is now consumed where members are collected.
- **An import with a braced body could not be serialized.** Its target span ran past the reference
  to wherever suffix parsing stopped, swallowing the whitespace before `{`, so the document failed
  the crate's own provenance validation -- `15_10_primitive_data_types` in the snapshot corpus was
  one. The target now ends at its last authored token. A new corpus test serializes and
  round-trips every snapshot document, so provenance is checked against every construct the parser
  handles rather than a handful of fixtures.
- **Emission no longer invents a `;` for a body that was never written.** A `#Name` prefix on a
  declaration and an action usage whose terminator the parser infers both stored their absent body
  as the semicolon form, so formatting wrote a `;` the author never typed -- splitting
  `#situation x : T;` into two members and `action a accept M via v;` into a member plus a stray
  clause. `MetadataKeywordUsage::body` and `ActionUsage::body` are now `Option`, keeping "no body
  was written" distinct from "a semicolon was written" without adding that state to every scope.
- **The brace-less `if` branch keeps its authored spelling.** `if x then y;` was stored as a
  one-member brace body and re-emitted as `if x  { then y; }` -- braces the author never wrote,
  plus a doubled space. `ActionBranchBody` distinguishes the two spellings the grammar offers, so
  each is emitted as authored.
- **A `ref` body no longer depends on which declaration owns it.** `UsageBody = DefinitionBody`
  (SysML 8.2.2.6.2), so a `ref` body holds the general usage-member set wherever it appears -- but
  five parsers built one, each accepting its own member grammar and wrapping the result in a
  per-owner variant, so `RefBodyElement` recorded which parser had run rather than what the grammar
  allows. There is now one parser. A connection-owned `ref` body gains the usage members it was
  rejecting (`assert constraint { ... }` in `john_individual_example` parses instead of reporting
  `unexpected keyword 'assert' in ref usage body`), and part-, action-, and state-owned `ref`
  bodies can be emitted at all -- their members previously failed emission as unsupported
  constructs. Recovery diagnostics still name the `ref` body scope.
- **Comment and textual-representation members now parse in usage bodies.** The general
  usage-member scope accepted only two of the four annotating alternatives, so `comment /* ... */`
  and `rep x language "..." /* ... */` were rejected inside a `part p { ... }` body even though the
  grammar admits the whole `AnnotatingElement` production wherever a definition body is legal. It
  now uses [`AnnotatingMember`], which brings all four. `#Name` prefix metadata stays a separate
  member, as the grammar has it.
- **An anonymous `comment` member survives format and reparse.** `CommentAnnotation` did not record
  whether the optional `comment` keyword was authored, so emission omitted it whenever the member
  had no name or locale -- and a bare `/* ... */` reparses as trivia, losing the member. The
  keyword's span is now retained and reproduced. The keyword-less spelling
  (`locale "en" /* ... */`) is no longer given a keyword it never had, either.
- **A `rep` member now emits from every scope that accepts one.** Three copies of the same match
  handled annotating members in relationship bodies and disagreed: a textual representation
  emitted from an import body but failed as an unsupported construct from alias, dependency, and
  `connect` bodies, so whether a document could be formatted depended on which construct owned the
  body. One production now means one emitter.

### Removed

- **`Other(String)` is gone from every body scope.** Eleven scopes carried a member that held a
  copy of the source with no span, no structure, and -- deliberately -- no diagnostic. It fired
  along two different paths, and both were backwards: unrecognized text was swallowed silently
  while *recognized* keywords got a diagnostic, and one path decided by sniffing the raw text for
  `:>>` or a leading `ref`/`abstract`/`return`. Content the scope cannot parse is now a recovery
  node with its authored span and a report; a spec-valid member the scope does not model is an
  explicit `Unsupported` node carrying a warning. The two states stay distinct, and each exists
  only in the scopes that can produce it. `capture_opaque_member` and `OpacityKind::Other` are
  removed with the last producer.

- **Two opaque body-member fallbacks the parser cannot produce.** `PartDefBodyElement::Other`
  and `OccurrenceBodyElement::Other` retained unrecognized member text as a string, but no
  parser path constructed either one: recovery in those scopes already produces a malformed or
  unsupported node with its authored span. The variants only widened the type -- and its
  deserialized contract -- with a state that could not occur, so the emitter and opacity report
  carried policy for it, and two integration tests asserted members had not "degraded" into it.
  Removing them makes that guarantee structural. Token-level `BinaryOperator::Other` and
  `UnaryOperator::Other` are deliberately kept: they classify an authored operator spelling and
  back a total `from_token` constructor, which is narrowly scoped opaque syntax rather than an
  untyped scope member.

### Changed

- **`PARSE_AST_VERSION` is now 141.** `Body` carries its delimiters: `Semicolon` holds the `;`
  span, `Brace` holds both brace spans, and a new `Absent` variant covers a declaration that
  never had a body to write. `IfStmt`'s branches become `ActionBranchBody`. `RefBodyElement` is
  removed: `RefBody` is now
  `Body<PartUsageBodyElement>`, the usage-member set the grammar gives it. `CommentAnnotation`
  gains `keyword_span`, and
  `PartUsageBodyElement` replaces its `Doc` and `MetadataAnnotation` variants with `Annotating`.
  Relationship and `ref` body elements replace their `Doc`,
  `Comment`, `TextualRep`, and `MetadataAnnotation` variants with a single `Annotating` variant
  wrapping [`AnnotatingMember`]. `EnumerationBody`'s brace members move from `values` to
  `elements`, matching every other body. That is the only wire change from the body-container
  work: the shared container keeps the variant and field names the other twenty-six bodies
  already used, so their serialized shape is unchanged. Two duplicate container names collapse
  into the type they were always equal to -- the public `RequireConstraintBody` and a
  parser-internal `StructuredConstraintBody`, both `Body<ConstraintDefBodyElement>`, are now
  `ConstraintDefBody`, which also removes two conversion functions that existed only to move
  members between identical types.
- **Whole-tree walks now go through `ast::visit` instead of hand-maintained recursion.** Test
  span normalization (`RootNamespace::normalize_for_test_comparison`), recovery-diagnostic
  collection, deserialization provenance validation, and qualified-reference-identity
  validation were four independent traversals -- roughly 4,700 lines -- that each had to be
  edited when a member could appear somewhere new, and each of which could silently miss a
  scope. They are now four small policies over the shared traversal (under 300 lines in total), with
  identical diagnostics across the snapshot and fixture corpus. Reference-identity validation
  in particular no longer routes through a no-output `serde::Serializer`; it is a typed visit.
- **`RootNamespace::normalize_for_test_comparison` now erases every span in the tree** rather
  than the subset the hand-written copy happened to reach, and it preserves whether an optional
  span was authored at all. Whether a construct recorded a `language` clause or a declaration
  name is grammar and still compares; where it was authored is provenance and does not.

### Fixed

- **Recovered text is no longer dropped when formatting eight recovery forms.** Malformed
  package-body, state-body, and requirement-body members, and root-level recovery, wrapped
  their `ParseErrorNode` in a `Span::dummy()` sentinel while the enclosing member node held the
  real span, so the emitter had no slice to stream and silently omitted the authored text.
  Those nodes now carry their exact authored span, and formatting a recovered document emits
  the malformed slice at its tree position.

- **`PARSE_AST_VERSION` is now 135.** `StateDefBodyElement` gains `AttributeUsage`,
  `ActionUsage`, `SuccessionUsage`, and `AssertConstraint` variants: the Systems Library's
  `States.sysml` state-body members (`attribute :>> isTriggerDuring;`, `action :>> subactions
  :> middle { ... }`, `succession stateSequencing first [0..1] exclusiveStates then [0..1]
  exclusiveStates { ... }`, `assert constraint { ... }`) now dispatch to their existing typed
  productions instead of opaque recovery (spec42 gap 42, state-def half). `action_usage`
  additionally accepts a leading `:>`/`:>>` specialization clause standing in for the name
  (mirroring `attribute_usage`'s prefix heads), which also fixes the same form inside
  part/action bodies. Emitters no longer print a double space in anonymous `action {`/`action
  :>>`/`assert constraint {` spellings; five more release example files roundtrip.
- **`PARSE_AST_VERSION` is now 134.** `EntryAction`/`DoAction`/`ExitAction` gain
  `declared_name`/`type_name`/`redefines` for declaring a *new* nested action (`entry action
  entryAction :>> 'entry';`, `do action doAction : Action :>> 'do';`, Systems Library
  `States.sysml`) and an `effect: Option<TransitionEffect>` for `assign`/`send`/`accept`
  effects written directly under the keyword (`entry assign counter.count := 0;`), mirroring
  `Transition::effect` (spec42 gap 43). The reference form keeps `action_reference`.
- **`PARSE_AST_VERSION` is now 133.** `AttributeBodyElement` gains `Bind`, `Connection`,
  `CalcDef`, `CalcUsage`, and `ConstraintUsage` variants: named/multiplicity-qualified binding
  members, named/typed connection usages, nested calcs, and plain (non-`assert`) constraints
  inside attribute/item-shaped bodies now dispatch to their existing typed productions instead
  of opaque capture (Geometry `ShapeItems.sysml`, `Time.sysml`, `Items.sysml`; spec42 gap
  49a). `constraint_usage` additionally accepts the anonymous body-only form
  (`constraint { expr }`).
- **`PARSE_AST_VERSION` is now 132.** Use-case-family and variant member widening (spec42 gaps
  44/45/46): `VariantTypedUsage` gains a `Requirement` kind (`variant requirement r1;`);
  `UseCaseDefBodyElement` gains `InOutDecl` for the directed parameter shorthand (`in scenario
  = cityScenario;`); `ActorUsage.type_name` becomes optional for the bare untyped actor form
  (`actor environment;`, `actor passenger [0..4];`, OMG spec Annex A). `InOutDecl` additionally
  gains a typed `subsets` clause: the authored `:>` spelling on a directed parameter (`out
  voltage :> ISQ::electricPotential = ...;`) is retained as a subsetting relationship instead
  of being silently folded into `type_name`; `ConstraintDefBodyElement::InOutDecl` is boxed
  (wire-format neutral).
- **`PARSE_AST_VERSION` is now 131.** The `[unit]` annotation now applies to parenthesized
  tuples, invocation/constructor results, and feature references in expression position
  (`(0, shape.width/2, 0)[source]`, the Domain Geometry coordinate-frame idiom; spec42 gap
  49c) via the existing `Expression::LiteralWithUnit` shape. Previously such brackets either
  failed the whole statement (inside argument lists) or were silently captured as a bogus
  declaration multiplicity after the value.
- **`PARSE_AST_VERSION` is now 130.** The bare `:>>`/`:>` shorthand (no `attribute` keyword)
  and its metadata-body twin accept comma-separated multi-target lists like every other
  redefinition/subsets clause (`SI.kerml`'s `kelvin`; spec42 gap 49b), and `ref` declarations
  no longer consume the `redefines`/`subsets`/`references`/`crosses` keyword spelling of a
  relationship clause as their declared name (`Items.kerml`; spec42 gap 49d). Anonymous
  attribute/ref declarations also stop emitting a double space / a fabricated `''` name.
- **`PARSE_AST_VERSION` is now 129.** The canonical anonymous flow shorthand `flow from <a> to
  <b>;` (and its `succession flow` sibling) no longer silently misparses the `from` keyword as
  the flow's declared name: such statements now produce `FlowUsage { name: None, .. }`, so
  cached parses from earlier versions are invalidated even though the serialized shape is
  unchanged (spec42 gap 47). Anonymous flows also emit the `from`-keyword spelling instead of
  the double-spaced endpoint shorthand.
- **`PARSE_AST_VERSION` is now 128.** `ExtendedDefinition` gains `has_def_keyword`: the bare
  `#<keyword>+ <Name> { ... }` extended-usage shorthand (no `def` keyword at all, e.g.
  `#clouddd ArrowheadCore { ... }`) now parses into the same typed node as its `def`-suffixed
  sibling instead of dropping the rest of the package body into unrecovered error-token
  consumption (spec42 gap 39). Keyword-led `#tag <member>` prefix shapes stay on
  `metadata_keyword_prefix`.
- **`PARSE_AST_VERSION` is now 127.** `KermlFeatureMember` and `KermlEndMember` gain an
  `is_const` prefix flag: `const end [1] feature a;` / `const end feature b;` (KerML
  association bodies) now attach the `const` keyword to the end/feature member instead of
  misparsing `const` as a dangling bare feature reference followed by an unrelated end member
  (spec42 gap 36).
- **`PARSE_AST_VERSION` is now 126.** `UseCaseDefBodyElement` gains a
  `Ref(Box<Node<RefDecl>>)` variant and `RefDeclKind` gains `UseCase`, so full `ref use case
  <name> : <Type> :>> <target>;` declarations inside use-case bodies (pervasive in Systems
  Library `UseCases.sysml`) parse into typed `RefDecl` nodes instead of spraying per-token
  error recovery; the bare `ref :>> target { ... }` shorthand keeps its dedicated
  `RefRedefinition` node (spec42 gap 34).
- **`PARSE_AST_VERSION` is now 125.** `SubjectDecl` gains a `redefines:
  Option<Node<SubsettingRelationship>>` clause (`subject subj :>> Case::subj;`, and the
  anonymous type-less `subject :>> vehicle = vehicle_large;`) and its `value` widens from a
  bare `=`-only `Expression` to the shared `FeatureValue` clause, adding the `default`-keyword
  spelling (`subject generateTorque default engine1.generateTorque;`, OMG spec Annex A;
  spec42 gap 35). Subject emission no longer prints a double space for anonymous subjects.
- **`PARSE_AST_VERSION` is now 124.** `RelationshipBodyElement` gains a
  `KermlFeature(Box<Node<KermlFeatureMember>>)` variant: braced `RelationshipBody` forms
  (dependency/alias/relationship-statement bodies) now own feature members (`dependency z to
  x, y { feature e; }`) per the BNF's `ownedRelatedElement`, instead of dropping the whole
  bodied statement to error recovery (spec42 gap 37). Ref bodies keep the annotation-only
  subset.
- **`PARSE_AST_VERSION` is now 123.** `PartDefBodyElement`, `PartUsageBodyElement`, and
  `AttributeBodyElement` gain a `KermlClassifier(Box<Node<KermlClassifierDecl>>)` variant so
  KerML classifier-keyword declarations (`struct`, `classifier`, `datatype`, `assoc`,
  `behavior`, ...) nested inside part/attribute-shaped bodies parse into the same typed node
  they already get at package scope instead of falling to error recovery (spec42 gap 38;
  `class` keeps its dedicated `ClassDef` shape).
- **`PARSE_AST_VERSION` is now 122.** The opaque `ActionBodyDecl` node (an unparsed
  keyword + text blob for `attribute`/`calc`/`event` declarations and nested `action def`s in
  action bodies) is retired: `ActionDefBodyElement`/`ActionUsageBodyElement` lose their `Decl`
  variant and gain typed `AttributeUsage`, `CalcUsage`, and `ActionDef` variants, with `event`
  forms dispatching through the existing typed `OccurrenceUsage` (spec42 gap 33).
  `OpacityKind::ActionBodyDecl` is removed alongside. `OccurrenceUsage` additionally accepts a
  multiplicity authored between the name and the typing (`event occurrence
  zeroCrossingEvents[0..*] : ZeroCrossingEventDef`), per the BNF's declaration ordering.
- **`PARSE_AST_VERSION` is now 121.** `AllocationUsage` and `FlowUsage` gain
  `subsets`/`redefines` (previously parsed by the shared usage header and discarded) and typed
  connector ends: `source`/`target` and `from`/`to` are now
  `Option<Node<KermlConnectorEnd>>` (optional multiplicity + arena-backed feature chain +
  optional `::>`/`references` end-name split) instead of opaque `Expression` nodes, so the
  authored allocate end names (`allocate logical ::> torqueGenerator to physical ::>
  powerTrain`) are retained rather than discarded (spec42 gaps 27/28).
- **`PARSE_AST_VERSION` is now 120.** Typed-field gaps from the spec42 audit:
  `ThenTarget` gains a `Send(Box<Node<ActionUsage>>)` variant (`then send new S() to b;`,
  spec42 gap 30); `KermlFeatureMember` gains a `crosses` cross-subsetting clause (gap 32);
  `ViewpointUsage` gains `subsets`/`redefines` mirroring `ViewUsage` (gap 25); and
  `RequireConstraint` gains an arena-backed `target: Option<QualifiedReferenceId>` for the
  keyword-less reference shorthand `require <qualified.name>;` (`name` now only carries the
  `constraint`-keyword form's declared name; gap 29).
- **`PARSE_AST_VERSION` is now 119.** Package-level KerML declarations are unified onto their
  typed nodes (spec42 gaps 13/14/22/23):
  - New `KermlRelationshipDecl` (`PackageBodyElement::KermlRelationship`) models the KerML
    explicit relationship declarations (BNF §8.2.4): `subtype`/`subclassifier`/`typing`/
    `subset`/`redefinition` with an optional `specialization <ident>` (or doubled-keyword)
    prefix, `disjoining? disjoint a from b`, `inverting? inverse a of b`, and `featuring (I
    of)? a by b`, each with the annotation-only `RelationshipBody`.
  - `KermlClassifierKeyword` gains `Type` (`type UnionType unions A, B;`) and the spelled-out
    `Association`; `subclassifier` moved from the classifier keywords to the relationship
    family (it declares a relationship, not a classifier). `KermlTypeRelationshipKeyword`
    gains `Differences`.
  - Bare forward declarations of classifier keywords (`classifier X;`, `datatype D;`, ...)
    now parse as `KermlClassifierDecl` with a `;` body -- a resolvable named declaration --
    instead of the span-only `KermlBareDeclaration`.
  - Plain `feature`-keyword package members route through `KermlFeatureMember`; the
    superseded `DefaultReferenceUsage`-shaped `feature_usage_member` production and its
    `FeatureBodyElement::Expr`/`ExprMember`/`ExprMemberElement` machinery are removed
    (`expr s { ... }` members parse as feature members of kind `expr`).
  - Keyword-less implicit-feature package members parse (`causeA;`, `y = expr;`,
    `z : Type;`) as `DefaultReferenceUsage`; bare *reserved keywords* (`then;`) still get
    their targeted recovery diagnostic.
  - Expression grammar: KerML dot shorthands `x.{...}` (collect) and `x.?{...}` (select)
    parse as `CollectionOp` with a new authored-spelling `dot_shorthand` flag.
- **`PARSE_AST_VERSION` is now 118.** KerML type-body members reach attribute-shaped bodies
  (the body grammar `class_def`'s KerML `class`/`struct`/`datatype` definitions share with
  SysML attribute/item bodies): `AttributeBodyElement` gains `KermlFeature`, `Invariant`,
  `KermlConnector`, and nested `ClassDef` variants, so `feature x : Natural[1];`, `member
  feature ...`, `composite feature ... subsets ...`, `portion feature all ...`, `var x : T;`,
  `step`/`expr`/`bool` kinds, `inv name { ... }`, `connector a ::> a.x to b;`, and nested
  `class` definitions parse instead of `unrecognized_declaration_in_scope` (spec42 gaps
  15/16/17/18/19/21/24). Package bodies gain a `PackageBodyElement::KermlConnector` member
  (`connector a2 from x.s to y.t;`, spec42 gap 16); connector ends accept the `::>` operator
  spelling and an end-name-led binary shorthand; `InOutDecl` gains `is_var` (`out var y1;`,
  spec42 gap 18). Resolves the `connector all` fixture wholesale.
- **`PARSE_AST_VERSION` is now 117.** `TypingRelationship` gains a `spelling:
  TypingSpelling` field recording whether the author wrote the symbolic operator (`:`/`:>`) or
  the keyword form (`specializes`, `defined by`, `typed by`), and emission renders the authored
  spelling instead of canonicalizing everything to the operator — `function abs specializes
  ComplexFunctions::abs` now round-trips as written. Equality ignores the field (like spans):
  `specializes B` and `:> B` name the same relationship; the spelling is provenance.
- **`PARSE_AST_VERSION` is now 116.** Calc/type bodies no longer swallow unmodeled members as
  diagnostic-silent opaque `Other(...)` captures: `CalcDefBodyElement::Other` is removed, every
  unparseable member becomes an explicit recovery node with a `recovered_calc_body_element`
  diagnostic, and the ~90 library members the swallow was hiding are structurally implemented:
  - New type-body members: `KermlConnectorMember` (`connector :Type from [1] self to [1]
    this;`, named/`all`/`from`-less forms, `references` end chains), `KermlBindingMember`
    (`binding [1] a = [1] b;`, named `of` form, bodies), `KermlSuccessionMember` (`succession
    [1] a then [*] b;`, `all`, named `first` form), `KermlEndMember` (`end name? [mult]?
    subsets? feature ...` cross features), plus `Import`, `Comment`, `AttributeUsage`,
    `AssertConstraint`, nested `KermlClassifier`, and keyword-less `DefaultReferenceUsage`
    binding members (named `private x: T[1] = ...;` and anonymous `:>> x = ... { ... }` with
    nested binding bodies via new `FeatureBodyElement::Binding`/`Doc` variants).
  - `KermlFeatureMember` gains `chains`, type relationship clauses (`unions`/`intersects`/
    `disjoint from`), an optional kind keyword (`portion redefines ... = ...;`), and an
    optional name; `ReturnDecl` gains `attribute`/`feature` kind keywords, an optional type
    (`return result [1..1];`), and merged multi-clause redefinitions;
    `DefaultReferenceUsage` gains a multiplicity.
  - Expression grammar: the KerML null-coalescing `??` operator
    (`BinaryOperator::NullCoalesce`), parenthesis-free collection-operator function references
    (`->reduce RealFunctions::'+'`), and a Range-operator lexing fix -- `1..4` previously
    mis-lexed `1.` as a real literal, so `(1..size(x))` only "parsed" as a bogus member access
    and plain ranges failed outright.
  - `CalcDefBodyElement::ReturnDecl` boxes its node (clippy `large_enum_variant`).
  The full-library scan stays at zero diagnostics with the swallow removed; the two tests that
  asserted the old silent-`Other` behavior now assert the explicit recovery contract.
- **`PARSE_AST_VERSION` is now 115.** `ViewUsage` retains its multiplicity on the named path
  (the shared usage header already parsed it and the named constructor discarded it) and gains
  `ordered`/`nonunique` multiplicity properties, so `view columnView[0..*] ordered { ... }`
  (Systems Library `Views.sysml`) no longer loses `[0..*] ordered` on formatting. Emission
  orders the clauses the way each form's parser reparses them (multiplicity after the target
  for the anonymous `:>>` form, before the trailing subsets clause for the named form).
- **`PARSE_AST_VERSION` is now 114.** Feature values gain a typed standalone KerML
  `BodyExpression` form and authored-operator fidelity: new `Expression::BodyExpr` models
  `{ parameters* result? }` as a primary expression (sharing `CollectionOperatorBody`'s shape),
  so the pin initializers `in whileTest default {true} { ... }` (Systems Library
  `Actions.sysml`) parse as typed values instead of being consumed opaquely and discarded by
  `in_out_decl`; `feature_value_part` accepts `{ ... }` after any value operator. `FeatureValue`
  gains `has_operator`, so the bare `default expr` / `default {expr}` spellings no longer emit
  a fabricated `= ` (`return : Real default sum0(...)` now round-trips byte-for-byte).
- **`PARSE_AST_VERSION` is now 113.** The remaining KerML declaration grammar used by the
  pinned `sysml.library` is structurally implemented; the layered conformance scorecard's L2
  claim now **passes for both the Systems Library and the full library** (94 files, zero
  diagnostics, zero `ExtendedLibraryDecl`/`KermlSemanticDecl`/`KermlFeatureDecl` fallback
  nodes). In detail:
  - `KermlClassifierDecl` covers `datatype`/`metaclass`/`struct`/`assoc`/`assoc struct`/
    `behavior`/`interaction`/`predicate`/`multiplicity`/`subclassifier`/`classifier`/`class`
    (plus `function` from 112), with `all` sufficiency, a post-name multiplicity, `:` typing
    for feature forms, and typed `disjoint from`/`unions`/`intersects` clauses
    (`KermlTypeRelationship`).
  - New `KermlFeatureMember` (calc/type-body and package scope) models `member`/`derived`/
    `abstract`/`composite`/`portion`/`var`/`end` prefixes, the `feature`/`step`/`expr`/`bool`
    kind keywords, `all`, leading or trailing redefinitions, multi-target typing, multiplicity
    with `ordered`/`nonunique`, subsets/redefines/references clauses, `inverse of`, values, and
    nested type bodies. New `KermlInvariantMember` models `inv (not)? name? { ... }` at both
    scopes.
  - `TypedParameterMember` gains `abstract`, the `calc`/`step` kinds, post-redefinition typing
    and multiplicity; `InOutDecl` accepts the anonymous typed form (`in : T[1];`), the
    spelled-out `redefines` operator, and typing/multiplicity trailing a redefinition.
  - `ReturnDecl` gains a `{ ... }` result body (`CalcDefBody`); `RefDecl` retains its kind
    keyword (`ref item scene : Scene;` no longer drops `item` on formatting) and
    `RefBodyElement` gains an `AttributeUsage` variant; part usage bodies dispatch kinded
    `ref item :>> a, b;` members; `DefaultReferenceUsage` accepts the anonymous leading
    `:>> target = expr;` binding.
  - Formatting quotes declared names that spell reserved keywords (`'in'`, `'ref'`,
    `'about'`), which previously re-emitted bare and could not reparse.
  - From 112 (folded in): `ExprMemberElement::ReturnDecl` boxes its node to keep the enum size
    bounded (wire format unchanged).
- **`PARSE_AST_VERSION` is now 112.** KerML `function` declarations parse as a structured
  `PackageBodyElement::KermlClassifier` node (`KermlClassifierDecl`: `abstract` prefix, keyword
  enum, identification, multi-target `specializes`/`:>` clause, calc-style body) instead of the
  opaque `KermlSemanticDecl` fallback, covering the Kernel Function Library. Supporting grammar:
  `ReturnDecl` gains `multiplicity`, `ordered`/`nonunique`, and a full `FeatureValue` value
  clause (`return : Real[1] = x;`, `return : Anything[0..*] ordered nonunique;`, `return : Real
  default …;`); new `CalcDefBodyElement::TypedParameter` models KerML kinded parameters
  (`in expr fn[0..*] { … }`, `in bool test = expr;`, `in feature clock : Clock[1] default
  localClock { … }`) whose bodies follow the calc-body member grammar; and `in_out_decl` rejects
  the `expr`/`bool`/`feature` kind keywords so those forms reach the kinded-parameter arm.
  Full-library diagnostics: 552 -> 250.
- **`PARSE_AST_VERSION` is now 111.** `ItemUsage` gains `is_abstract` (BNF `RefPrefix`,
  accepted by the parser for the first time), `subsets` (`:> objects`, previously parsed by the
  shared usage header and discarded), and `ordered`/`nonunique` multiplicity properties
  (previously skipped). Covers the package-level `abstract item items : Item[0..*] nonunique
  :> objects { ... }` declarations (Systems Library `Items.sysml`/`Metadata.sysml`) that
  previously fell through to the `ExtendedLibraryDecl` fallback. The shared
  `feature_usage_header` now captures its post-typing multiplicity and `ordered`/`nonunique`
  flags on `UsageHeader` instead of discarding them. The L2 Systems Library scorecard layer now
  passes: zero diagnostics and zero fallback nodes across all 21 files.
- **`PARSE_AST_VERSION` is now 110.** `RenderingUsage` retains its full declaration surface
  instead of discarding everything but the name and type: `is_abstract`, `multiplicity`,
  `ordered`/`nonunique`, `:>` subsets, `:>>` redefines, and a `ValuePart` feature value. The
  declaration name is optional (anonymous `rendering :>> subrenderings[0..*] =
  columnView.viewRendering;`, Systems Library `Views.sysml`), and
  `RenderingUsageBodyElement` gains a `Rendering(Box<Node<RenderingUsage>>)` variant so
  rendering usages can nest inside rendering usage bodies (`asElementTable`).
- **`PARSE_AST_VERSION` is now 109.** Connection/interface `ref` declaration bodies are now a
  structured member scope: `RefBodyElement` gains a `Ref(Box<Node<RefDecl>>)` variant for nested
  keyword-less `ref` declarations, and `connector::ref_decl` accepts a `MemberPrefix` visibility
  prefix (captured on `RefDecl::membership`) plus `nonunique`/`ordered` directly after the
  post-typing multiplicity (before further specialization clauses). Covers Systems Library
  `Interfaces.sysml`'s `ref port :>> participant : Port [2..*] nonunique ordered { protected ref
  thisParticipant :>> self; ... }`. Unrecognized members recover as
  `recovered_ref_body_element` ("ref usage body") instead of
  `recovered_relationship_body_element`. `RefDecl` gains `multiplicity`/`ordered`/`nonunique`
  (previously parsed and discarded by `connector::ref_decl`, so `[2..*] nonunique ordered` was
  dropped on formatting), `emit_ref_decl` emits typing before multiplicity before the
  subsetting-family clauses (the one order every `RefDecl` parser reparses), and
  `StateDefBodyElement::Ref` boxes its node to keep the enum size bounded.
- **`PARSE_AST_VERSION` is now 108.** Direction-prefixed parameter declarations (`InOutDecl`)
  now cover the full BNF `FeatureSpecializationPart`/`ValuePart` surface the Systems Library
  uses: the multiplicity clause may precede the typing (`in transitionLinkSource[1]:
  StateAction :>> ...`), `ordered`/`nonunique` multiplicity properties are retained as typed
  flags, a `:>>` redefinition (including comma-separated multi-target form) may trail a named
  declaration, the value clause is a full `FeatureValue` (`= expr` / `:= expr` /
  `default (=|:=)? expr`) instead of a bare `= expr` expression, and a `{ ... }` terminator
  body is retained as typed action-body elements instead of being consumed and discarded.
  `OccurrenceUsage` gains `direction: Option<InOut>` (BNF `RefPrefix`, e.g. `in occurrence
  terminatedOccurrence[1] { ... }`, dispatched in action bodies like directed `in item`/`in
  part`) and `value: Option<Node<FeatureValue>>` (`in occurrence terminatedOccurrence default
  that as Occurrence { ... }`), both from Systems Library `Actions.sysml`. To keep enum sizes
  bounded, `ExprMemberElement::InOutDecl` and `CalcDefBodyElement::InOutDecl` now box their
  node (`Box<Node<InOutDecl>>`; serialized form unchanged).
- **`PARSE_AST_VERSION` is now 107.** `KermlBareDeclaration::keyword` is now an exhaustive
  `KermlBareDeclarationKeyword` enum instead of an owned `String` (a finite grammar set, with
  distinct variants for authored synonyms like `assoc`/`association`), and
  `KermlBareDeclaration`/`BindingConnectorUsage` keep only a `name_span: Option<Span>` for the
  declared name instead of also copying it into an owned `String` -- the name text is resolved
  through the document source when needed, matching the "authored spelling lives in source, not
  per-node strings" contract.
- **`PARSE_AST_VERSION` is now 106.** New `PackageBodyElement::ExtendedDefinition` node models
  SysML §8.2.2.27 `ExtendedDefinition`: one or more `#<name>` metadata-keyword tags standing in
  place of the usual classifier keyword before `def` (`#situation def Failure;`,
  `#SecurityRelated #situation def Vulnerability;`, `abstract #situation def AbstractFailure;`,
  `variation #situation def V;`, with optional `:>` specialization and a `{ ... }` body reusing
  `PackageBody`). Tried before `metadata_keyword_prefix` in package-body dispatch, so `def
  Failure;` no longer falls through to raw error recovery.
- **`PARSE_AST_VERSION` is now 105.** `AttributeBodyElement` gains a structured `ItemUsage`
  variant. A nested `item name : Type;` inside an `attribute def`/`attribute`/`item def`/`item`
  body now parses as a real item usage (reusing the same `item_usage` parser `part def`/`part`
  bodies already dispatch to) instead of being swallowed by the opaque-capture fallback into
  `AttributeBodyElement::Other`.
- **`PARSE_AST_VERSION` is now 104.** Bare, `;`-terminated `classifier` forward declarations
  (e.g. `classifier SpatialFrame;`) parse as a structured `KermlBareDeclaration` node with a real
  `name` field instead of falling through to the opaque `ClassifierDecl` raw-text fallback.
- **`PARSE_AST_VERSION` is now 103.** `ConcernUsage` (including `concern def`) retains its `:>`
  subsetting and `:>>` redefinition clauses (`ConcernUsage::subsets`/`ConcernUsage::redefines`)
  instead of discarding them after parsing, matching sibling usage kinds.
- **`PARSE_AST_VERSION` is now 102.** `ViewUsage` retains its `:>` subsetting clause
  (`ViewUsage::subsets`) instead of discarding it after parsing, matching sibling usage kinds such
  as `OccurrenceUsage`/`StateUsage`/`PortUsage`.
- **`PARSE_AST_VERSION` is now 101.** `individual item`/`individual occurrence`/`individual port`
  short usage forms parse correctly instead of being misclassified or falling into a recovery
  cascade: package-level `item def` now requires the `def` keyword so it no longer shadows
  `individual item x;`; `individual` occurrence usages accept an optional `occurrence` kind
  keyword (`OccurrenceUsage::has_occurrence_keyword` preserves whether it was authored); `port`
  usages accept an `individual` prefix (`PortUsage::is_individual`); and `state def`/`connection
  def` accept `individual` (`StateDef::is_individual`/`ConnectionDef::is_individual`).
- **`PARSE_AST_VERSION` is now 100.** `InterfaceUsage` (all three variants) retains its `:>`/`:>>`
  subsetting and redefinition clauses (`subsets`/`redefines`) instead of discarding them after
  parsing, matching sibling usage kinds such as `ConnectionUsageMember`.
- **`PARSE_AST_VERSION` is now 99.** `AnalysisCaseUsage` and `CaseUsage` retain their `:>`/`:>>`
  subsetting and redefinition clauses (`subsets`/`redefines`) instead of discarding them after
  parsing, matching sibling usage kinds such as `RequirementUsage`/`PortUsage`/`StateUsage`.
- **`PARSE_AST_VERSION` is now 97.** Package bodies gain `@ Name (: Type)? about target(,
  ...)?;` standalone metadata-annotation support, accept stacked `#Prefix #Prefix ... member`
  metadata tags before a member instead of at most one, and port definition bodies dispatch
  `#Prefix`-tagged nested port declarations through the same shared metadata-keyword parsing other
  definition bodies already use.
- **`PARSE_AST_VERSION` is now 96.** `ConstraintUsage` retains its `:>`/`:>>` subsetting and
  redefinition clauses (`ConstraintUsage::subsets`/`redefines`) instead of discarding them after
  parsing, matching sibling usage kinds such as `ConnectionUsageMember`.
- **Canonical document source ranges.** `SourceStorage::position_at`, `SourceStorage::range_of`,
  and `ParsedDocument::range` resolve byte-backed parser spans through one lazily built,
  document-owned newline index. Downstream diagnostics and navigation can retain a `Span` and ask
  the parsed document for its canonical multiline range without rescanning source text.
- **`PARSE_AST_VERSION` is now 87.** In/out parameters retain their `ref` feature prefix and
  typed multiplicity, and occurrence-body exhibit usages retain their arena-backed state path.
  Emission also preserves quoting for compound unit names such as `'N/mm²'`.
- **`PARSE_AST_VERSION` is now 86.** `FirstMergeBody` brace forms retain an aggregate source span,
  exact opening- and closing-brace spans, and ordered typed action-body members. Valid output pins
  and other recognized members remain semantic syntax; unsupported and malformed members are
  explicit nodes that preserve diagnostics and recovery continuation. Formatting `first`, `merge`,
  `decide`, `join`, and `fork` bodies consumes those typed members instead of fabricating `{}` or
  treating a source slice as successful syntax.
- **For-loop ranges are always typed expressions.** The parser no longer publishes
  `Expression::Opaque(String)` when range parsing fails. Malformed ranges recover as explicit error
  nodes, roll back speculative qualified-reference identities, and preserve later siblings.
- **`PARSE_AST_VERSION` is now 84.** Return-reference bodies now contain typed documentation,
  result-expression, and recovery elements; calculation/constraint returns and return references
  roll back speculative arena identities on failure; occurrence portions use the
  `OccurrencePortionKind` enum. Connection-like part members that are not yet implemented are
  explicit `UnsupportedGrammarNode`s rather than header-scanned `OpaqueMemberDecl`s. Package-body
  diagnostic collection is exhaustive and reports every retained KerML/library fallback instead
  of silently ignoring new or opaque variants.
- **`PARSE_AST_VERSION` is now 83.** State action targets, requirement redefinition contents,
  collection-operator bodies, and nested use-case assertion members are structured typed syntax
  rather than opaque or copied strings.
- **Collection operator brace bodies are structured syntax.** `Expression::CollectionOp` now
  retains a typed `CollectionOperatorBody` instead of an opaque copied `String`: ordered
  `in`/`out`/`inout` parameters, optional `ref` and typing syntax, the semantic result expression,
  source-backed reference identities, and exact body/declaration token spans remain available to
  emitters, diagnostics, navigation, serialization, and semantic snapshots. Malformed bodies fail
  transactionally into the enclosing recovery node without leaking speculative reference IDs.
- **Grammar conformance is now machine-readable and scope checked.** The public
  `SUPPORTED_GRAMMAR` constant exposes the release tag, repository, and deterministic content hash
  derived from the single `docs/conformance-target` pin; builds with the BNF checkout present reject
  mismatched grammar bytes. Package-body recovery starters now come from one typed production table
  whose spec entries are linted against a nullable-aware `FIRST(PackageBodyElement)` derivation.
  Spec-valid package forms that reach an unimplemented dispatch branch produce typed
  `UnsupportedGrammarForm` nodes instead of blaming authored input with malformed nodes.
  `PARSE_AST_VERSION` is now 82.
- **Snapshot regeneration uses available CPU cores.** Both the default `cargo test` snapshot
  contract and the `snapshot_tool` CLI evaluate independent fixtures concurrently, then restore
  deterministic path order before comparison, reporting, or updates.
- **Semantic references are now typed, source-backed, and document-local (#119).** `parse()` and
  editor parsing return a `ParsedDocument` that atomically owns the BOM-normalized source,
  `QualifiedReferenceArena`, and root AST. Imports, exposes, expressions, requirement references,
  type references, and specialization relationships store opaque `QualifiedReferenceId` values;
  consumers resolve them through `ParsedDocument::qualified_reference()` to borrow exact authored
  text, aggregate/segment spans, absolute-scope metadata, and typed `::`/`.` separators without
  splitting or reparsing display strings. Import/expose wildcard, recursive, and filter forms use
  the typed `ImportShape` representation, including distinct `::*`, `::**`, and `::*::**` shapes;
  their aggregate suffix, exact `::`/`*`/`**` token, combined-recursive, and filter-delimiter spans
  retain precise authored provenance without downstream source scanning. Qualified package,
  library-package, and namespace declaration names use a distinct `QualifiedDeclarationName`
  role wrapper over the same packed storage, preserving their scope, segments, separators, and
  spans without misclassifying simple declaration labels as references. State `entry`, `do`, and
  `exit` action targets are likewise arena-backed references, including qualified, dotted, quoted,
  and absolute paths; declaration labels remain a separate identity role. Actor redefinition
  assignment values are spanned `Expression` nodes, and reference redefinition bodies are nested,
  spanned `UseCaseDefBody` trees, replacing both former opaque `String` fields.
  The former `RelationshipTarget` and `FeatureChain` representations and legacy string/display
  accessors were removed rather than retained as compatibility layers. Serde now operates on the
  atomic parsed-document envelope and validates arena ranges and every AST identity when reading
  or writing. `PARSE_AST_VERSION` is now 80 for this breaking schema/API migration.

### Fixed

- **`AttributeUsage` emit duplicated the name for `::>`/`:>`/`:>>`-name-standing-in-prefix
  forms (#113).** `emit_attribute_usage` unconditionally emitted `usage.name` *and* the
  subsets/redefines/references clause for the three anonymous "target stands in for name"
  forms (`attribute :>> target;`, `attribute ::> target;`, `attribute :> target;`,
  `AttributeUsageHead::PrefixRedefines`/`PrefixReferences`/`PrefixSubsets` in
  `src/parser/attribute.rs`) -- re-emitting `attribute :>> differencesOf[1];` as `attribute
  differencesOf[1] :>> differencesOf;`, a structurally different, self-referential construct.
  Fixed by gating the name (and any trailing typing/multiplicity/`ordered`/`nonunique`, which
  parse *after* the target reference for these forms, not after a name) on `name_span.is_some()`
  -- `name_span` is already `None` only for these three derived-name forms, so no new AST field
  was needed. Mirrors `emit_part_usage`'s `redefines_only` handling, keyed off "derived" rather
  than "empty" since `AttributeUsage`'s convention (unlike `PartUsage`/`ItemUsage`) is to derive
  a display name from the target rather than leave it empty. Confirmed against real usage in
  `Simple Tests/CalculationTest.sysml` (`::>`) and `Geometry Examples/
  CarWithShapeAndCSG.sysml` (`:>`); also fixes the pre-existing `:>>` form, caught via the
  `examples/` roundtrip scan (#83) regressing on `Mass Roll-up Example/
  MassConstraintExample.sysml`'s `attribute :>> m : MassValue;` while developing the fix (typing
  trailing the redefines target, not the name, needed the same reordering). New regression tests
  in `tests/gh113_attribute_prefix_name_emit.rs`. Promotes `Simple Tests/CalculationTest.sysml`
  into `EXAMPLES_ROUNDTRIP_PASS`. No `PARSE_AST_VERSION` bump -- emit-only fix, no AST shape
  change.
- **Action-body control-flow gaps (#86).**
  - `in_out_decl`'s `:>>` redefinition branch (`src/parser/action.rs`) accepts an optional
    trailing `: Type` clause between the redefinition target and the `= value`
    (`out attribute :>> a_out : AccelerationValue = Acceleration(dt, tm, tp);`).
  - The literal `metadata` keyword form of `MetadataUsage` (BNF `('@' | 'metadata')`) is now
    dispatched inside action bodies -- `crate::parser::metadata::metadata_usage` already fully
    implemented it, it just wasn't reachable outside package-body scope (new
    `ActionDefBodyElement::MetadataUsage` / `ActionUsageBodyElement::MetadataUsage` variants).
  - `textual_representation` (`src/parser/requirement.rs`) no longer treats `rep` as a mandatory
    prefix -- the BNF makes `('rep' Identification)?` fully optional, so a bare
    `language "alf" /* ... */` now parses; it's also now dispatched inside action bodies (new
    `ActionDefBodyElement::TextualRep` / `ActionUsageBodyElement::TextualRep` variants).
  - `then_action`'s target list (`src/parser/action.rs`) accepts bare `fork`/`accept`/`decide`
    control-node references (`then accept S;`, `then fork F { in a; out b1; out b2; }`,
    `then decide D;`) -- new `ThenTarget::Fork`/`Accept`/`Decide` variants reusing
    `fork_stmt`/`transition_accept`/`decision_stmt`, which already fully parsed these standalone.
  - `if_stmt` accepts the non-brace `then`/`else` succession shorthand (`if x == 1 then A1;`,
    `if x > 1 then A2; else A3;`, a guarded succession per BNF `GuardExpressionMember` +
    `TransitionSuccessionMember`) and `else if ...` chaining (BNF `IfNode`'s
    `IfNodeParameterMember` else-alternative). Both wrap into the same AST shape the equivalent
    braced spelling already produces, so no new `IfStmt` fields were needed.
  - `send`'s standalone-statement payload (`control_node_payload_stmt` in `src/parser/payload.rs`,
    and the `action <name> send ...` inline-suffix form in `action_usage`) now accepts a general
    expression (`send new Publish(someTopic, somePublication) via publicationPort;`), not just
    `name : Type` -- BNF `SendNode`'s payload is `NodeParameterMember` (`FeatureBinding` =
    `OwnedExpression`), unlike `accept`'s typed-name-only `PayloadParameter`. Both `accept`/`send`
    now accept an optional `via <expr>` clause; `send` additionally accepts a trailing
    `to <expr>` clause, including with an empty payload (`send via this to aa.target;`) -- new
    `SendPayload` enum (`ActionUsage.send: Option<SendPayload>`, was `Option<PayloadClause>`) and
    new `ActionUsage.via`/`.to: Option<Node<Expression>>` fields. Also fixes a related
    correctness bug (not just a missing-feature gap): `action <name> send ...` previously fused
    incorrectly -- the name and the send payload landed as two disconnected sibling elements
    instead of one named send node, since the inline suffix only recognized `accept`.
  - `PARSE_AST_VERSION` bumped 71 -> 72 for the `ActionUsage`/`ThenTarget`/`ActionDefBodyElement`/
    `ActionUsageBodyElement` shape changes above.
- **Keyword-less minimal feature-declaration shorthand gaps (#87).**
  - A fully bare `name;` (no type, no value) is now accepted as a `DefaultReferenceUsage` inside
    `part def` bodies (`bare_or_valued_feature_binding`, a new value-optional sibling of the
    existing `feature_value_binding`) -- e.g. `part def V { m; }`. Action bodies keep the
    value-mandatory `feature_value_binding` so the existing targeted bare-identifier recovery
    diagnostic there still fires.
  - The keyword-less `name = expr;` binding shorthand is now dispatched at package-body scope too
    (new `PackageBodyElement::DefaultReferenceUsage` variant), previously only reachable inside
    part/attribute/action bodies -- e.g. `pressure = force / length^2;`. Value-mandatory here for
    the same bare-identifier-diagnostic reason as above.
  - The shorthand now accepts a leading `:>`/`:>>` specialization clause before the value (new
    `DefaultReferenceUsage.subsets`/`.redefines` fields) -- e.g. `torquePerCurrent :>
    Quantities::scalarQuantities = ISQ::torque / ISQ::electricCurrent;`, and the value-less form
    `inflationPressure :> pressure;` where the value is inherited from what it subsets.
  - `item x;` (bare, untyped item usage) is now dispatched inside occurrence definition/usage
    bodies (new `OccurrenceBodyElement::ItemUsage` variant) -- `item_usage` itself already fully
    supported the bare form, it just wasn't reachable there (`part_usage` already was).
  - `PARSE_AST_VERSION` bumped 72 -> 73 for the `DefaultReferenceUsage`/`PackageBodyElement`/
    `OccurrenceBodyElement` shape changes above.
  - Promoted `Simple Tests/AnalysisTest.sysml` into `EXAMPLES_ROUNDTRIP_PASS`.

- **Usage-kind body-member dispatch gaps (#89).** A grab-bag of usage-kind body members that were
  each supported *somewhere* in the grammar but not dispatched in the specific body context real
  examples use them in.
  - Bare `part <name>;` is now dispatched inside `connection def` bodies (new
    `ConnectionDefBodyElement::PartUsage` variant) -- `Simple Tests/ConnectionTest.sysml:31`.
  - `perform action <name>[mult] :> <target>;` -- `perform_action_decl` now accepts an optional
    multiplicity after the name and a `:>` subsets clause (mutually exclusive with `:>>`
    redefines), not just `:>>`/`:`/`=` (new `Perform.multiplicity`/`.subsets` fields) --
    `Camera Example/Camera.sysml:4`.
  - `alias <name> for <target>;` is now dispatched inside `part def`/`part` usage bodies (new
    `PartDefBodyElement::AliasDef`/`PartUsageBodyElement::AliasDef` variants), previously only
    reachable at package scope -- `Simple Tests/AliasTest.sysml:7,16`.
  - `include <usecase>;` and `use case <name> : Type { ... }` are now dispatched inside part usage
    bodies (new `PartUsageBodyElement::IncludeUseCase`/`::UseCaseUsage` variants) --
    `Simple Tests/UseCaseTest.sysml:33-35`.
  - Named `assert <name> { ... }` (referencing a previously-declared `constraint` by name and
    rebinding its `in` parameters) no longer requires the `constraint` keyword
    (`assert_constraint_member`'s `constraint` tag is now optional), and is now also dispatched at
    package-body scope (new `PackageBodyElement::AssertConstraint` variant) --
    `Simple Tests/ConstraintTest.sysml:78`.
  - `verification <name> : Type { ... }` is now dispatched inside a plain part-usage body, not
    just nested case/requirement contexts (new `PartUsageBodyElement::VerificationCaseUsage`
    variant) -- `Simple Tests/VerificationTest.sysml:35`.
  - `variant <name> { ... }` / `variant '<name>' { ... }` -- the untyped `variant` reference form
    now accepts an optional nested body (new `VariantUsage.body` field), not just a bare `;` --
    `Simple Tests/VariabilityTest.sysml:16`, `Variability Examples/VehicleVariabilityModel.sysml:78`.
    The untyped, bare-`;` reference form is also now dispatched inside action usage bodies (new
    `ActionUsageBodyElement::VariantUsage` variant) -- `VehicleVariabilityModel.sysml:128-134`.
  - `render rendering <name> : Type[mult];` inside `view def` bodies -- `view_rendering_usage` now
    accepts an optional `rendering` keyword before the name (BNF `ViewRenderingUsage`'s second
    alternative), which was previously consumed as the usage's own name -- `Simple Tests/
    ViewTest.sysml:32`.
  - Directed (`in`/`out`) `item` usage is now dispatched inside `part def` bodies (new
    `directed_item_usage` dispatch arm, mirroring the existing action-body one) --
    `Timeslice and Snapshot Examples/TimeVaryingAttribute.sysml:14`.
  - `PARSE_AST_VERSION` bumped 73 -> 74 for the AST shape changes above.
  - Promoted `Camera Example/Camera.sysml`, `Mass Roll-up Example/MassConstraintExample.sysml`, and
    `Simple Tests/AliasTest.sysml` into `EXAMPLES_ROUNDTRIP_PASS`.

- **Attribute/reference usage modifier gaps (#88).**
  - `attribute_usage` (`src/parser/attribute.rs`) now accepts `::>` (reference-subsetting) as a
    name-standing-in prefix, same pattern as the existing `:>>` (redefines) handling (new
    `AttributeUsageHead::PrefixReferences`) -- `attribute ::> m = ms.totalMass;` (`Simple Tests/
    CalculationTest.sysml:14`).
  - `attribute_usage`'s `RefPrefix` handling now accepts the full BNF-legal modifier stack:
    `derived`? (`abstract`|`variation`)? `constant`? `ref`? (previously only `derived`/`constant`
    were recognized; `abstract`/`variation`/`ref` were incorrectly assumed illegal on an
    attribute usage) -- new `AttributeUsage.usage_prefix`/`.is_reference` fields. `derived
    constant ref attribute y :> x;` (`Simple Tests/PartTest.sysml:9`), `abstract attribute
    minMass :> ISQ::mass;` (`Mass Roll-up Example/MassRollup.sysml:21`).
  - `part_ref_usage` (`src/parser/part/usage.rs`) now accepts a leading `in`/`out`/`inout`
    direction prefix (new `RefDecl.direction` field) -- the comma-separated multi-target type
    list already worked via `optional_typings`. `private in ref y: A, B;` (`Simple Tests/
    ItemTest.sysml:15`).
  - `attribute_usage` now accepts a bare `:>` (subsets, no name) as a name-standing-in prefix,
    same pattern as `::>`/`:>>` above (new `AttributeUsageHead::PrefixSubsets`) -- `attribute :>
    differencesOf[1] { ... }` (`Geometry Examples/CarWithShapeAndCSG.sysml:84`, also
    `SimpleQuadcopter.sysml`).
  - `PARSE_AST_VERSION` bumped 76 -> 77 for the AST shape changes above
    (stacks on #91's 75 -> 76 bump).

- **Standalone `locale` package member and quoted `calc` usage name/type (#91).**
  - `doc_comment`/`comment_annotation` (`src/parser/requirement.rs`) now peek for a leading
    `locale` keyword before attempting `identification` -- previously `identification` greedily
    consumed the bare word `locale` itself as the doc/comment's own name whenever no real
    identification was present, leaving nothing for the subsequent `locale` keyword check to
    match. Fixes `doc locale "en_US" /* ... */` with no identification (`Simple Tests/
    CommentTest.sysml:32`).
  - New `bare_locale_comment` parser (reusing `CommentAnnotation`, since KerML `Comment`'s
    `('comment' Identification?)?` prefix is entirely optional) dispatches a standalone `locale
    "en_US" /* ... */` package member with no `comment` keyword at all -- previously not
    dispatched anywhere. `Simple Tests/CommentTest.sysml:25`.
  - `calc_usage` is now dispatched inside `part_usage_body_element` (new
    `PartUsageBodyElement::CalcUsage` variant) -- previously only `calc_def_required` (`CalcDef`)
    was, so a calc *usage* nested in a part usage body had no dispatch path at all.
    `calc_usage` itself already fully supported quoted names. `Analysis Examples/Turbojet Stage
    Analysis.sysml:88`.
  - `PARSE_AST_VERSION` bumped 75 -> 76 for the `PartUsageBodyElement::CalcUsage` addition
    (stacks on #90's 74 -> 75 bump).
  - Promoted `Simple Tests/CommentTest.sysml` into `EXAMPLES_ROUNDTRIP_PASS`.

- **`individual` prefix and `timeslice`/`snapshot` usage gaps (#90).**
  - `DefinitionPrefixOptions`/`parse_definition_prefix` (`src/parser/definition_prefix.rs`) gained
    a shared, opt-in `individual` prefix (BNF `OccurrenceDefinitionPrefix`'s
    `(isIndividual ?= 'individual')?`, following `abstract`), wired into `occurrence_def`,
    `item_def`/`item_def_required`, `action_def`, and `analysis_case_def` (new `is_individual`
    fields on `OccurrenceDef`/`ItemDef`/`ActionDef`/`AnalysisCaseDef`) -- e.g. `individual
    analysis def FuelEconomyAnalysis_1 :> FuelEconomyAnalysis;` / `individual action def
    FuelConsumption_1 :> FuelConsumption;` (`Individuals Examples/
    AnalysisIndividualExample.sysml:76-77`), `individual occurrence def IO2 { ... }`
    (`Simple Tests/IndividualTest.sysml:3`), `individual item def John :> Person { ... }`
    (`Individuals Examples/JohnIndividualExample.sysml:19`).
  - The same `individual` prefix (BNF `OccurrenceUsagePrefix`) is now also accepted on
    `action_usage`, `item_usage`, and `analysis_case_usage` (new `is_individual` fields), and
    `ATTRIBUTE_OPAQUE_STARTERS` gained `individual` so `individual item ii : II1;` /
    `individual item :>> i : II2;` opaquely capture the same way the un-prefixed `item` starter
    already does -- adjacent gaps in the same real fixture (`Simple Tests/IndividualTest.sysml`)
    exposed once the def-level cascade above was cleared, plus `individual analysis
    fuelEconomyAnalysis_1 : FuelEconomyAnalysis_1 { ... }` (`Individuals Examples/
    AnalysisIndividualExample.sysml:79`).
  - `timeslice_usage`/`snapshot_usage` are now dispatched inside `attribute_body_element` (shared
    by `item def`/`item` usage bodies) -- both already fully parsed (used elsewhere, e.g. part def
    bodies), just weren't reachable here -- e.g. `timeslice asPresident : Person [0..*] { ... }`
    (`Individuals Examples/JohnIndividualExample.sysml:11`).
  - `PARSE_AST_VERSION` bumped 74 -> 75 for the `is_individual` field additions above.

- **Literal `redefines` keyword edge cases and unnamed typed succession statement (#92).**
  - `attribute_feature_binding`/`redefinition_feature_binding` (`src/parser/attribute.rs`) now
    accept the literal `redefines` keyword, not just the symbolic `:>>` operator (both are
    documented synonyms via `redefine_operator`, already used elsewhere e.g. `part_usage`) -- a
    bare `redefines <target> = <value>;` standalone body member with no `attribute`/`part`
    keyword at all now parses. `Mass Roll-up Example/Vehicles.sysml:26`.
  - `part_usage_redefines_only` (`src/parser/part/usage.rs`) now accepts an explicit `: Type`
    clause after the redefines target (new typing-clause parsing; when present, the display name
    is now derived from the target, matching the pre-existing `ref part :>> elements:
    SparePart;` convention this shape previously reached via a different fallback path) --
    previously only the type-less bare/braced-body forms were accepted. `v1 Spec Examples/
    8.4.5 Constraining Decomposition/Vehicle Decomposition - Updated.sysml:43`.
  - `succession_usage` (`src/parser/occurrence_body.rs`) now recognizes a bare `:` (type clause,
    no name) as the name-less case, and now parses an optional `: Type` clause on the succession
    itself (new `SuccessionUsage.type_name` field, mirroring `FirstStmt::succession_type`'s
    identical field for the sibling action-body form) -- previously a leading `:` fell through to
    the name parser and failed outright, and no type-clause parsing existed at all. Also newly
    dispatched inside `part_usage_body_element` (new `PartUsageBodyElement::SuccessionUsage`
    variant) -- previously only `ConnectionDefBodyElement`/`OccurrenceBodyElement` had it, so a
    succession usage nested in a part usage body had no dispatch path regardless of naming.
    `Vehicle Example/VehicleIndividuals.sysml:49`.
  - `PARSE_AST_VERSION` bumped 77 -> 78 for the `SuccessionUsage.type_name` field and
    `PartUsageBodyElement::SuccessionUsage` variant (stacks on #88's 76 -> 77 bump).
  - Promoted `Mass Roll-up Example/Vehicles.sysml` and `Vehicle Example/VehicleIndividuals.sysml`
    into `EXAMPLES_ROUNDTRIP_PASS`.

`PARSE_AST_VERSION` bumped 71 → 248 across this release's accumulated changes. The AST is
substantially reworked: typed source spans replace copied strings for declaration names, real and
string literals, comment bodies and opaque declaration text; many new struct fields and enum
variants across the definition/usage/connector/flow/metadata families; some fields and
constructors removed (`*_span` mirrors, `format_name`, `BinaryOperator::Other` /
`UnaryOperator::Other`, the five `KermlFeature` specialization mirrors); `ast::DeclarationName`
renamed to `ast::NamespaceName`; `Span` is now `Copy`. Each entry above records its own bump and
exact shape change. The serialized-AST wire envelope rejects any version mismatch on load, so
consumers must re-parse against this schema rather than reuse a cached 0.54.0-era AST.

## [0.54.0] - 2026-08-07

### Fixed

- **Connector-end / interface / flow shorthand gaps (#85).**
  - `end_decl` (`src/parser/connector.rs`, shared by `connection.rs`/`interface.rs`): accepts
    `item` as an end's leading kind keyword (`end [0..1] item cart: ShoppingCart[1];`); accepts a
    `#tag` metadata-prefix annotation before an end (`end #cause cause1 : Causer1;`, distinct from
    the existing `#name`-as-derived-name form); accepts a trailing `crosses <target>;` clause
    after the type (new `EndDecl.crosses` field); accepts a trailing `::>`/`references` clause
    *in addition to* (not just instead of) an explicit `: Type` (`end port p3: P ::> p.p1;`).
  - `interface_def_body_element` (`src/parser/interface.rs`): accepts bare `flow <a> to <b>;`
    shorthand connecting two of the interface's own ends (new `InterfaceDefBodyElement::FlowUsage`
    variant).
  - `interface_usage` (`src/parser/part/usage.rs`): accepts a named-but-untyped `connect` form,
    `interface name connect a to b { ... }` (new `InterfaceUsage::TypedConnect.name` field); its
    typed, non-`connect` declaration body now accepts `end` members, parallel to the
    already-supported `connection name: Type { end ...; }` form (new
    `InterfaceUsageBodyElement::EndDecl` variant).
  - Promoted `Simple Tests/ConjugationTest.sysml` and `Vehicle Example/VehicleDefinitions.sysml`
    into `EXAMPLES_ROUNDTRIP_PASS` (#83). Several other files targeted by #85 (Association
    Examples, Cause and Effect Examples, Flashlight Example, Requirements Examples, the other
    Vehicle Example file) now parse past their originally-reported failure into a *different*,
    previously-hidden gap further into the same file -- tracked separately, not blocking here.

### Added

- **`examples/` robustness tracker (#83, part 1).**
  - Added `EXAMPLES_ROUNDTRIP_PASS` / `examples_roundtrip_scan` in `tests/roundtrip_validation.rs`,
    running the same parse → opacity-clean → emit → reparse → AST-eq pipeline as the pinned
    `ROUNDTRIP_PASS` gate against the release's much wider, uncurated `sysml/src/examples/` tree
    (95 files) instead. Unlike the conformance gate, this doesn't require 100% — it only fails on
    a regression or an unpromoted pass, tracking general parser robustness against real-world
    SysML v2 source rather than just the curated validation corpus.
  - Baseline: 22/95 roundtrip clean. Documented in `docs/CONFORMANCE.md`'s new "Robustness
    tracker" section.

### Fixed

- **`parse()` / `parse_for_editor()` equivalence on clean input (#70).**
  - Documented the invariant (crate docs in `src/lib.rs`, `docs/CONFORMANCE.md`'s new "Entry
    points" section): on input where `parse()` succeeds, `parse_for_editor()` must report zero
    diagnostics and build the identical AST.
  - Added `tests/validation/parse_entry_point_equivalence.rs` (handwritten cases plus `1a`/`2a`
    validation fixtures) so a future change to either entry point's root-level loop can't
    silently regress this without failing a test.
  - While writing that regression coverage, found and fixed a real gap it was meant to guard
    against: a bare (no `private`/`abstract` prefix) nested `calc def` inside a `calc` body was
    never dispatched to `CalcDef` — `starts_with_keyword(.., b"calc")` alone can't distinguish it
    from the `def`-less `calc` usage form, so it silently fell through as an unrecovered `calc`
    usage parse failure.

  - Promoted remaining analysis fixtures into `ROUNDTRIP_PASS` (`10b`/`10c`/`10d`): directed
    `in calc`/`in requirement`/`in part`/`in attribute`, nested calc rollups, `return :>>` /
    `return part|attribute` (incl. `:>`/`:=`), analysis `for` loops, and keyword-less `:>>`
    bindings inside `require name { … }`.
  - L2.5 validation inventory is now **56 required-pass / 0 known-gap**.

- **L2.5 remaining AST-eq gaps (#78).**
  - Extended span-ignoring `PartialEq` to attribute/part/port/ref/metadata/import/state
    `Then`/`Final` (and related) AST types — clears phantom AST-eq where Debug matched after
    span strip.
  - `dependency from A to B` no longer stores `"from"` as a client (validation `12a`).
  - Bare `allocate src to dst` emits as shorthand (not `allocation allocate …`) — `12b`.
  - `ref` / `ref part` in attribute & item bodies; actor multiplicity; `occurrence def` emit;
    use-case `actor :>>` / `ref :>>` emit; objective body emit (no `requirement objective`).
  - Requirement/concern body: `subject;` / `subject = expr` / braced subject, `stakeholder :>>`,
    keyword-less `:>>` bindings, `variant`, `requirement references`, `require name` (with/without
    `constraint`), `in :>>` params, verify `:>>`.
  - Expressions: `if ? else` Conditional, `all Name` extent, `->forAll {…}` brace CollectionOp.
  - Package/part emit: verification/case/viewpoint/rendering, `#` metadata prefix, nested analysis.
  - Promoted ~33 fixtures into `ROUNDTRIP_PASS` (span phantoms + structural follow-ups).

- **L2.5 ExtendedLibraryDecl / KermlFeatureDecl opacity (#73).**
  - `requirement <'1.1'> name : Type { … }` parses as `RequirementUsage` (short name), not
    `ExtendedLibraryDecl` (validation `08`, `09`).
  - `allocation … allocate end ::> src to end ::> dst` parses reference ends (validation `12b-1`).
  - `abstract occurrence name : Type[*] nonunique;` no longer falls to `KermlFeatureDecl` (`14c`).
  - Named `assume|require constraint name { … }` keeps the name and assume/require keyword.
  - `allocation def` emit + structured `end` members in occurrence/definition bodies; dotted
    `perform a.b :>> …` stays bare (no `action` keyword) so part bodies reparse.
  - `EndDecl` PartialEq ignores name/type spans (same convention as `Membership`).
  - `end feature` / `end occurrence` kinds accepted (Systems/Kernel library Flows & Transfers).
  - Promoted `12b-Allocation-1` into `ROUNDTRIP_PASS`.
  - Remaining on `08`/`09`/`14c`: nested `Other` / verification-case emit — #72-class leftovers.

- **L2.5 Other opacity in state and attribute bodies (#72).**
  - State `entry`/`do`/`exit` keep a referenced action name (`do 'sense temperature' { out temp; }`)
    and record whether the `action` keyword was written.
  - State bodies parse `in`/`out`/`inout` parameters and shorthand `accept … then …` transitions
    (no `transition` keyword).
  - Attribute / item bodies parse `assert constraint` (clears `15_01` / `15_08` Other recovery).
  - Transition emit always writes `first` when a source is present; member-access emit quotes
    spaced names.
  - Promoted `5-State-based Behavior-1a` and `15_01-Constants` into `ROUNDTRIP_PASS`.
  - Remaining after #78: other `Other` / emit-opaque fixtures still under #72.

- **L2.5 AST-eq / emit-shape gaps for function-based behavior (#74).**
  - Redefines-only part usages emit multiplicity after `:>> target` (`part :>> part3[0..1];`).
  - `perform action` is preferred for non-dotted performs so part-usage bodies reparse.
  - `in item`/`in part` are no longer swallowed by action-body `in_out_decl` fallback.
  - Standalone `accept`/`send` control nodes emit without a duplicated `action accept accept`.
  - Unnamed flows use shorthand `flow <from> to <to>` (avoid reparsing `from` as a name).
  - Feature refs / chains quote name segments; `PayloadClause` / `ActionUsage` PartialEq ignore
    source spans (same convention as `Membership` / `Node`).
  - Promoted all `3a-Function-based Behavior-{1,2,3}` and `3c-{1,3}` into `ROUNDTRIP_PASS`.
  - Remaining intentional gaps: `3c-2`/`7a1` still AST-eq for other reasons; `3e` still hits
    opaque `Other` deeper in the fixture despite the perform-action smoke.

- **Import emit drops quotes on package names that need them (#71).**
  `emit_import` wrote `Import.target` raw, so spaced / digit-leading names like
  `'2a-Parts Interconnection'::*` reprinted as bare tokens and failed reparse. Targets are
  now emitted via `format_qualified_name`, which quotes each `::` segment when required while
  leaving `*` / `**` / `$` alone. The same quoting is applied to typing / subsetting / alias
  relationship targets and string `type_name` fields. Adjacent emit fixes needed for the listed
  fixtures to reparse: omit redundant `occurrence` after `individual`/`snapshot`/`timeslice`,
  emit occurrence-body state usages as `exhibit` (§6 G30), and quote `.`-separated feature paths
  per segment. Incidental full-roundtrip promotions: `4a`, `13b`.

### Added

- **L2.5 emit-fidelity roundtrip gate expanded beyond `01-Parts Tree/` (#68).**
  Known-gap scan now covers the full pinned `sysml/src/validation/` tree. Emitter support for
  `port`/`interface`/`connect`, actions/states/perform, requirements/use cases, constraints/calcs,
  flows, views/metadata, dependencies, and related validation constructs unblocks
  `02-Parts Interconnection` (`2a`/`2c` required-pass) and surfaces remaining gaps as parser
  opacity / AST-eq / reparse issues rather than missing emit arms. Incidental promotions:
  `14b`, `15_02`, `15_03`, `15_06`, `15_07`. See `docs/CONFORMANCE.md` and
  `tests/validation/README.md` for the per-folder inventory.

### Fixed

- **Several relationship/`ref` bodies discarded their entire content, with no diagnostic.**
  `alias`/`import`/`dependency` bodies, plain `connect` statement bodies, and connection/
  interface/part-usage/state `ref` bodies all parsed via `advance_to_closing_brace`
  (`src/parser/body.rs`), which skips to the matching `}` and returns `()` — content between the
  braces was entirely discarded, not even captured as opaque text. A `doc`/`comment`/`@metadata`
  annotation (or, for `ref` bodies, real nested members) inside any of these would silently
  vanish with zero indication anything was dropped — worse than the `Other(preview)`/`Error`
  fallbacks used elsewhere in this parser for exactly this reason.
  - New `RelationshipBodyElement` (BNF `RelationshipBody : Relationship = ';' | '{'
    (ownedRelationship += OwnedAnnotation)* '}'`, used by `AliasMember`/`Import`/`Dependency`)
    and shared `relationship_body_annotations` helper (`src/parser/body.rs`): doc/comment/rep/
    metadata retained, anything else recovers to `Error` instead of vanishing. Wired into
    `alias.rs` (`AliasBody::Brace` gained a real `elements` field), `import.rs` (`Import` gained
    `body_elements`), `dependency.rs` (`Dependency` gained `body_elements`), and `connector.rs`'s
    plain `connect` statement (`ConnectStmt` gained `body_elements`) — the last two follow the
    `ConnectBody` + separate sibling-field pattern `Satisfy` already established, since
    `ConnectBody` itself is shared as a bare marker across several differently-shaped contexts
    (`connect_body`, unchanged, is still used marker-only by ~7 unrelated callers with no
    evidence of real content).
  - `RefBody::Brace`'s `elements` field changed from a hardcoded `Vec<Node<ActionDefBodyElement>>`
    (populated only for the action-context `ref` body; every other context produced an empty
    `vec![]` despite already computing real elements internally, via `consume_part_usage_
    structured_brace`/`consume_state_structured_brace`, and then discarding them due to the type
    mismatch) to a new `RefBodyElement` wrapper enum with per-context variants (`Action`,
    `PartUsage`, `State`, plus the same annotation set as `RelationshipBodyElement`). BNF
    `ReferenceUsage` resolves `ref`'s body to a generic `Usage` body, so real content follows
    whatever the owning context allows; connection/interface `ref` bodies don't have a dedicated
    member grammar yet, so they get the annotation-only baseline instead.
  - `collect_errors.rs` updated to recurse through the new wrapper types so errors inside these
    bodies are still surfaced as diagnostics.
  - `PARSE_AST_VERSION` bumped 69 → 70 (new/changed AST variants: `AliasBody::Brace`,
    `Import`/`Dependency`/`ConnectStmt`/`Bind` gained fields, `RefBody::Brace`'s element type
    changed).

- **Nested `constraint` members mis-parsed inside `constraint def` / `requirement def`
  bodies.** Neither `ConstraintDefBodyElement` (`src/ast/view.rs`) nor `RequirementDefBodyElement`
  (`src/ast/requirement.rs`) had a dispatch arm for a nested `constraint` member: inside a
  `constraint def { ... }` body it fell back to the generic `expression` parser (mis-parsed as a
  garbage `Expression`); inside a `requirement def { ... }` body it fell through to the opaque
  `Other(preview)` text bucket. Confirmed against real, vendored OMG Systems Library content —
  `Systems Library/Requirements.sysml`'s `RequirementConstraintCheck` (`constraint
  assumptions[0..*] :> constraintChecks, subperformances { ... }`, nested inside a `constraint def`
  body) and `RequirementCheck` (`constraint assumptions :>> RequirementConstraintCheck::assumptions;`,
  nested inside a `requirement def` body, redefining an inherited constraint). `constraint_usage`
  itself already fully supported every one of these shapes standalone — it was only missing a
  body-element enum variant + dispatch arm in these two contexts, the same "nested-dispatch bug
  class" already closed for `dependency`/`case`/`concern`/`first`/`succession` members elsewhere.
  Both body-element enums gained a `Constraint(Node<ConstraintUsage>)` variant, wired into
  `constraint_def_body_element` (`src/parser/constraint.rs`) and `requirement_def_body_element`
  (`src/parser/requirement.rs`); `collect_errors.rs` now recurses into nested `Constraint`
  elements so errors inside a nested constraint body are still surfaced. Distinct from
  `RequireConstraint`, which continues to handle the separate `assume`/`require`-prefixed member
  kind. Fixes [#59](https://github.com/elan8/sysml-v2-parser/issues/59).
  `PARSE_AST_VERSION` bumped 68 → 69 (new AST variants).

- **Identifiers beginning with `null`, `true`, or `false` were mis-lexed.** `literal_boolean`
  and `null_expression` (`src/parser/expr.rs`) matched these three literal keywords with a bare
  `tag()`, without the trailing word-boundary check `keyword_token` already applies to every
  other bare keyword in the same file (`not`/`and`/`or`/`istype`/`as`/`new`/…) — so an identifier
  that merely starts with one of them split into the literal plus an unparseable trailing
  fragment, e.g. `flow env to nullPoint.env;` failed with an unexpected-token error. Fixed with a
  new `literal_keyword_token` helper: deliberately distinct from `keyword_token`, since that
  helper's boundary check (`starts_with_keyword`) only accepts whitespace or `{`/`:`/`;`/`[` as a
  follower — correct for operator/declaration keywords, which are always followed by an operand
  or a body-opening token, but wrong for *literal* keywords, which can legally sit immediately
  before any non-identifier byte a value can precede (`f(true)`, `x == null`, `[false, true]`).
  `literal_keyword_token` instead rejects only a following identifier-continuation byte
  (alphanumeric or `_`). Fixes [#58](https://github.com/elan8/sysml-v2-parser/issues/58).
  No AST changes; `PARSE_AST_VERSION` unchanged.

- Preserve the optional initializer expression on analysis and verification case return
  declarations such as `return attribute result : Real = expression;` and
  `return :>> result = expression;`. `CaseReturnDecl` now exposes the parsed expression through
  `value_expression`, so semantic consumers do not need to reparse source text. Declarations
  without an initializer remain supported and `return ref` continues to use its dedicated AST
  variant. Fixes [#56](https://github.com/elan8/sysml-v2-parser/issues/56).
  `PARSE_AST_VERSION` bumped 67 → 68.

### Changed

- **Deduplicated `subsetting_relationship_node`** ([#34](https://github.com/elan8/sysml-v2-parser/issues/34))
  — the same "wrap a single bare feature-name target in a `SubsettingRelationship` node" helper
  was implemented three times: the real, shared one in `usage.rs` (used by
  `subsets`/`redefinition`/`reference_subsetting`/`cross_subsetting`/`intersecting`), and
  byte-identical copies in `attribute.rs` and `part/body.rs` for their own ad hoc `:>`/`:>>`
  prefix shapes (`attribute_feature_binding`, `metadata_binding`, `exhibit_state`,
  `connection_usage_member`), each admitting in its own doc comment to "mirroring" the shared one.
  `usage.rs` gained a new `single_target_subsetting(span, kind, name)` convenience — the same
  pattern `single_target_redefines` (now implemented in terms of it) already established — and
  both local copies were deleted in favor of it. No behavior change: `cargo test` and
  `cargo test --test validation -- --include-ignored` pass identically before and after,
  confirmed via a clean re-run (no golden AST snapshot changes, since output is byte-identical).
  Also documented `DefinitionPrefixOptions`'s two ad hoc disambiguation booleans
  (`reject_header_keyword`/`reject_plain_typed_header_without_def`) in `definition_prefix.rs`
  itself as a known, not-yet-unified pattern — no third case has appeared yet to justify
  unifying them, per the issue's acceptance criteria.

`PARSE_AST_VERSION` bumped 70 → 71: this release's AST changes are additive (new struct fields,
new enum variants) but still shape-breaking for exhaustive matches/cached parses -- `InOutDecl`
gained `is_redefinition`; `CalcDefBodyElement` gained `CalcDef`; `InterfaceDefBodyElement` gained
`FlowUsage`; `InterfaceUsageBodyElement` gained `EndDecl`; `InterfaceUsage::TypedConnect` gained
`name`; `EndDecl` gained `crosses`.

## [0.53.0] - 2026-08-03

### Fixed

- **`end` declaration: unidentified dual-name/kind shape**
  ([#53](https://github.com/elan8/sysml-v2-parser/issues/53)) — resolves the shape tracked as a
  known issue in [0.52.0](#0520---2026-08-03): `end theCauses [*] occurrence theCause :> causes
  :>> source { ... }` (`Domain Libraries/Cause and Effect/CausationConnections.sysml`) and `end
  touchesToo [0..*] item touchedItemToo :>> separateSpaceToo, thisOccurrence;` (`Items.sysml`).

  Reverse-engineering the BNF text further did not turn up a matching production. The shape was
  identified empirically instead: the text after the first name/multiplicity (`occurrence
  theCause :> causes :>> source { ... }` / `item touchedItemToo :>> separateSpaceToo,
  thisOccurrence;`) parses standalone, with zero diagnostics, as a complete `occurrence_usage`/
  `item_usage`. So `end`'s target position has a third alternative beyond `:` typing and
  `::>`/`references`: a fully embedded, kind-prefixed nested usage. `EndDecl` gained a
  `nested_usage: Option<Box<EndNestedUsage>>` field (new `EndNestedUsage` enum, `Occurrence`/
  `Item` variants — only these two are evidenced). `end_decl` (`src/parser/connector.rs`) also
  gained a "middle" multiplicity position, between the end's own name and this nested usage
  (`theCauses [*]`/`touchesToo [0..*]` above), distinct from the pre-existing leading and trailing
  multiplicity positions.

  Both previously-known-issue files now parse with zero diagnostics; the `KNOWN_ISSUE_FILES`/
  `is_known_issue_file` tracking removed from `tests/validation/full_library_suite.rs` and
  `tests/conformance_scorecard.rs` since the underlying gate now genuinely passes. New regression
  tests in `tests/gh53_end_decl_nested_usage.rs` cover both nested-usage kinds plus confirmation
  that the pre-existing `end` forms (typed, `::>`/`references`, trailing `:>>` redefines) are
  unaffected. `PARSE_AST_VERSION` bumped 66 → 67.

## [0.52.0] - 2026-08-03

### Fixed

- **`interface_def_body` silently discarded unparseable content with no diagnostic**
  ([#51](https://github.com/elan8/sysml-v2-parser/issues/51)) — `interface_def_body`
  (`src/parser/interface.rs`) was a hand-rolled `many0` loop whose only fallback for an
  unrecognized member was `advance_to_closing_brace`, which skips straight to the closing `}`
  with no diagnostic at all. Routed through the same `parse_structured_brace_members` +
  recovery-node pattern `connection_member_body` already used; `InterfaceDefBodyElement` gained an
  `Error` variant to carry the recovery node, mirroring `ConnectionDefBodyElement::Error`.

  Fixing this properly required also wiring `collect_errors.rs` to walk `ConnectionDef`/
  `InterfaceDef` bodies at all — previously **neither** was ever collected into
  `parse_with_diagnostics`'s `result.errors`, at any nesting level (package-level, nested in a
  `part def`/`part` usage), so even `connection_member_body`'s already-correct recovery nodes were
  silently invisible before this fix. `collect_connection_def_body_errors`/
  `collect_interface_def_body_errors` added and wired into `PackageBodyElement`,
  `PartDefBodyElement`, and `PartUsageBodyElement` (connection only; interfaces aren't dispatched
  there) dispatch.

  Making these diagnostics visible for the first time surfaced several previously-invisible real
  parser gaps against the vendored SysML v2 Systems/Domain Libraries (confirmed via the strict
  full-library "zero diagnostics" validation gate going from silently green to honestly red — 5
  of 94 files). Fixed the following, each confirmed against real library usage:
  - `end` declarations: `:>>` redefines trailing the typed (`:`) form (`end source: Anything :>>
    BinaryLinkObject::source;`, `Connections.sysml`) — `EndDecl` gained a `redefines` field.
  - `end` declarations: leading multiplicity before the kind keyword/name (`end [1] part bead :
    TireBead;`, `end [*] ref cause: Situation;`) and `ref` as an accepted end kind keyword
    alongside `part`/`port`.
  - `assert constraint` members with a visibility prefix, dispatched into connection/interface
    def bodies for the first time (`private assert constraint disjointCauseEffect { ... }`,
    `CausationConnections.sysml`/`DerivationConnections.sysml`) — `AssertConstraintMember` gained
    a `membership` field; `assert_constraint_member` now parses a leading visibility prefix
    everywhere it's used, not just in these two files.
  - `occurrence` usages with `abstract`/`constant` prefixes and a multiplicity, dispatched into
    connection def bodies for the first time (`abstract constant ref occurrence causes[1..*] :>>
    causes :> participant { ... }`, `CausationConnections.sysml`) — `OccurrenceUsage` gained
    `is_abstract`, `is_constant`, and `multiplicity` fields (none of which `occurrence_usage`
    supported in *any* context before this).
  - Named `succession` usages, dispatched into connection def bodies for the first time (`private
    succession causalOrdering first [nCauses] causes.startShot then [nEffects] effects { ... }`,
    `CausationConnections.sysml`) — `SuccessionUsage` gained a `name` field (previously
    `succession_usage` had no way to name the succession itself, in any context).
  - `ref_decl` rebuilt to support an optional kind keyword (`part`/`port`/`item`/`requirement`),
    optional name (anonymous when redefining), `:>>` redefines (multi-target aware, reusing the
    shared `redefinition` parser), `:>` subsets (new `RefDecl.subsets` field), multiplicity, and
    `ordered`/`nonunique` modifiers — previously required a name and a `:` type unconditionally
    with none of the above (`ref port :>> participant : Port [2..*] nonunique ordered { ... }`,
    `ref port :>> Interface::participant, BinaryConnection::participant[2] nonunique ordered;`,
    `Interfaces.sysml`; `ref requirement originalRequirement[1] :>> originalRequirements :>
    participant { ... }`, `DerivationConnections.sysml` — `requirement` here is just another
    `ref_decl` kind keyword, not the separate `requirement_usage` parser).

  New regression tests in `tests/gh51_connection_interface_body_gaps.rs` cover each fix using the
  real (trimmed) library lines that motivated it. `PARSE_AST_VERSION` bumped 65 → 66.

  **Not fixed, tracked separately as [#53](https://github.com/elan8/sysml-v2-parser/issues/53):**
  a still-unidentified `end` declaration shape appearing in exactly 2 files (`end theCauses [*]
  occurrence theCause :> causes :>> source { ... }` in `CausationConnections.sysml`; `end
  touchesToo [0..*] item touchedItemToo :>> separateSpaceToo, thisOccurrence;` in `Items.sysml`) —
  a first name, multiplicity, kind keyword, and *second* name all on one `end`. The
  `ConnectorEnd`/`ConnectorEndMember` BNF productions found while auditing this cover the `connect
  ... to ...` statement's own arguments, not this member-declaration form, and no other matching
  production was located; landing a guess at unverified grammar risks a silently-wrong AST, which
  is worse than the current honest diagnostic. Both files are carried as a documented, tracked
  exception in `tests/validation/full_library_suite.rs`'s `KNOWN_ISSUE_FILES` so the strict gate
  stays otherwise green.

## [0.51.9] - 2026-08-03

### Changed

- **Deduplicated `connection.rs`/`interface.rs`'s seven near-identical connector-end functions**
  ([#33](https://github.com/elan8/sysml-v2-parser/issues/33)) — `end_decl`, `ref_body`,
  `ref_decl`, `connect_body`, the connection-end wrapper, `connect_ends`, and `connect_stmt` were
  each implemented twice, once per file, with only cosmetic naming differences
  (`connection_end`/`connect_end`, etc.). This had already cost real double work once
  ([#19](https://github.com/elan8/sysml-v2-parser/issues/19) required the same reference-
  subsetting fix in both files), and, worse, had silently drifted into two genuine behavior gaps
  neither file's own tests caught:
  - `connection.rs`'s typed `end` form (`end name : Type;`) never accepted the `~`
    conjugated-type prefix `interface.rs`'s did (e.g. `end p1 : ~PowerPort;`, real usage in
    `KitchenTimer.sysml`/`SurveillanceDrone.sysml`) — no BNF basis for the restriction, since
    `ConnectorEnd` and `InterfaceEnd` (§8.2.2.13.2/§8.2.2.14.2) are the same production.
  - `interface.rs`'s `connect_ends` never accepted the §6 G24 per-endpoint multiplicity
    (`connect [0..1] a to [1] b;`) `connection.rs`'s did — same reasoning, no BNF basis for
    restricting it to connections only.

  Both gaps are now fixed for both contexts by construction: all seven functions moved into a new
  shared module, `src/parser/connector.rs`, and `connection.rs`/`interface.rs` call into it
  instead of each maintaining their own copy. The one genuine, evidenced difference between the
  two — connections accept the `#name` derived-end-name form (tested in
  `tests/derivation_connections.rs`), interfaces have no matching real-usage evidence for it —
  stays an explicit parameter (`end_decl`'s `allow_derived_name`) rather than being blindly
  unified or silently dropped.

  New regression tests in `tests/gh33_connector_consolidation.rs` assert that a capability added
  to the shared implementation is visible from both `connection_def` and `interface_def` parsing,
  so a future two-file-fix regression like #19 would be caught structurally here rather than
  relying on remembering to test both files. No AST schema changes (same fields throughout, only
  the accepted syntax widened); `PARSE_AST_VERSION` unchanged.

  Also noted, not fixed here (pre-existing, unrelated to this consolidation): `interface_def_body`
  silently discards unparseable body content via `advance_to_closing_brace` with no diagnostic,
  unlike `connection_member_body`'s proper `parse_structured_brace_members`-based recovery — found
  while testing the `#name` parameter above (confirmed on `main` before this change too, with a
  minimal unrelated-malformed-content repro). Tracked as a follow-up, not part of GH-33's
  connector-end-duplication scope.

## [0.51.8] - 2026-08-03

### Fixed

- **`missing_expression_after_operator_diagnostic` scanned the unbounded rest of the file, same
  far-field poisoning bug shape as GH-18** ([#29](https://github.com/elan8/sysml-v2-parser/issues/29))
  — follow-up audit after #18/#28. That earlier fix added `local_statement_window`
  (`src/parser/diagnostics.rs`) to bound `invalid_unit_reference_diagnostic` and
  `bare_comma_sequence_diagnostic` to the current statement, but was scoped narrowly to the one
  function #18 reported. `missing_expression_after_operator_diagnostic`
  (checking `.contains("= ;")`/` then ;`/` to ;`/` by ;`, etc.) had the identical bug: it scanned
  `String::from_utf8_lossy(fragment)` over the unbounded rest of the file rather than the local
  window, so an unrelated `= ;`-like substring in a comment far below the real error could
  override the true diagnostic (e.g. a genuinely malformed `bind x = 123abc!;` misreported as
  "expected expression after '='" because of a doc comment two lines later reading `// unrelated
  note: default = ; here`).

  Routed it through the same `local_statement_window` bound. Audited every other classifier in
  `src/parser/diagnostics.rs` and `src/parser/recovery.rs` for the same anti-pattern
  (unbounded `.contains()`/string-scan instead of a bounded local window): `missing_type_diagnostic`,
  `invalid_expose_separator_diagnostic`, `missing_semicolon_or_body_diagnostic`,
  `invalid_typing_operator_diagnostic`, `invalid_bare_identifier_in_body_diagnostic`, and
  `unexpected_keyword_in_scope_diagnostic` already self-bound via prefix-anchored token walks or
  their own delimiter-position logic; the `recovery.rs` classification sites bound their scans to
  the actual recovery-consumed span, not the unbounded fragment. Confirmed
  `missing_expression_after_operator_diagnostic` was the only other instance.

  No AST changes; diagnostics-only.

## [0.51.7] - 2026-08-03

### Fixed

- **`bind_` never parsed the `binding` name/type/multiplicity prefix, nor per-endpoint
  multiplicity on `bind`'s own operands** ([#48](https://github.com/elan8/sysml-v2-parser/issues/48),
  Gap 2 of [#42](https://github.com/elan8/sysml-v2-parser/issues/42), refined with additional
  real-usage evidence found while scoping it — Gap 1 landed in
  [#47](https://github.com/elan8/sysml-v2-parser/pull/47)). `bind_`
  (`src/parser/part/usage.rs`) only ever parsed the bare `bind a = b;` form.

  Two gaps, both evidenced by the vendored SysML v2 Systems Library / spec Annex examples:
  - **Gap 2a**: the optional `'binding' UsageDeclaration` prefix (BNF `BindingConnectorAsUsage`,
    §8.2.2.13.2) — naming/typing the binding connector itself, e.g. `binding ab bind a = b;` /
    `binding ab1 : AB bind a = b;` (`ConnectionTest.sysml` lines 23–24). Added `binding_prefix`,
    mirroring `succession_prefix`'s exact structure for the sibling `SuccessionAsUsage` production
    (added for #38) — same optional name / `: Type` / multiplicity shape.
  - **Gap 2b**, found while checking real usage before scoping Gap 2a (not in the original #42
    description): each of `bind`'s own two operands (`ConnectorEnd` per the BNF) may carry its own
    leading multiplicity, e.g. `binding [1] bind [0..*] base.edges = [0..*] be;` — 13 occurrences
    in Systems Library `Domain Libraries/Geometry/ShapeItems.sysml`. Mirrors `connect_`'s
    `from_multiplicity`/`to_multiplicity` (§6 G24).

  `Bind` (`src/ast/structure.rs`) gained `binding_name`, `binding_type`,
  `binding_multiplicity`, `left_multiplicity`, and `right_multiplicity` fields, following
  `FirstStmt`'s flat-fields shape (plain `Option<Node<Multiplicity>>` alongside the existing
  `left`/`right: Node<Expression>`) rather than restructuring into `ConnectionEnd`, to keep the
  change additive for existing `Bind` construction sites. `PARSE_AST_VERSION` bumped 64 → 65.

## [0.51.6] - 2026-08-03

### Fixed

- **Bare `bind a = b;` not dispatched inside a `part def` body**
  ([#42](https://github.com/elan8/sysml-v2-parser/issues/42) Gap 1) — discovered while fixing
  [#40](https://github.com/elan8/sysml-v2-parser/issues/40). Real usage:
  `sysml-v2-release/sysml/src/examples/Simple Tests/ConnectionTest.sysml` line 22, inside a
  `part def P { ... }` body. `bind_` (BNF `BindingConnectorAsUsage`, §8.2.2.13.2,
  `src/parser/part/usage.rs`) was already wired into part *usage* bodies
  (`part_usage_body_element`), but `part_def_body_element` (`src/parser/part/body.rs`) had no
  `Bind`/`bind_` arm and `PartDefBodyElement` had no `Bind` variant at all — same class of missing
  dispatch-wiring gap as `first`/`succession` (#40). `PartDefBodyElement` gained a `Bind` variant
  wrapping the existing `Bind` AST node (no new AST type). `PARSE_AST_VERSION` bumped 63 → 64.

  Out of scope, per the issue: the `binding <name> (: Type)? bind ...` named-prefix form (Gap 2)
  doesn't parse anywhere yet, in either def or usage bodies — a bigger fix requiring `bind_` to
  grow a new sub-parser mirroring #38's `succession_prefix` pattern, tracked separately.

## [0.51.5] - 2026-08-03

### Fixed

- **`state`/`exhibit state` rejected `direction`/`derived`/`individual` prefixes**
  ([#45](https://github.com/elan8/sysml-v2-parser/issues/45)) — follow-up to
  [#27](https://github.com/elan8/sysml-v2-parser/issues/27). Per BNF `RefPrefix`/
  `OccurrenceUsagePrefix` (§8.2.2.9.2, §8.2.2.18.2), `state_usage`
  (`src/parser/state.rs`) and `exhibit_state` (`src/parser/part/body.rs`) only ever implemented
  the visibility/`abstract`/`ref` slice of that prefix — direction (`in`/`out`/`inout`),
  `derived`, and `individual` were all rejected, even though the same keyword handling already
  backs `part`/`item`/`attribute` usages elsewhere in this parser
  (`crate::parser::attribute::direction_prefix`, the `derived`/`individual` opt-tag pattern in
  `src/parser/part/usage.rs::part_usage`).

  Checked against the vendored SysML v2 Systems Library / spec Annex examples before scoping:
  zero real usage of `constant` or portion kind (`snapshot`/`timeslice`) on state usages, so those
  two remaining `OccurrenceUsagePrefix` slots are intentionally still not implemented — direction,
  `derived`, and `individual` were the only ones the issue asked for and that mirror
  already-proven patterns elsewhere in the crate.

  `StateUsage` (`src/ast/behavior.rs`) and `ExhibitState` (`src/ast/structure.rs`) both gained
  `direction: Option<InOut>`, `is_derived: bool`, and `is_individual: bool` fields, in the BNF's
  prefix order (direction, `derived`, `abstract`, `ref`, `individual`). `exhibit_state` was
  updated in lockstep with `state_usage` so the two shared-grammar parsers stay in sync, per the
  approach #27 established. `PARSE_AST_VERSION` bumped 62 → 63.

## [0.51.4] - 2026-08-03

### Fixed

- **`exhibit state` rejected modifiers legal on plain `state` usages**
  ([#27](https://github.com/elan8/sysml-v2-parser/issues/27)) — follow-up to
  [#17](https://github.com/elan8/sysml-v2-parser/issues/17). `exhibit_state`
  (`src/parser/part/body.rs`) was a narrow, bespoke parser never wired up to the shared
  prefix/specialization machinery `state_usage` (`src/parser/state.rs`) already uses, so
  `abstract`/visibility/`:>` subsets/multiplicity/`ordered`/`nonunique` were all rejected on
  `exhibit state` even though the equivalent plain `state` usage accepted them.

  `exhibit_state` is now built on the same shared helpers `state_usage` composes
  (`visibility_prefix`, `abstract`/`ref` prefix handling, `specialization_clauses`,
  `optional_typings`, `multiplicity_node`, `skip_usage_feature_modifiers`), so the two stay in
  sync with the shared `StateUsageBody` tail. `ExhibitState` (`src/ast/structure.rs`) gained
  `is_abstract`, `is_reference`, `typing`, `multiplicity`, `subsets`, and `membership` fields to
  carry the newly-parsed data, mirroring `StateUsage`'s shape; `exhibit_state_as_state_usage`
  (`src/parser/part/usage.rs`) now threads these through instead of hardcoding them away.
  `PARSE_AST_VERSION` bumped 61 → 62.

  Out of scope, per the issue: direction (`in`/`out`/`inout`), `derived`, `individual`, and
  portion-kind prefixes are part of the full BNF `OccurrenceUsagePrefix` but aren't supported by
  `state_usage` itself either — extending both together is a separate, pre-existing gap, not one
  `exhibit_state` drifted into on its own.

## [0.51.3] - 2026-08-03

### Fixed

- **`part def` bodies did not accept `first`/`succession` succession syntax**
  ([#40](https://github.com/elan8/sysml-v2-parser/issues/40)) — flagged as out of scope while
  fixing [#38](https://github.com/elan8/sysml-v2-parser/issues/38): not even the bare
  `first a then b;` form (already supported inside action bodies) parsed inside a `part def`
  body. Real-world evidence: `sysml-v2-release/sysml/src/examples/Simple
  Tests/ConnectionTest.sysml`'s `part def P { ... }` body uses all three forms back to back
  (`first a then b;`, `succession s first a then b;`, `succession s1 : AB first a then b;`), all
  of which previously failed with `unexpected keyword 'first' in part definition body` /
  `unexpected token in part definition body`.

  `part_def_body_element` (`src/parser/part/body.rs`) now dispatches to the same `first_stmt`
  parser action bodies already use (`src/parser/action.rs`, made `pub(crate)`), wrapped so the
  `then` clause is mandatory (see below). `first` was added to `PART_BODY_STARTERS`
  (`succession` was already listed as a starter keyword but had no parser wired up, so it always
  fell through to recovery). `PartDefBodyElement` gained a `FirstStmt` variant wrapping the
  existing `FirstStmt` AST node (no new AST type). `PARSE_AST_VERSION` bumped 60 → 61.

  Per BNF `SuccessionAsUsage` (§8.2.2.13.3), this succession form is reachable from the generic
  `DefinitionBodyItem` grammar `PartDefinition` uses (via `NonOccurrenceUsageElement`), so it
  belongs in a `part def` body. `merge`/`decide`/`join`/`fork` (BNF `ActionNode`) do **not**: per
  the BNF, `ActionNodeMember` is reachable only from `ActionBodyItem` (action def/usage bodies),
  not `DefinitionBodyItem` — no example in the vendored library nests them in a `part def` body
  either. An earlier draft of this fix wired all four in; checked against the spec text and
  narrowed to just `first`/`succession`. Likewise, the `then`-less `first target;` initial-node
  marker (BNF `InitialNodeMember`) is `ActionBodyItem`-only, so the shared `first_stmt` parser is
  wrapped to reject it here even though it's accepted (as an optional `then`) inside action
  bodies.

  Out of scope: a bare `bind a = b;` member (without the `binding` keyword) inside a `part def`
  body also fails to parse — a separate, pre-existing gap `ConnectionTest.sysml` happens to
  exercise a few lines above the succession syntax fixed here — tracked separately, not fixed in
  this change.

## [0.51.2] - 2026-08-03

### Fixed

- **Optional `succession` keyword prefix on `first ... then ...` statements not accepted**
  ([#38](https://github.com/elan8/sysml-v2-parser/issues/38)) — per BNF `SuccessionAsUsage`
  (§8.2.2.13.3), the `first ... then ...` control node inside an action body may carry a leading
  `succession` keyword, optionally itself named, typed, and/or given a multiplicity, before the
  `first`/`then` clause. `first_stmt` (`src/parser/action.rs`) only ever accepted the bare
  `first ... then ...;` form. Real-world evidence: the vendored SysML v2 Systems Library uses the
  unnamed, multiplicity-bearing form extensively (`Flows.sysml`: `succession [seBeforeNum] first
  [0..1] sourceEvent then [0..1] self;`; `States.sysml`: `succession stateSequencing first [0..1]
  exclusiveStates then [0..1] exclusiveStates { ... }`), and `sysml/src/examples/Simple
  Tests/ConnectionTest.sysml` uses the named and named+typed forms (`succession s first a then
  b;`, `succession s1 : AB first a then b;`).

  `first_stmt` now accepts an optional `succession` (name)? (`: Type`)? (`[mult]`)? prefix, plus
  an optional multiplicity on each of the `first`/`then` ends (`first [0..1] a then [0..1] b`),
  mirroring the `[mult]` end-multiplicity handling `connection.rs`'s `connect_ends` already has
  for `connect [0..1] a to [1] b;`. `FirstStmt` gained `succession_name: Option<String>`,
  `succession_type: Option<String>`, `succession_multiplicity: Option<Node<Multiplicity>>`,
  `first_multiplicity: Option<Node<Multiplicity>>`, and `then_multiplicity:
  Option<Node<Multiplicity>>` (all additive, `None` for the pre-existing bare `first ... then
  ...;` form). `PARSE_AST_VERSION` bumped 59 → 60.

  Out of scope: `part def` bodies don't accept *any* `first`/`succession`/`merge`/`decide`
  control-node syntax at all (a much wider, pre-existing gap `ConnectionTest.sysml` also happens
  to exercise) — tracked separately, not fixed here.

## [0.51.1] - 2026-07-31

### Fixed

- **Connection/interface `end` decl rejected a structural kind keyword and trailing multiplicity**
  (GH-19/GH-20 follow-up) — the real-world examples from both issues (and the upstream
  [elan8/spec42#1](https://github.com/elan8/spec42/issues/1)/[#2](https://github.com/elan8/spec42/issues/2)
  reports) use `end part hub : Hub;` and `end part hub ::> mainSwitch[1];`, neither of which
  actually parsed even after the GH-19/GH-20 fixes landed: `connection.rs`'s `end_decl` accepted
  no structural kind keyword at all (`interface.rs` only accepted a bare `port`, and it lacked a
  word-boundary check — see below), and the shared `usage::reference_subsetting` parser only
  consumes the qualified target, never a following `[mult]` bracket (matching every other
  subsetting-family clause; callers that need one, like `part_usage_redefines_only`, already parse
  it as a separate subsequent step). Both examples silently recovered to `Error` nodes with
  `result.errors` staying empty, exactly the "recovery hides it" trap both issues warned about.

  Both `end_decl`s now accept an optional `part`/`port` keyword after `end` (BNF
  `InterfaceOccurrenceUsageElement`/`StructureUsageElement`; not retained as a separate field --
  `EndDecl` doesn't model usage-kind distinctions, same simplification already made for
  `interface.rs`'s pre-existing `port` handling) and an optional trailing multiplicity on both the
  `:` typing and `::>`/`references` forms, captured in a new `EndDecl.multiplicity:
  Option<Node<Multiplicity>>` field. `PARSE_AST_VERSION` bumped 58 → 59 (additive field).

  Also fixed a latent word-boundary bug surfaced while adding the `part`/`port` keyword: a bare
  `tag("part")`/`tag("port")` (the latter pre-existing in `interface.rs`) matches as a prefix of
  any longer name starting with those letters (e.g. `end party ::> acmeLtd;` would have silently
  split into keyword `part` + one-letter name `y`). Both keyword checks now require a following
  `ws1` (mandatory whitespace), matching the same safety net `end`'s own `tag` + `ws1` already
  relies on.

## [0.51.0] - 2026-07-31

### Fixed

- **Package-level `connection name : Type { ... }` misclassified as `ConnectionDef`**
  ([#20](https://github.com/elan8/sysml-v2-parser/issues/20)) — package/namespace-level structure
  dispatch tries `connection_def` before `ConnectionUsage`'s `connection_usage_member`.
  `connection_def` keeps `def` optional (PAR-006b) so genuine bare Systems-Library definitions
  (`abstract connection connections: Connection[0..*] nonunique :> linkObjects, parts { ... }`)
  still parse, but that same `def`-optional grammar is a strict superset of an ordinary named
  typed connection *usage* (SysML v2 §7.13.2, e.g. `connection connection1 : DeviceConnection {
  end part hub ::> mainSwitch[1]; ... }`), so the usage form never fell through to
  `connection_usage_member` — it was misclassified as a `ConnectionDef` with `: DeviceConnection`
  stored as a `TypingRelationship { kind: Typing }` on `specializes`. Downstream, Spec42
  materialized it as a `connection def` and reported a false `incompatible_specializes_kind`
  warning treating `connection1` as specializing a definition it can't specialize
  ([elan8/spec42#1](https://github.com/elan8/spec42/issues/1)).

  Added `DefinitionPrefixOptions::reject_plain_typed_header_without_def` (mirroring PAR-007's
  `reject_header_keyword`): fails the definition parse for the `def`-less, non-`abstract` plain
  `: Type` header shape (`kind: Typing`, no `:>`/`specializes` clause), leaving it for the sibling
  usage parser. `abstract` and an actual `:>`/`specializes` clause in the header remain
  unambiguous definition-only signals (a usage's own `:>` is a `subsets` clause positioned *after*
  the body, not in this header), so the bare Systems-Library form and explicit `connection def
  name : Type;` are both unaffected. Applied only to `connection_def`'s package-level entry point,
  not `connection_def_required` (already `def`-required for nested contexts). No AST changes;
  `PARSE_AST_VERSION` unchanged.

- **Connection/interface `end` decl `::>`/`references` not modeled as reference subsetting**
  ([#19](https://github.com/elan8/sysml-v2-parser/issues/19)) — `end name ::> target;` was
  accepted by `connection.rs`'s `end_decl`, but the target was stored as typing (`type_name`)
  rather than reference subsetting, and the keyword spelling `end name references target;`
  (`references_operator` already treats `::>` and `references` as equivalent for usage headers —
  that equivalence was missing here) wasn't accepted at all, falling through to recovery.
  `interface.rs`'s `end_decl` only ever accepted `:` typing, so both spellings failed there.
  Both `end_decl`s now try `usage::reference_subsetting` (the same `::>`/`references` parser
  every other reference-subsetting clause uses) before falling back to `:` typing, and `EndDecl`
  gained a new `references: Option<Node<SubsettingRelationship>>` field (`kind:
  SubsettingKind::References`) alongside the existing `type_name`/`uses_derived_syntax` fields
  (kept for display/backward compatibility, mirroring `RefDecl.type_name`/`typing`). `end name :
  Type;` typing is unaffected. `PARSE_AST_VERSION` bumped 57 → 58 (additive `EndDecl` field).
  Downstream, Spec42 should wire `referencesFeature`/`ReferenceSubsetting` from this field instead
  of `endType` for the `::>`/`references` form.

- **Misleading diagnostics and spurious recovery failures**
  ([#18](https://github.com/elan8/sysml-v2-parser/issues/18)) — three related recovery/diagnostic
  bugs, none requiring grammar changes:
  - `invalid_unit_reference_diagnostic` scanned the *unbounded* rest of the file for `[`/`]`
    patterns, so bracket-like text anywhere below the real error — including inside a `//` or
    `/* */` doc comment (e.g. a `[ ]` TODO marker) — could override the true diagnostic with a
    spurious `expected unit name inside '[ ]'`. It now scans only the local
    statement/member window (`local_statement_window` in `diagnostics.rs`), stopping before any
    comment, at the first depth-0 `;`, or at an unmatched closing delimiter.
  - `unexpected_keyword_in_scope_diagnostic` labeled *any* unrecognized leading identifier as an
    "unexpected keyword", even when it wasn't a SysML keyword at all (e.g. `test`,
    `distancePerVolume`), inverting the debugging signal (implying unsupported valid syntax
    instead of an input defect). It now checks the identifier against the reserved keyword list
    of the SysML v2 textual notation (OMG SysML v2.0, §8.2.2.1.2; new
    `lex::is_reserved_keyword`) and only reports `unexpected_keyword_in_scope` for genuine
    keywords; anything else is reported as a new `unrecognized_declaration_in_scope` diagnostic
    (`unrecognized declaration '<name>' in <scope>`).
  - A comma-separated value list without sequence brackets (e.g. `part :>> readings = a, b;`)
    stopped the expression parser at the comma and fell through to a generic `unexpected token in
    part definition body` diagnostic that didn't call out the comma or the missing `( ... )`. A
    new `bare_comma_sequence_diagnostic` detects a depth-0 `,` following a value-assignment `=`/
    `:=` within the local statement window and reports a targeted `bare_comma_in_feature_value`
    diagnostic instead.

  No AST changes; `PARSE_AST_VERSION` unchanged. Two new stable diagnostic codes added to the
  catalog: `unrecognized_declaration_in_scope`, `bare_comma_in_feature_value`.

- **`exhibit state ... parallel { ... }` was rejected**
  ([#17](https://github.com/elan8/sysml-v2-parser/issues/17)) — `exhibit_state` went straight
  from the (optional) pre-body redefinition to `state_def_body`, never trying the
  `parallel`/`initial` modifier that plain `state` usages accept there. But per the OMG spec
  (§8.2.2.18.2), `ExhibitStateUsage` shares the same `StateUsageBody` production as `StateUsage`,
  so the modifier is equally legal on `exhibit state` — as seen in the spec's own Annex A example,
  `exhibit state vehicleStates parallel { ... }` (`5-State-based Behavior-2.sysml`). `exhibit_state`
  now tries the same optional `parallel`/`initial` modifier before the body that `state_usage`
  does. No AST changes (the modifier was already discarded, unretained, by `state_usage` too);
  `PARSE_AST_VERSION` unchanged.

- **Parsing the SysML v2 spec's own Annex A vehicle example crashed the process with
  `STATUS_STACK_OVERFLOW`** — unlike the earlier `expr.rs` stack-overflow class of bug (see
  below), this wasn't unbounded/attacker-controlled recursion: the file's real, legitimate
  nesting (well under `MAX_SYNTAX_NESTING`) was simply deep enough that unoptimized (debug)
  builds — which spend far more stack per recursive-descent call frame than release builds do —
  could exhaust a caller's default thread stack (e.g. the ~1 MiB Windows main-thread default)
  purely from valid content, aborting the whole process instead of returning a `ParseError`.
  `parse_root` and `parse_with_diagnostics` now run their recursive descent through
  `stacker::maybe_grow`, switching to a generously-sized (64 MiB) stack segment whenever the
  caller's current stack doesn't already have enough headroom for the worst case the grammar's
  `MAX_SYNTAX_NESTING` limit allows; well-provisioned callers pay nothing extra. Added a
  regression test parsing the real Annex A fixture (gated via `SYSML_V2_RELEASE_DIR`, same as
  other release-fixture tests). No AST or behavior changes; `PARSE_AST_VERSION` unchanged.

- **Typed `interface` usage rejected as a body member, and bracketed connect-end multiplicity
  broke every interface usage that had it** ([#16](https://github.com/elan8/sysml-v2-parser/issues/16)) —
  `interface_usage` unconditionally required either a `connect` clause or a bare `from to to`
  form, so the plain declared form (BNF `InterfaceUsageDeclaration`'s `('connect'
  InterfacePart)?` is optional) — e.g. `interface hubToRim : SpokeInterface;` — failed to parse
  at all and fell through to opaque recovery with a misleading `expected valid part definition
  body element` / `missing semicolon before next declaration` diagnostic depending on what
  followed. Separately, `connector_end_expression` had no support whatsoever for the leading
  cross-multiplicity Annex/Systems-Library fixtures write on connect ends (`connect [1] a to [1]
  b;`), so *every* interface usage using that real, spec-legal shape failed too. Fixing the
  multiplicity gap also surfaced a latent whitespace bug: combining a leading `[mult]` with a
  named end-reference (`connect [1] p1 ::> a.p1 to ...;`) failed because the multiplicity
  consumer didn't skip the following whitespace before the name/`::>` check ran.
  <br>Added `InterfaceUsage::Declaration` for the connect-less form, gave `connector_end_expression`
  bracketed-multiplicity support (discarded, matching the existing end-name handling — neither is
  modeled on `InterfaceUsage::from`/`to` yet), and fixed the whitespace gap. Verified against the
  SysML v2 spec grammar (`InterfaceUsageDeclaration`, §8.2.2.14.2) and real Annex fixtures
  (`SysML v2 Spec Annex A SimpleVehicleModel.sysml`, `IssueMetadataExample.sysml`). Bump
  `PARSE_AST_VERSION` 56 → 57.

- **`action def` nested inside a `part def` body rejected** ([#14](https://github.com/elan8/sysml-v2-parser/issues/14)) —
  `part_def_body_element` dispatched every other nested `def` kind added under PAR-002
  (`state def`, `flow def`, `connection def`, `port def`, `calc def`, …) but never wired
  `action_def`, so a nested action *definition* fell through to opaque recovery with a
  misleading `expected ';' or '{' after action definition header` diagnostic, even though
  the corresponding usage (`action getTile;`) and the same definition at package level both
  parsed fine. Added a new `PartDefBodyElement::ActionDef` variant and dispatch `action_def`
  before `action_usage` (matching the guard pattern used for the other kinded defs). Bump
  `PARSE_AST_VERSION` 55 → 56.

- **Structural / assert / variation members rejected in action bodies** ([#13](https://github.com/elan8/sysml-v2-parser/issues/13)) —
  `ActionBodyItem` (BNF §8.2.2.17.1 via `NonBehaviorBodyItem`) admits
  `StructureUsageMember` (`part`, `item`, `snapshot`/`PortionUsage`) and
  `BehaviorUsageMember` (`assert constraint`), plus `RefPrefix.isVariation` on
  nested `action` usages. The action-body dispatcher previously only covered
  control nodes, behavior steps, and opaque `attribute`/`calc`/`event` decls, so
  these members reported `unexpected keyword … in action body`.
  <br>Wired `PartUsage` / `ItemUsage` / `AssertConstraint` / `OccurrenceUsage`
  into both `ActionDefBodyElement` and `ActionUsageBodyElement`, and added
  `ActionUsage.is_variation`. Also accept `then perform …` (`ThenTarget::Perform`)
  and anonymous `action accept`/`action send` payload forms used by the Systems
  Library / Annex fixtures. Loop keyword remains `for` (`ForLoopNode`), not
  `foreach`. Bump `PARSE_AST_VERSION` 54 → 55.

- **Arbitrary non-SysML text accepted inside part bodies** ([#12](https://github.com/elan8/sysml-v2-parser/issues/12)) —
  `part def` / `part` usage bodies silently accepted junk such as `%%% … %%%` with no diagnostic:
  definition recovery fell through to `PartDefBodyElement::Other` (ignored by error collection),
  and usage bodies hard-failed on non-starters so the package path swallowed the whole decl as
  `ExtendedLibraryDecl`. Both paths now always recover unrecognized members as Error nodes with
  `unexpected token in part … body`, matching package/attribute/port. `part_usage_body_brace`
  uses the shared structured-brace recovery helper.
  <br>Closing the silent fallthrough also required wiring part-*usage* body members that Annex
  fixtures already rely on and that part-*definition* bodies already accepted:
  keyword-less `:>>` redefinition bindings (`redefinition_feature_binding`), `metadata` usage,
  and `analysis` / `analysis def` case members. Bump `PARSE_AST_VERSION` 53 → 54.

- **`ref part … :> …` rejected as unexpected token** ([#10](https://github.com/elan8/sysml-v2-parser/issues/10)) —
  `part_ref_usage` only accepted `(visibility)? ref (part)? (:>>)? name (: type)? (= value)? body`,
  so a post-name `:>` / `subsets` clause failed in both part definition and usage bodies. Per BNF
  §8.2.2.6.2 / §8.2.2.11, `ref part` is `PartUsage` with `BasicUsagePrefix.isReference`, which
  includes the full `FeatureSpecializationPart` (same as plain `part x : T :> y;`).
  <br>`part_usage` / `part_def_or_usage` now parse the leading `ref` and set new
  `PartUsage.is_reference`. `part_ref_usage` rejects `part` (like other kinded refs) so bare
  `ref name …` remains `ReferenceUsage` / `RefDecl`. Bump `PARSE_AST_VERSION` 52 → 53.

## [0.50.0] - 2026-07-30

### Fixed

- **PARSER_BACKLOG_ROADMAP.md §6 G4–G20 grammar gaps** — closed the remaining confirmed
  spec-Annex construct families from the 2026-07-30 strict-vs-recovery audit (on top of the
  already-committed G1–G3 and short-name work at `PARSE_AST_VERSION` 50–51):
  - **G4** — `constraint` usage/def wired into `PartDefBodyElement` and `PartUsageBodyElement`.
  - **G5** — `variation`/`abstract` prefix on `perform`/`requirement` members in part usage
    bodies; `RequirementUsage.is_variation`.
  - **G6** — directed `part`/`item`/`attribute` usages inside `perform { }` bodies via new
    `PerformBodyElement::{PartUsage,ItemUsage,AttributeUsage}` variants.
  - **G7** — `event occurrence <name>;` / `then event occurrence …` in `occurrence_usage`.
  - **G8** — named `transition '<name>' first … accept at/when/after … then …;` with time
    triggers on `TransitionAccept`.
  - **G9** — `value :>> name : Type;` in attribute-definition bodies.
  - **G10** — leading multiplicity on `attribute occurs[0..1]: Real;`.
  - **G11** — `port :>> name = value { body }` via `PortUsage.value`.
  - **G12** — payload-first `flow of <name> : Type …` in part usage bodies.
  - **G13** — standalone `first <name>;` initial-node marker in action bodies.
  - **G14** — `loop { }` control node (`LoopStmt`).
  - **G15** — keyword-less `:>> name (= value)? (;|{ … })` in occurrence usage bodies.
  - **G16** — `import` in part usage bodies.
  - **G17** — nested `allocate … to …;` in allocation/occurrence usage bodies.
  - **G18** — `exhibit (state)? <name> :>> <target>;` with optional `state`, pre-body `:>>`,
    and `redefines` preserved on `StateUsage`.
  - **G19** — anonymous `action { }` in part usage bodies.
  - **G20** — anonymous `perform action { }` (optional name on `perform_action_decl`).
  - Surfaced narrower follow-up gaps while closing the above — now tracked as **G21–G30** in
    `PARSER_BACKLOG_ROADMAP.md` §6 (short-name on usages, anonymous occurrence redefines, extra
    `then` succession targets, item members in part usage bodies, keyword-less value bindings,
    occurrence members in attribute bodies, exhibit in occurrence bodies, …).
- Bump `PARSE_AST_VERSION` from `51` to `52` for the `PerformBodyElement` additions and the
  cumulative AST field additions in this pass (`Perform.usage_prefix`/`value`, `PortUsage.value`,
  `LoopStmt`, `RequirementUsage.is_variation`, `OccurrenceBodyElement::StateUsage`, …).
  Regenerated AST snapshot fixtures where needed (`UPDATE_VALIDATION_AST=1 cargo test --test
  validation -- --include-ignored`).
- Added `.cargo/config.toml` with `RUST_MIN_STACK=8388608` so the nesting-limit regression test
  is stable on Windows (deeper parser recursion after this pass exceeded the default 1 MiB stack).

- **`attribute_usage` had no `<shortName>` handling at all**, unlike `attribute_def` --
  `AttributeUsage`/`AttributeDef` share the same BNF `UsageDeclaration`/`DefinitionDeclaration` ->
  `Identification` production (§8.2.2.2, `( '<' ShortName '>' )? ( Name )?`), but only the `def`
  side ever parsed it; `attribute_usage`'s head-dispatch only tried
  `alt((prefix_redefinition_target, name))` for the name/redefines part. Confirmed real usage
  (not speculative) in the OMG Geometry domain library's
  `VehicleGeometryAndCoordinateFrames.sysml`: `attribute <wcf> wheelCoordinateFrame :
  CoordinateFrame;` and `attribute <lbpr> lugBoltPlacementRadius :>> radius default 60 [mm];`
  both failed with `recovered_part_def_body_element` before this fix.
  <br>Since `AttributeUsage`/`PartUsage`/`ItemUsage`/`PortUsage` all reach `Identification` through
  the same shared `UsageDeclaration` production, checked the other three usage kinds and found
  they had the identical gap -- fixed all four together rather than leaving three known-bad.
- Added `short_name: Option<String>` to `AttributeUsage`, `PartUsage`, `ItemUsage`, and
  `PortUsage`, and a shared `short_name_prefix` lexer helper (`src/parser/lex.rs`) factored out of
  `identification`'s existing `( '<' ShortName '>' )?` half, reused by all four usage parsers'
  head-dispatch logic (`attribute::attribute_usage`, `part::usage::part_usage`, `item::item_usage`,
  `port::port_usage`). Each dispatch now re-consumes whitespace/comments after the short name's
  closing `>` before proceeding (a short name leaves fresh un-consumed whitespace there that the
  no-short-name path previously got for free from the mandatory keyword-`ws1`) -- caught by the
  new regression tests below, which initially failed with a `TakeWhile1` parse error until this
  whitespace handling was added.
- Bump `PARSE_AST_VERSION` from `49` to `50` for the four struct field additions. Regenerated AST
  snapshot fixtures (`UPDATE_VALIDATION_AST=1 cargo test --test validation -- --include-ignored`)
  — reviewed the diff: only the new `short_name: None` field appears, in
  `functional_allocation_4a.txt` and `parts_tree_1a.txt` (neither fixture's source uses
  `<shortName>` syntax).
- Added regression tests: `attribute_body_tests` (attribute.rs), `short_name_tests`
  (part/usage.rs), `redefines_tests` (item.rs), and `par_002_widening_tests` (port.rs) --
  covering the plain named form, the form combined with a leading redefines/subsets clause, and
  confirming the no-short-name path is unaffected (`short_name: None`).
  <br>Confirmed against real usage: `VehicleGeometryAndCoordinateFrames.sysml` no longer produces
  any `recovered_part_def_body_element` diagnostics.

- **`perform <path>` (part usage body, no `action` keyword) only accepted a brace body and had
  no `:>>` redefinition clause**, so real Systems Library / OMG spec Annex usage like
  `perform 'provide power';`, `perform providePower.generateTorque;`, and
  `perform providePower.generateTorque :>> generateTorque;` fell through to opaque recovery
  (`recovered_part_usage_body_element`). `perform_body()` already had a way to model a semicolon
  body (`PerformBody::Semicolon`) but `perform_usage()` never offered it as an alternative —
  only `perform_action_decl()` (the `perform action <name>` declaration form) did. `Perform` had
  no `redefines` field at all.
  PARSER_BACKLOG_ROADMAP.md §6, group G1 — part of the audit blocking Spec42 v1.0 (see that
  section for the full 25-file breakdown this PR chips away at).
- Added `redefines: Option<String>` to `Perform` (parsed via the existing `qualified_name`
  parser, same one `perform_action_decl`'s `type_name` already uses); `perform_usage()` now
  accepts an optional `:>>` clause and a `;`-only body, mirroring `perform_action_decl`'s
  existing `alt((tag(";"), perform_body))` pattern.
- Bump `PARSE_AST_VERSION` from `47` to `48` for the `Perform` field addition. Regenerated AST
  snapshot fixtures (`UPDATE_VALIDATION_AST=1 cargo test --test validation -- --include-ignored`)
  — reviewed the diff: only the new `redefines: None`/`Some(..)` field appears, in exactly the
  5 `Perform` nodes `functional_allocation_4a.txt` contains, all `None` (that fixture doesn't use
  the redefine form).
  <br>Confirmed against real usage in the OMG spec Annex validation corpus: of the 4 files
  originally attributed to this gap, `12b-Allocation-1.sysml` is now fully clean;
  `8-Requirements.sysml`, `12b-Allocation.sysml`, and `5-State-based Behavior-2.sysml` each have
  a second, distinct gap that was previously hidden behind this one (`private import` inside a
  part usage body; nested `allocate` inside an allocation usage's own body; `exhibit <name> :>>
  <target>;` redefinition) — not fixed here, tracked as new roadmap items.
- Added regression tests in `src/parser/part/usage.rs::perform_semicolon_and_redefine_tests`
  covering plain/dotted/quoted-name semicolon bodies, the `:>>` redefine clause with both body
  forms, and confirming the `perform action <name>` declaration form is unaffected.
- **`connection <name> : Type[mult];` usage form and `assert constraint` were wired into
  `PartDefBodyElement` but not `PartUsageBodyElement`**, so real OMG spec Annex usage inside a
  `part` usage body — as opposed to a `part def` body — fell through to opaque recovery.
  PARSER_BACKLOG_ROADMAP.md §6, groups G2/G3.
- `connection_usage_member` additionally had **no multiplicity support at all** (in either body
  kind) — `connection trailerHitch : TrailerHitch[0..1];` (`3c-Function-based Behavior-structure
  mod.sysml`) failed on the `[0..1]` regardless of which body it was in. Added
  `ConnectionUsageMember.multiplicity: Option<Node<Multiplicity>>`, parsed via the existing
  `multiplicity_node` parser right after the type.
- `assert_constraint_member` additionally **never parsed a name at all** (in either body kind) —
  `assert constraint engineSelectionRational { }` (`10b-Trade-off Among Alternative
  Configurations.sysml`) isn't just missing from `PartUsageBodyElement`, it was unmodeled in the
  grammar entirely; only the anonymous `assert constraint { }` form worked. Added
  `AssertConstraintMember.name: Option<String>`.
- Added `PartUsageBodyElement::Connection(Node<ConnectionUsageMember>)` and
  `PartUsageBodyElement::AssertConstraint(Node<AssertConstraintMember>)` variants and wired
  `connection_usage_member`/`assert_constraint_member` into `part_usage_body_element`'s dispatch,
  mirroring the existing `PartDefBodyElement` wiring (`connection_def_required` before
  `connection_usage_member`, same "def must be tried before usage" ordering rationale already
  documented for `port`/`flow`/`calc`).
- Bump `PARSE_AST_VERSION` from `48` to `49` (stacks on G1's `47` → `48` bump above). No
  checked-in AST snapshot fixture exercises `connection`/`assert constraint` usage syntax, so no
  snapshot regeneration was needed this time (verified: `cargo test --test validation --
  --include-ignored` passes unchanged).
- Added regression tests: `src/parser/connection.rs` (multiplicity), `src/parser/occurrence_body.rs`
  (`assert_constraint_name_tests`), `src/parser/part/usage.rs::par_002_nested_def_tests` (the new
  `PartUsageBodyElement` variants, plus confirming `connection def` isn't shadowed by the new
  `connection_usage_member` wiring).
  <br>Confirmed against real usage in the OMG spec Annex validation corpus: of the 4 files
  originally attributed to G2/G3, `7a-Variant Configuration - General Concept.sysml` and
  `10b-Trade-off Among Alternative Configurations.sysml` are now fully clean.
  `3c-Function-based Behavior-structure mod-1.sysml`/`-2.sysml` each have a second, distinct gap
  sitting directly behind the one fixed here (anonymous `action { }` and anonymous
  `perform action { }` — the latter's `name` is currently mandatory) — not fixed here, added to
  PARSER_BACKLOG_ROADMAP.md §6 as G19/G20.

- **`parse`/`parse_root` silently accepted invalid SysML v2 input** (misspelled keywords,
  unknown keywords, and other body members the grammar could not match) by returning `Ok` for
  any document that structurally parsed (balanced braces, full input consumed), even when the
  recursive-descent grammar had internally given up on a body member and embedded it as a
  recovery placeholder (`PartDefBodyElement::Error`, `PackageBodyElement::Error`, etc.) instead
  of failing. `parse_with_diagnostics`/`parse_for_editor` already walked the AST for these
  placeholders via `collect_recovery_errors` and correctly reported them; `parse_root` never did
  the same walk, so the two public entry points disagreed on whether a document was valid.
  Reported in [elan8/sysml-v2-parser#2](https://github.com/elan8/sysml-v2-parser/issues/2).
- `parse_root` now calls `collect_recovery_errors` on the successfully-structured AST before
  returning `Ok`, and returns the first embedded diagnostic as an `Err` if any are present. This
  closes the "strict silently accepts invalid SysML" half of the reported divergence.
- Added regression tests in `src/parser/parse.rs::tests` covering the misspelled-keyword,
  unknown-keyword, and typo'd-declaration cases from the issue, confirming `parse_root` and
  `parse_with_diagnostics` now agree on the verdict.
- Updated four existing tests (`tests/parser/recovery.rs`,
  `tests/parser/structure.rs::test_flow_and_allocation_brace_bodies_parse`/
  `test_metadata_def_brace_body_parse`, `tests/recovery_package.rs`) that had asserted `parse()`
  succeeds on inputs containing an embedded recovery placeholder -- i.e. they encoded the bug
  as intended behavior. They now assert `parse()` rejects that input and moved the
  recovers-and-keeps-later-siblings assertions to `parse_with_diagnostics`, which is where that
  guarantee actually belongs.

**Was held pending follow-up; now unblocked and merge-ready.** Running this fix against the full
(normally `#[ignore]`d) validation suite originally showed
`full_validation_suite::test_full_validation_suite` drop from 56/56 to 31/56 (25 of the official
SysML v2 spec Annex example files hit constructs the grammar didn't support yet in specific
nested contexts -- `parse_with_diagnostics` already flagged all 25 as invalid; `parse_root` was
just silently agreeing to disagree). PARSER_BACKLOG_ROADMAP.md §6's follow-up work (G1-G20, see
below and #7/#8/#9) closed all but one of those, and rebasing this branch onto that work closed
the last one directly: `14c-Language Extensions.sysml`'s FMEA library example uses `#<tag>` as a
`PrefixMetadataMember`-style prefix on the following declaration (`#fmeaspec requirement req1 {
... }`, `#prevention connect a to b;`) inside package and item-def bodies, neither of which had
any `#`/`@` annotation or `connect a to b;` support at all before this. Added
`metadata_keyword_prefix` (a new function, not a widening of `metadata_keyword_usage`'s existing
guard -- that guard is relied on elsewhere to correctly fail and fall through to
`hash_annotation`'s opaque-capture form, e.g. `#refinement dependency X to Y;` in action/
requirement bodies) plus `PackageBodyElement`/`AttributeBodyElement::{Connect,
MetadataKeywordUsage}`, wired carefully *after* every more-specific dispatcher (in particular
`connection_def`'s own `DefinitionPrefixOptions::with_hash_annotation()`, so `#derivation
connection { ... }` still becomes one annotated `ConnectionDef`, not a stray tag). Result: a
genuine **56/56** -- no test exception needed. Four existing tests/fixtures that used
`#fmeaspec requirement req1 { }` specifically as a stand-in for "an unsupported annotation" were
updated to a still-genuinely-unsupported example (`#tag : Foo::Bar::Baz weirdstuff;`) now that
the original is valid, fully-supported syntax. All gates green: `cargo test` (361 lib tests),
`cargo test --test validation -- --include-ignored` (25/25, 56/56 files), `cargo fmt`,
`cargo clippy`.

Investigated the issue's other reported direction ("recovery rejects valid SysML") before
deciding not to add speculative grammar branches for it, per this project's practice of verifying
against real usage before scoping a fix:
- The comment-continuation false positive (a `/* ... */` continuation line resembling `Word:
  text` misflagged as a bare declaration) was already fixed independently in
  [#4](https://github.com/elan8/sysml-v2-parser/pull/4) (issue #1), which removed the whole
  non-spec heuristic that caused it.
- `allocate` in a part-definition body already works correctly on both entry points when given
  real (dotted-qualified-name) syntax, confirmed against `AllocationTest.sysml` in the vendored
  library -- the issue's own example (`allocate action step to image;`, space-separated instead
  of dotted) isn't valid `path_expression` syntax, so this isn't a parser gap.
- `foreach ... in ... { }` isn't SysML v2 syntax; the real loop keyword is `for`, which already
  parses correctly in an action-definition body on both entry points.
- `part`/`snapshot` inside an action body have zero confirmed real usage in the vendored SysML v2
  library (`snapshot` is real and well-supported inside `occurrence`/individual-occurrence bodies,
  just not inside `action` bodies) -- backlog candidates, not scoped here without real-usage
  evidence.

- **`ItemUsage` never accepted the anonymous redefinition form** (`item :>> name[multiplicity]?
  (: type)? (= value)? body`) that `PartUsage`/`AttributeUsage` already support, and had no
  `value`/`redefines` fields at all. `item_usage`'s mandatory `name(input)?` call meant any
  `item :>> shape ...` member fell straight through to opaque body-element recovery. Confirmed
  real usage (not speculative) in the OMG Geometry domain library's
  `VehicleGeometryAndCoordinateFrames.sysml` example (`item :>> shape = new Box(4800 [mm], 1840
  [mm], 1350 [mm]);` and `item :>> shape : Cylinder { :>> radius = ...; :>> height = ...; }`),
  discovered while validating that library end-to-end.
- Made `item_usage`'s name `opt(name)` (mirroring `part_usage`/`view_usage`'s pattern) and added
  `redefines: Option<Node<SubsettingRelationship>>` / `value: Option<Node<FeatureValue>>` fields to
  `ItemUsage`. Unlike `part_usage_redefines_only`/`view_usage_redefines_only`'s separate
  `prefix_redefinition_target` branch, no extra dispatch was needed here: the existing
  `feature_usage_header` call already recognizes a leading `:>>` redefines clause together with a
  `: Type` clause via its own `specialization_clauses`, so making the name optional was sufficient.
- Bump `PARSE_AST_VERSION` from `46` to `47` for the `ItemUsage` field changes above.
- Added regression tests in `src/parser/item.rs::redefines_tests` covering both real-usage forms
  (redefines+value, redefines+type+body) plus regression coverage for the pre-existing named form.

## [0.49.0] - 2026-07-30

### Fixed

- **`ViewRenderingUsage`/`RenderingUsage` bodies were opaque -- `render`/`rendering` usages could
  never carry a real nested member, silently discarding everything inside their `{ ... }` block.**
  Both parsers called the shared `interface::connect_body`, which only distinguishes `;` from
  `{...}` and captures zero structure inside the braces. This blocked the Systems Library's
  `asElementTable`/`columnView` mechanism (`Views.sysml`'s `view columnView[0..*] ordered { ... }`
  feature): a model redefining a table column via `view :>> columnView[1] { render
  asTextualNotation; }` inside a `render`/`rendering` binding parsed the redefinition as
  unrecoverable opaque text. Confirmed real usage (not speculative KerML completeness) in
  `sysml-v2-release/sysml/src/training/42. Views/Views Example.sysml` and
  `.../validation/11-View and Viewpoint/11a-View-Viewpoint.sysml`, both using exactly this form.
- New `RenderingUsageBody`/`RenderingUsageBodyElement` AST types give `ViewRenderingUsage.body`/
  `RenderingUsage.body` real structure (`Semicolon | Brace { elements: Vec<...> }`, mirroring
  `RenderingDefBody`'s existing shape) with `Doc` and nested `ViewUsage` variants; unrecognized
  content still falls through to the existing brace-member recovery path as an `Error` node,
  scoped to what's confirmed needed rather than a wider `UsageBody` grammar with no concrete
  real-usage backing. `ConnectBody` itself is untouched -- it's shared by `connect`/`dependency`/
  `requirement`-body call sites that don't need this.
- **`ViewUsage` never accepted the anonymous redefinition form** (`view :>> name[multiplicity]?
  { ... }`) that every other usage kind (`part`, `attribute`, ...) already supports -- confirmed
  against the BNF (`ViewUsage = OccurrenceUsagePrefix 'view' UsageDeclaration? ValuePart?
  ViewBody`, where `UsageDeclaration` legally omits the name). `view_usage`'s existing header
  parsing already extracted `header.redefines` via the shared `parse_feature_usage_header`, but
  silently discarded it -- the same "genuine parsing gap, value parsed then dropped" pattern found
  repeatedly elsewhere in this rollout. Added `redefines`/`multiplicity` fields to `ViewUsage` and
  a `view_usage_redefines_only` parser mirroring `part_usage_redefines_only`'s exact shape
  (`prefix_redefinition_target` + optional `multiplicity_node`, straight to the body -- no `:
  Type` header, matching how `part :>> wheels[4];` works).
- Bump `PARSE_AST_VERSION` from `45` to `46` for the `ViewUsage`/`ViewRenderingUsage`/
  `RenderingUsage` field changes above.
- Added regression tests locking in both real-usage forms (`view :>> columnView[1] { ... }`
  standalone, and nested inside `render`/`rendering` usage bodies) in
  `src/parser/view.rs::column_view_tests`.

## [0.47.1] - 2026-07-26

### Fixed

- Parse `dependency` declarations as definition members inside `part def` bodies, as required by
  the SysML v2 `DefinitionBodyItem -> DefinitionMember -> DefinitionElement` grammar.
- Bump `PARSE_AST_VERSION` from `44` to `45` for the new `PartDefBodyElement::Dependency` variant.
- Restore a clean `cargo clippy --all-targets -- -D warnings` gate on current Rust toolchains
  without changing the established direct-node AST representation.

## [0.47.0] - 2026-07-24

**`PARSE_AST_VERSION` bumped `43` → `44`** — this release changes AST-observable expression
parsing behavior (not just internals), found while writing regression tests for 0.46.1's
stack-safety rewrite.

### Fixed

- **Keyword tokens in expression position silently misparsed identifiers that merely started with
  the same letters.** `not`, `and`, `or`, `xor`, `implies`, `istype`, `hastype`, `as`, and `new`
  were all matched via a bare `tag()` with no word-boundary check (unlike the `meta` postfix
  operator a few lines away, which already used `starts_with_keyword` correctly). Confirmed via
  direct parse probes against the real SysML v2 release library, not just synthetic examples:
  - `notEmpty(x)` (Kernel Semantic Library, `Occurrences.kerml`/`Objects.kerml`, ~16 real call
    sites) parsed as `UnaryOp(Not, Invocation(FeatureRef("Empty"), [x]))` instead of
    `Invocation(FeatureRef("notEmpty"), [x])`.
  - `newSeq` (Kernel Function Library, `SequenceFunctions.kerml`, used as a bound value in
    `binding seq = newSeq;` four times) parsed as `Constructor { type_name: "Seq", args: [] }`
    instead of `FeatureRef("newSeq")`.
  - The same class of bug was latent (not confirmed triggering on real content, but reachable) for
    any expression-position identifier starting with `order`/`as`/`hastype`/etc.
  - None of this produced a parse error or diagnostic — it silently built a wrong-but-valid-looking
    AST, which is why the existing diagnostic-count and node-type-mapping tests never caught it.
    All nine keyword tokens now go through the same `keyword_token` helper (built on the existing
    `starts_with_keyword`), requiring a real word boundary after the keyword.
  - Same root cause also meant `a && b` / `a || b` (the symbolic spellings of `and`/`or`, never
    observed in the release corpus but valid per the grammar) failed to parse at all: an unguarded
    bare `&`/`|` in `additive_op_token` was tried before the two-character symbolic forms and
    greedily consumed the first character. Fixed by trying the symbolic forms first.
- **Expression spans no longer include trailing whitespace/comments past the expression's own
  text.** The previous recursive `postfix()` unconditionally stripped leading whitespace as its
  first statement on every call, including its final, non-matching return — so every expression's
  span silently extended through any run of whitespace/comments up to (but not including) the next
  real token, e.g. `1750 [kg]` immediately followed by ` {` used to span through the trailing
  space. 0.46.1's rewrite initially reproduced this for byte-for-byte compatibility; this release
  intentionally drops it since it was never a deliberate design choice, just an artifact of how the
  old recursive parser happened to be structured.

## [0.46.1] - 2026-07-24

### Fixed

- **Stack overflow on deeply/pathologically nested expressions.** Expression parsing
  (`parenthesized`/`tuple` groups, function/constructor argument lists, `#(index)`) was
  recursive-descent: each nesting level consumed a native call-stack frame with no limit, so input
  like `((((...))))`, `f(g(h(i(...))))`, or a long `.member` / arrow-invocation chain could crash
  the whole process with `STATUS_STACK_OVERFLOW` — not a recoverable parse error, a hard process
  abort. The 0.45.1 `MAX_SYNTAX_NESTING` guard only counted `{`/`}` structural brace nesting and
  never covered this. `src/parser/expr.rs` is now an iterative precedence-climbing (Pratt) parser:
  every construct that used to re-enter the grammar through a real recursive call instead pushes an
  explicit frame onto a heap `Vec` and resumes it later, so nesting depth costs heap growth, not
  call-stack depth. Unlike the brace-nesting guard, there is no arbitrary depth limit here — deeply
  nested expressions now simply parse successfully instead of being rejected or crashing. Covered by
  new regression tests parsing 200,000-deep nested parens, 200,000-deep postfix chains, and
  50,000-deep nested invocations.
- **Stack overflow when dropping a deeply nested `Expression` tree**, a second instance of the same
  class of bug found while writing the regression tests above: even after the parser fix, Rust's
  default recursive `Drop` glue for the `Box<Node<Expression>>` chain built by a deeply nested
  expression could itself overflow the stack when the tree went out of scope, independent of how it
  was parsed. `Expression` now has an explicit iterative `Drop` impl that unwinds arbitrarily deep
  trees via the same heap-`Vec`-instead-of-call-stack technique.
- No public AST or behavior changes: every existing test (including span-exact expectations)
  passes unchanged, and both fixes are internal to how the existing grammar is parsed and torn
  down.
- Nested `action def …` inside action bodies no longer cascades a
  `missing_body_or_semicolon` diagnostic after an incomplete sibling
  (e.g. `bind status = ;`). `action_usage` rejects `action def`, and nested
  definitions are accepted as body members. Same `def` guard on
  `state_usage`.

## [0.46.0] - 2026-07-23

### Added

- **`PartDefBodyElement::ActionUsage` / `StateUsage`** and matching
  `PartUsageBodyElement::ActionUsage` — Systems Library forms such as
  `abstract ref action performedActions: Action[0..*] :> actions, enactedPerformances`
  and `ref state …` now parse as real usage AST instead of
  `OpaqueMember` / recovery.
- **`ActionUsage` / `StateUsage` reference and specialization fields:**
  `is_abstract`, `is_reference`, structured `typing`, `multiplicity`,
  `subsets`, and `redefines`. Feature-style headers preserve `[0..*]` and
  multi-target `:>` clauses.
- **`PortUsage::is_abstract`** and acceptance of a leading `abstract`
  keyword (e.g. `abstract port ownedPorts: Port[0..*] :> …`).
- **`RefDecl::membership`** with visibility capture on
  `part_ref_usage` (`private ref …`). Kinded refs (`ref action` /
  `ref state` / …) are rejected by `part_ref_usage` so dedicated parsers
  own them.
- **Implicit empty `ActionUsage` bodies** when the next token starts a
  sibling statement/succession (Systems Library `LoopAction` style
  without braces).

### Changed

- **`PARSE_AST_VERSION`** bumped `42` → `43`.
- Opaque part-def catch-all no longer claims `action` / `state` / bare
  `port`; those go through dedicated parsers.

## [0.45.1] - 2026-07-23

### Fixed

- Bounded parser stack consumption for adversarially deep models. Package-body dispatch now
  heap-allocates its large transient `Node<PackageBodyElement>` result without changing the public
  AST or serialized shape, and inputs deeper than 32 structural brace scopes are rejected with
  `nesting_too_deep` before recursive descent. Flat models remain unrestricted by this guard; a
  10,000-member flat package is covered by regression testing.

## [0.45.0] - 2026-07-20

Closes the S42-004 "multi-target typing" gap flagged in Babel42's Systems Modeling API gaps
document, plus a more severe bug found while verifying it against real usage: a `ref` declaration
combining `:>>` redefinition with a `:` typing clause (e.g. Systems Library `Actions.sysml`'s `ref
sentMessage :>> sentTransfer: MessageTransfer, MessageAction { ... }`, used in both `SendAction`
and `AcceptMessageAction`) previously silently discarded the redefines target *and* the entire
typing clause as unparsed text once `:>>` was seen — worse than the "only the first type survives"
framing in the gaps doc, since neither type nor the redefines target survived at all. Confirmed via
direct parse probes, not just static reading: `PartUsage`/`ref` declarations already parsed a
comma-separated multi-target clause structurally in most call sites (`typings`/`optional_typings`
already returned every target), but every consumer collapsed it to a single joined `type_name:
String` before it ever reached the AST — the fix reuses the same `TypingRelationship`/
`typing_node` machinery `AttributeUsage`/`AttributeDef` already ship, rather than inventing a new
mechanism.

Two related gaps found during the real-usage audit are deliberately left open, out of scope for
this release: `ref` inside a `part def`/`port def` body has no visibility/direction-prefix support
at all, and `ref <kind> name : Type[mult] :> subsets` forms (`ref action`, `ref state`, `ref port`,
etc., real usage confirmed in the Systems Library, e.g. `Parts.sysml`'s `abstract ref action
performedActions: Action[0..*] :> actions, enactedPerformances`) fall through to an opaque,
inert `Other(...)` catch-all rather than a real AST node. Both are real, but distinct bug classes
from multi-target typing, and the second is comparable in size to the P5+ "unified definition/
usage/specialization grammar layer" item this repo's own backlog already flags as "do not
big-bang rewrite."

### Added

- **`PartUsage::typing`, `RefDecl::typing`** (`Option<Node<TypingRelationship>>`): structured,
  multi-target-capable typing clause alongside the existing joined-display-string `type_name`,
  mirroring `AttributeUsage.typing`/`AttributeDef.typing`. Populated in every `PartUsage`
  constructor (`part_usage_named`, `anonymous_part_usage`) from the same `typings`/
  `optional_typings` result already computed for `type_name` — no new grammar. `RefDecl`'s ad hoc
  single-target call sites (`connection.rs`, `interface.rs`, `part_ref_usage`, `state.rs`) wrap
  their existing single `qualified_name` result into the same field via a new
  `usage::single_target_typing` helper, for API consistency, with no parsing-behavior change.
- **`RefDecl::redefines`** (`Option<Node<SubsettingRelationship>>`): the `:>>` target, via a new
  `usage::single_target_redefines` helper. Only `action_ref_decl` (action/action-usage bodies)
  actually parses this clause today — the other `ref`-declaration sites have no confirmed real
  `:>>` usage and are left as `None`, unchanged from before.
- `usage::typing_fields_from_result`: shared helper turning a `typings`/`optional_typings` result
  into the `(type_ref_span, type_name, typing)` triple, factoring out the pattern
  `part_usage_named`/`anonymous_part_usage`/`action_ref_decl` each need.

### Fixed

- **`action_ref_decl`** (`ref` inside action def/usage bodies): now parses an optional `:>>`
  redefines clause followed by an optional `:` typing clause (multi-target aware) as two separate,
  sequential clauses, instead of one `:>>`/`:>`/`:` token deciding a single all-or-nothing branch.
  Previously, `:>>` matched but never consumed a target, and everything up to the body/terminator
  — including a following `: Type1, Type2` clause — was silently skipped as opaque text via
  `take_until_terminator`. This is live in the gated Systems Library today (`Actions.sysml`'s
  `SendAction.sentMessage`/`AcceptMessageAction.acceptedMessage`), confirmed via
  `cargo test --test validation -- --include-ignored` (`full_library_suite::
  test_full_library_strict_no_diagnostics` and the rest of the 25-test gate still pass — the bug
  produced no diagnostic before or after, only silent data loss, so the strict gate alone would
  not have caught either the bug or the fix).

### Changed

- **`PARSE_AST_VERSION`** bumped `41` → `42`: `PartUsage` and `RefDecl` each gained new fields.
- Regenerated AST snapshot fixtures (`UPDATE_VALIDATION_AST=1 cargo test --test validation --
  --include-ignored`) and updated the hand-authored `parts_interconnection_2a.rs` expected-AST
  fixture for the new `PartUsage`/`RefDecl` fields.

## [0.44.0] - 2026-07-20

Closes the `Intersecting` gap flagged in Babel42's Systems Modeling API gaps document
(S42-002/S42-008, 2026-07-19 audit) as a "confirmed genuine parser gap": `intersects
<target>` (KerML `Intersecting`, e.g. `attribute reading : Weight intersects a, b;`) was
grammatically recognized (`usage::skip_intersects_clause`) but the parsed targets were
discarded entirely via `opt(...)` with no captured value — the same bug class already fixed
for `references`/`crosses` (`ReferenceSubsetting`/`CrossSubsetting`). The same audit's other
flagged items were investigated and found out of scope for this repo: `TypeFeaturing`,
`FeatureInverting`, `Unioning`, `Disjoining`, `Differencing`, and `FeatureChaining`-as-a-
relationship-metaclass have zero real usage in the SysML systems library or examples
(`sysml-v2-release/`) and remain backlog, not a release blocker. General (non-port)
Conjugation, also flagged, turned out not to be a parser gap at all: the `~` conjugated-typing
prefix is already parsed generically for every usage kind via `usage::conjugated_qualified_name`
— nothing about it is port-specific in this parser — so that item requires only a Spec42-side
fix (its graph builder only materializes the implicit conjugate/`PortConjugation` edge for
`PortDefinition` today), not a `sysml-v2-parser` change.

### Added

- **`SubsettingKind::Intersects`** (`src/ast/core.rs`) and `parser::usage::intersecting()`,
  mirroring `cross_subsetting`. `intersects` is now a normal `SpecializationClause` alternative
  parsed by `specialization_clauses()` instead of being tokenized and dropped by a separate
  `skip_intersects_clause` (removed).
- **`AttributeUsage::intersects`, `PortUsage::intersects`, `OccurrenceUsage::intersects`**
  (`src/ast/structure.rs`): `Option<Node<SubsettingRelationship>>`, matching the existing
  `subsets`/`redefines`/`references`/`crosses` field set on these three usage kinds — the only
  ones that already carried the full subsetting-family field set before this change.
- Parser tests covering `intersects` in `specialization_clauses()` (single target, multi-target
  comma-separated, and mixed with `subsets`/`crosses` in one clause) and end-to-end coverage on
  `AttributeUsage`, `PortUsage`, and `OccurrenceUsage`.

### Changed

- **`PARSE_AST_VERSION`** bumped `40` → `41`: `AttributeUsage`, `PortUsage`, and `OccurrenceUsage`
  each gained a new field.

## [0.43.0] - 2026-07-19

Closes a flow-payload parsing gap found while auditing Babel42's flow-payload-resolution work
(Spec42 0.44.11) against the OMG SysML v2.0 spec text: `succession flow dataFlow of Payload from
a to b;`'s `of X` clause was parsed by the generic `expression` combinator, which only handles a
bare type reference. Per §8.2.2.16, `of X` denotes a `PayloadFeature` — an optionally-named
`Feature`, typed and/or given a multiplicity — not a plain expression. Confirmed by direct
testing: `of qty : Payload` (a named payload feature, no multiplicity) and `of qty :
Payload[1..3]` (named + multiplicity) both previously failed to parse entirely, dropping the
whole flow statement into an `Error` recovery node.

### Added

- **`ast::PayloadFeature`** (`src/ast/behavior.rs`): `{ name: Option<String>, type_name:
  Option<String>, multiplicity: Option<Node<Multiplicity>> }`, mirroring `ItemUsage`'s shape with
  the name relaxed to optional (a payload feature's `Identification` is itself optional per
  spec). `parser::flow::payload_feature` disambiguates the named form (`name : Type`) from a bare
  type reference by trying the named form first and only committing to it if a typing clause
  genuinely follows the identifier; multiplicity is accepted after either form (leading
  multiplicity, the grammar's third alternative, is out of scope — no observed real-world usage).
  `FlowUsage::payload` changes from `Option<Node<Expression>>` to `Option<Node<PayloadFeature>>`.
- Parser tests in `tests/parser/flow_usage.rs` covering all four payload forms: bare type
  reference, named (no multiplicity), named with multiplicity, and bare qualified type reference,
  plus a regression test confirming a flow with no `of` clause still has `payload: None`.

### Changed

- **`PARSE_AST_VERSION`** bumped `39` → `40`: `FlowUsage::payload`'s type changed.

## [0.42.0] - 2026-07-18

Closes the `expose` classification gap flagged in Babel42's Systems Modeling API gaps document:
`expose_member` already distinguished the four suffix forms (`::*::**` / `::**` / `::*` / plain)
to build the concatenated `target` string, but discarded which one matched instead of retaining
it structurally — `expose` is normatively an Import per its own BNF doc comment
(`MembershipImport = QualifiedName (::**)?`, `NamespaceImport = QualifiedName :: * (::**)?`), the
same distinction `ast::Import` already makes for ordinary `import` statements.

### Added

- **`ast::ExposeMember::is_import_all`/`::is_recursive`** (`src/ast/view.rs`), mirroring
  `Import`'s fields of the same name. `parser::view::expose_member` now records which of the four
  suffix branches matched instead of only concatenating `target`.
- Parser tests in `src/parser/view.rs`'s `expose_diagnostic_tests` module covering all four forms:
  plain (`expose vehicle;`), `::*`, `::**`, and `::*::**`.

### Changed

- **`PARSE_AST_VERSION`** bumped `38` → `39`: `ExposeMember` gained two new fields, so cached
  parses built against 0.41.x schema must be invalidated.

## [0.41.0] - 2026-07-18

Closes the `ConcernDefinition`/`ConcernUsage` gap flagged in Babel42's Systems Modeling API gaps
document: `concern_usage` already parses both the `concern` and `concern def` textual forms, but
discarded which one was used, so downstream consumers could not distinguish a concern definition
from a concern usage the way they already can for `case`/`case def`.

### Added

- **`ast::ConcernUsage::is_definition`** (`src/ast/requirement.rs`): true when the optional `def`
  keyword was present. `parser::requirement::concern_usage` now records the match instead of
  discarding it via `nom::combinator::opt(...)`.
- Parser tests in `src/parser/requirement.rs`'s `membership_tests` module covering the bare
  `concern c1 : ConcernType;` form (`is_definition: false`) and the `concern def ...` form,
  including with a typing target and a body (`is_definition: true`).

### Changed

- **`PARSE_AST_VERSION`** bumped `37` → `38`: `ConcernUsage` gained a new field, so cached parses
  built against 0.40.x schema must be invalidated.

## [0.40.0] - 2026-07-17

Closes the `constraint`/`ConstraintUsage` gap flagged in Babel42's Systems Modeling API gaps
document: `constraint c : C;` had no distinct usage-side AST node and folded into `ConstraintDef`
at parse time.

### Added

- **`ast::ConstraintUsage`** (`src/ast/view.rs`) and its parser, `constraint_usage`
  (`src/parser/constraint.rs`), built on `parser::usage::feature_usage_header` — the same shared
  header parser `allocation_usage`/`flow_usage`/`requirement_usage`/etc. already use for
  typing/subsetting/multiplicity/`nonunique`. New `PackageBodyElement::ConstraintUsage` variant,
  dispatched right after `constraint_def` in `package.rs`'s package-level `alt(...)` (mirroring
  `case_def`/`case_usage`).
- Regression tests in `src/parser/constraint.rs`'s new `constraint_usage_tests` module locking in
  every real `Systems Library`/example-corpus bare-`constraint` shape: simple typed
  (`constraint c : C;`), typed-and-braced, untyped-and-braced, the `constraintChecks` shape
  (`abstract` + typing + trailing multiplicity + `nonunique` + subsetting, from
  `Systems Library/Constraints.sysml`), subsetting-only with multiple targets
  (`assertedConstraintChecks`), leading-multiplicity-then-subsetting with no typing
  (`Requirements.sysml`'s `assumptions[0..*] :> constraintChecks, subperformances`), and
  redefinition with a qualified feature-chain target (`assumptions :>>
  RequirementConstraintCheck::assumptions`).

### Changed

- **`constraint_def` now requires the `def` keyword** (`.def_required()`), the PAR-001
  disambiguation pattern, now that `constraint_usage` exists to catch the bare form instead of
  silently misclassifying it as a definition.
- **`PARSE_AST_VERSION`** bumped `36` → `37`: `constraint`/`ConstraintUsage` classification
  changed, so cached parses built against 0.39.x schema must be invalidated.

### Notes

- **This is not the same change CHANGELOG 0.33.0 reverted.** That earlier attempt made
  `constraint_def` (and `calc_def`/`port_def`) require `def` with **no usage-parser fallback at
  all**, so the standard library's bare, `def`-less namespace-level forms became unparseable —
  breaking the full `SYSML_V2_RELEASE_DIR` validation gate. This change adds the missing
  `constraint_usage` parser first, verified to cover every real bare-`constraint` shape in the
  release corpus (see the regression tests above), before requiring `def` on the definition side.
  `calc_def`/`port_def` remain deliberately `Optional` — this change does not touch them.
- Verified against the full SysML v2 release validation suite (`cargo test --test validation --
  --include-ignored` with `SYSML_V2_RELEASE_DIR` pointing at the fetched
  `Systems-Modeling/SysML-v2-Release` checkout): all 25 tests pass, including
  `full_library_suite::test_full_library_suite`,
  `full_library_suite::test_full_library_strict_no_diagnostics`,
  `full_library_suite::test_systems_library_strict_no_diagnostics`, and
  `full_validation_suite::test_full_validation_suite` — the exact gates the 0.33.0 attempt broke.

## [0.39.0] - 2026-07-16

- **Enumerated values are now spanned AST nodes** — `EnumerationBody::Brace { values }` changed
  from `Vec<String>` to `Vec<Node<EnumeratedValue>>` (new `EnumeratedValue { name: String }`
  struct). `enumerated_value()` (`src/parser/enumeration.rs`) now returns a `Node<EnumeratedValue>`
  whose span covers the value's name, so each enumerated value inside `enum def { ... }` can
  become an addressable Spec42/Babel42 element instead of a bare display string. The optional
  inline `{ ... }` body and `= expr` initializer remain discarded — only name + span are
  retained, matching the existing `enumerated_value` production's scope. Breaking AST change;
  minor bump.

## [0.38.0] - 2026-07-16

- **PAR-007: `connection`/`interface` usage misclassified when typed with an inline `connect`
  clause** — `connection link : Link connect a to b;` and
  `interface iface : IfaceType connect a to b;` were silently accepted by `connection_def`/
  `interface_def` as empty-bodied *definitions*, with the `connect ... to ...` clause discarded
  entirely: the shared plain `: Type` header scan (`specialization::
  parse_optional_definition_header_after_identification`) greedily consumes everything up to
  `;`/`{`, extracts only a leading type name, and silently drops the rest. Fixed narrowly, not by
  reordering dispatch or requiring `def` (an earlier PAR-006b attempt at the latter broke real
  Systems Library parsing and was reverted — see `connection_def`'s doc comment): the header scan
  now also returns the raw swallowed text
  (`specialization::parse_optional_definition_header_with_raw`), and
  `DefinitionPrefixOptions::reject_header_keyword` fails the definition parse when that text
  contains a top-level `connect` keyword, so `connection_def`/`interface_def` correctly leave the
  input for the usage parser instead. Widened `connection_usage_member`
  (`part::body::connection_usage_member`) to parse an inline `connect` clause (binary and n-ary
  `connect (a, b, c, ...)` forms), populating new `ConnectionUsageMember::connect_from`/
  `connect_to`/`connect_extra_ends` fields. Added a package-level `interface_usage` dispatch arm
  (`part::usage::interface_usage`, previously only reachable nested inside a part body) and a new
  `PackageBodyElement::InterfaceUsage` variant, since no package-level interface-usage fallback
  existed at all before this fix. `PARSE_AST_VERSION` is 36.

## [0.37.0] - 2026-07-16

- **AttributeUsage multiplicity** — `AttributeUsage` now retains a structured
  `multiplicity: Option<Node<Multiplicity>>` from `MultiplicityPart` instead of
  discarding the parsed range after reading `ordered`/`nonunique`. `PARSE_AST_VERSION`
  is 35.

## [0.36.0] - 2026-07-16

Closes the gaps-doc "Parser work still required" backlog (typed `FeatureValue`, structured
relationship targets, a modifier-completeness audit, and a first-class `Membership` node), on top
of 0.35.0's PAR-002..006 backlog. `PARSE_AST_VERSION` moved from 15 (at 0.35.0) to 34 across this
backlog's many breaking AST-schema changes — most of it from the `Membership` rollout, which now
covers 51 of 53 member-bearing structs crate-wide (the 2 exclusions are BNF-confirmed: no textual
visibility position exists for them). Along the way this also found and fixed ~12 real parser bugs
beyond each item's original scope: 11 instances of a `*_def` parser that legally accepts a
`private`/`protected`/`public` prefix per the BNF but never parsed one (across `part`, `port`,
`item`, `connection`, the requirement/case family, `action`, `alias`, `flow`, `allocation`,
`state`/`individual`/`interface`, `metadata`/`enum`, `occurrence`/`succession`,
`constraint`/`calc`, and the view family), plus a case where `:=` was mis-parsed as the start of a
`:` typing clause. This release also includes a rustfmt/clippy technical-debt pass (see below) and
folds in two small fixes that had landed on top of the 0.35.0 tag but were never separately
published (`1eec56f` clippy fix, `1dfdcd3` header type-reference-drop fix). See the individual
entries below for what changed and why.

### Technical debt: rustfmt and clippy cleanup

Housekeeping pass after the PAR-002..006 and post-PAR-006 "Parser work still required" backlogs
(neither ran `cargo fmt`/full `cargo clippy` as part of their per-increment gate, only
`cargo test`/`clippy -W clippy::all`'s error count, so warnings and formatting drift accumulated).

- **`cargo fmt`**: 48 files had formatting drift (239 diff hunks); applied mechanically, no
  behavior change.
- **`clippy::large_enum_variant`** (`AttributeBodyElement`, `RequirementDefBodyElement`):
  `AttributeUsage`'s size relative to `Doc`/`Error` is inherent (it carries a `Membership` plus
  relationship nodes) and shared by ~10 other body-element enums crate-wide with the same variant
  shape; boxing it in just these two flagged enums would be an inconsistent partial fix, so both
  are `#[allow(clippy::large_enum_variant)]` with a documented reason instead.
- **`clippy::type_complexity`** (`connection.rs`/`interface.rs`'s `connect_ends`,
  `usage.rs`'s `optional_typings`): fixed properly with named type aliases (`ConnectEnds`,
  `TypingsResult`) rather than suppressed — genuine readability win, no behavior change.
- **`clippy::needless_lifetimes`** (3 test helper functions): auto-fixed via `cargo clippy --fix`.
- **Removed 10 blanket `#![allow(dead_code, unused_imports)]` module attributes**
  (`bnf_surface.rs`, `connection.rs`, `constraint.rs`, `interface.rs`, `part/mod.rs`, `port.rs`,
  `requirement.rs`, `state.rs`, `usecase.rs`, `view.rs`) that were masking real warnings.
  Underneath them: ~15 genuinely unused imports (auto-fixed via `cargo fix --lib`), and 3
  genuinely dead functions removed entirely (`safe_constraint_def_body_element` in
  `constraint.rs`, `constraint_body` in `requirement.rs`, `keyword_use_case_def` in
  `usecase.rs`, and `parse_usage_header` in `definition_header.rs` -- all confirmed unreferenced
  anywhere, including tests, before deleting). `bnf_surface.rs`'s five functions are a deliberate
  exception: each names and exercises one BNF production for grammar-coverage traceability, and is
  called only by that module's own `#[cfg(test)]` block -- restored `#![allow(dead_code)]` there
  with a comment explaining why, rather than deleting genuinely-intentional documentation code.
  `part/mod.rs`'s `part_def`/`part_def_body` re-exports got the same narrow, documented
  `#[allow(unused_imports)]` treatment for the same reason (used only by a `#[cfg(test)]` block in
  `package.rs`, so a plain non-test `cargo build` sees the re-export as unused).

All three gates green throughout: `cargo build --all-targets` (zero warnings), `cargo test`
(100% pass), `cargo clippy --all-targets -- -W clippy::all` (zero warnings, down from 5 lib + 3
test-file warnings), and the full `SYSML_V2_RELEASE_DIR` validation gate (25/25).

### Item 4b closing sweep: scope-boundary list is now empty

Per the task's closing instruction, re-swept the whole `src/ast` tree for every `*Def`/`*Usage`-
shaped struct after all six increments above (and the `VariantUsage`/`ActorUsage`/
`MetadataKeywordUsage` BNF checks) landed. Every `pub struct *Def`/`pub struct *Usage` declaration
lives in exactly four files (`src/ast/behavior.rs`, `src/ast/requirement.rs`,
`src/ast/structure.rs`, `src/ast/view.rs`) -- confirmed by grepping the whole `src/ast` tree, no
other file declares one. Mechanically checked all 53 matching struct declarations for a
`membership:` field:

- **51 of 53 have it**, closing every struct this rollout (across this session and every prior
  session) has touched: `ActionDef`/`ActionUsage`, `FlowDef`/`FlowUsage`,
  `AllocationDef`/`AllocationUsage`, `StateDef`/`StateUsage`, `RequirementDef`/`RequirementUsage`,
  `ItemUsage`, `EnumerationUsage`, `ConcernUsage`, `CaseDef`/`CaseUsage`,
  `AnalysisCaseDef`/`AnalysisCaseUsage`, `VerificationCaseDef`/`VerificationCaseUsage`,
  `UseCaseDef`/`UseCaseUsage`, `ActorUsage`, `PartDef`/`PartUsage`, `AttributeDef`/`AttributeUsage`,
  `ItemDef`, `IndividualDef`, `VariantUsage`, `PortDef`/`PortUsage`, `InterfaceDef`,
  `ConnectionDef`, `MetadataDef`/`MetadataUsage`, `EnumDef`, `OccurrenceDef`/`OccurrenceUsage`,
  `SuccessionUsage`, `AliasDef`, `ConstraintDef`, `CalcDef`/`CalcUsage`, and the full view family
  (`ViewDef`/`ViewUsage`/`ViewpointDef`/`ViewpointUsage`/`RenderingDef`/`RenderingUsage`/
  `ViewRenderingUsage`).
- **2 of 53 deliberately do not**, both already documented with a confirmed (not guessed) grammar
  reason: `ThenUseCaseUsage` (`src/ast/requirement.rs`, wraps an already-`membership`-bearing
  `UseCaseUsage` -- it is the `then use case ...` clause, not a member) and
  `MetadataKeywordUsage` (`src/ast/structure.rs`, the `#keyword` shorthand -- confirmed above its
  BNF production `PrefixMetadataMember : OwningMembership = '#' ownedRelatedElement =
  PrefixMetadataUsage` has no `MemberPrefix`, so no textual position exists for a visibility
  keyword). `Objective` and `ExhibitState` (not `*Def`/`*Usage`-named, so outside this grep's
  matching set, but already individually confirmed and documented as non-members or out-of-scope
  in earlier entries in this file) round out the complete set of deliberate exclusions.

No code changes in this entry -- it is a verification pass confirming the prior six increments'
combined effect actually closed the scope, not a new increment. `cargo build --all-targets`,
`cargo test` (246 lib tests + full integration suite), `cargo clippy -- -W clippy::all` (same 5
pre-existing warnings), and the `SYSML_V2_RELEASE_DIR` validation gate (25/25) all remain green
against the final combined state. `PARSE_AST_VERSION` stays at 34 (last bumped by the
`VariantUsage`/`ActorUsage` entry above).

**Item 4b (the first-class `Membership` node item from the "Parser work still required" gaps doc)
is now complete.** The scope-boundary list every prior entry in this rollout carried forward is
empty except for the small set of struct-level, BNF-confirmed exclusions listed above -- there is
no remaining "not yet covered" struct family.

### Changed: `VariantUsage`/`ActorUsage` join the `Membership` rollout with new grammar-backed kinds; `MetadataKeywordUsage` confirmed out of scope

Resolves the three "unverified against BNF" structs the "Item 4b final sweep" entry flagged
(`VariantUsage`, `MetadataKeywordUsage`, `ActorUsage`) by actually checking each production in
`sysml-v2-release/bnf/SysML-textual-bnf.kebnf`, per the task's "don't invent fields with no grammar
backing" discipline used throughout this whole backlog.

**`VariantUsage`** (`src/ast/structure.rs`, the `variant ...;` member inside a `variation part def`
body) -- confirmed **in scope**: BNF `VariantUsageMember : VariantMembership = MemberPrefix
'variant' ownedVariantUsage = VariantUsageElement` carries its own `MemberPrefix` (visibility-
legal) and is explicitly typed as a distinct `VariantMembership` kind in the grammar itself, not a
plain `FeatureMembership`. Added `membership: Membership` with a **new**
`MembershipKind::VariantMembership` variant (`src/ast/membership.rs`, plus a `Membership::variant`
convenience constructor) rather than reusing `FeatureMembership`, since the BNF names it
distinctly. `variant_usage` (`src/parser/part/usage.rs`) previously accepted no visibility prefix at
all -- confirmed by probing `variation part def P { variant part v1: V1; }` vs. a `private`-prefixed
variant -- now calls `lex::visibility_prefix` at its start, threading the resulting `Membership`
through all five of its internal branches (typed `part`/`attribute`/`item`/`port` forms and the
untyped bare-reference form).

**`ActorUsage`** (`src/ast/requirement.rs`, distinct from the larger `RequirementActorDecl`/
`ActorDecl`) -- confirmed **in scope**: BNF `ActorMember : ActorMembership = MemberPrefix
ownedRelatedElement += ActorUsage` also carries its own `MemberPrefix` and its own distinctly-named
`ActorMembership` kind. Added `membership: Membership` with a **new**
`MembershipKind::ActorMembership` variant (plus `Membership::actor`). `actor_usage`
(`src/parser/usecase.rs`) previously accepted no visibility prefix -- now calls
`lex::visibility_prefix` at its start, ordered before the `actor` keyword.

**`MetadataKeywordUsage`** (`src/ast/structure.rs`, the `#keyword` annotation shorthand) --
confirmed **out of scope, for real grammar reasons**: its production is `PrefixMetadataMember :
OwningMembership = '#' ownedRelatedElement = PrefixMetadataUsage` -- no `MemberPrefix` anywhere in
this production, unlike every other struct touched by this rollout. The `#` sigil is the entire
prefix; there is no legal position for `private`/`protected`/`public` before it anywhere in the
grammar. Left with no `membership` field, matching the PAR-003b `unique`/`readonly`/`variable`
precedent for confirmed (not guessed) grammar exclusions.

No test-fixture struct-literal ripple and no `src/ast/mod.rs` normalize-match ripple -- neither
`VariantUsage` nor `ActorUsage` has hand-built literal construction sites or a dedicated normalize
helper.

`PARSE_AST_VERSION` bumped 33 -> 34. Added five regression tests locking in visibility capture (and
the new `VariantMembership`/`ActorMembership` kinds) across both the typed and untyped
`variant_usage` forms and `actor_usage` (`src/parser/part/usage.rs`, `src/parser/usecase.rs`). Full
`cargo test` (246 lib tests + full integration suite), `cargo clippy -- -W clippy::all` (same 5
pre-existing warnings, zero new), and the full `SYSML_V2_RELEASE_DIR` validation gate (25/25) are
green, with **zero validation snapshot regeneration required** this increment.

This closes the "three unverified-against-BNF structs" item from the "Item 4b final sweep" entry:
two were genuine gaps (now fixed, with new grammar-backed `MembershipKind` variants), one is a
confirmed, documented exclusion.

### Changed: `Membership` rollout extended to the view family (`ViewDef`/`ViewUsage`/`ViewpointDef`/`ViewpointUsage`/`RenderingDef`/`RenderingUsage`/`ViewRenderingUsage`)

Sixth increment of the Item 4b final-sweep follow-up list, and the last of the "same mechanical
shape" batch the sweep entry called out as cheap, high-confidence follow-up work. Landed as one
increment (all seven structs, `src/ast/view.rs`/`src/parser/view.rs`) since they share one file and
one mechanical shape, matching the `RequirementUsage`-family precedent from earlier in this rollout.
Adds `membership: Membership` to `ViewDef`/`ViewpointDef`/`RenderingDef` (`kind:
OwningMembership`) and `ViewUsage`/`ViewpointUsage`/`RenderingUsage`/`ViewRenderingUsage` (`kind:
FeatureMembership`).

Confirmed all seven productions legally carry a visibility prefix before writing any code:
`ViewDefinition`/`ViewpointDefinition`/`RenderingDefinition` are all `OccurrenceDefinitionPrefix`-
backed, `ViewUsage`/`ViewpointUsage`/`RenderingUsage` are all `OccurrenceUsagePrefix`-backed, and
`ViewRenderingMember : ViewRenderingMembership = MemberPrefix 'render' ownedRelatedElement +=
ViewRenderingUsage` explicitly carries its own `MemberPrefix` (the same `render r1 : R1;` member
form nested inside a view/rendering definition body) -- all confirmed against
`SysML-textual-bnf.kebnf`'s Clause 8.2.2.26.

**Found the same genuine parsing gap an eleventh time, across all seven parsers.** None of
`view_def`, `viewpoint_def`, `rendering_def` (`DefinitionPrefixOptions`-routed), or the hand-rolled
`view_usage`, `viewpoint_usage`, `rendering_usage`, `view_rendering_usage` accepted a
`private`/`protected`/`public` prefix before this increment -- confirmed by probing `package P {
private view def V1; }` and `package P { view v: V1 { private render r1 : R1; } }` against the
pre-change parser (both fell through to recovery). Fixed the three `*Def` parsers via
`.with_captured_visibility()`, and the four hand-rolled `*Usage` parsers via a direct
`lex::visibility_prefix` call at each one's start (ordered before the existing `abstract` prefix on
`view_usage`/`viewpoint_usage`/`rendering_usage`; `view_rendering_usage` has no `abstract` prefix of
its own).

No test-fixture struct-literal ripple and no `src/ast/mod.rs` normalize-match ripple -- none of the
seven structs have hand-built literal construction sites or dedicated normalize helpers in this
crate.

`PARSE_AST_VERSION` bumped 32 -> 33. Added eleven regression tests locking in visibility capture and
the no-prefix default across the family (`src/parser/view.rs`). Full `cargo test` (241 lib tests +
full integration suite), `cargo clippy -- -W clippy::all` (same 5 pre-existing warnings, zero new),
and the full `SYSML_V2_RELEASE_DIR` validation gate (25/25) are green, with **zero validation
snapshot regeneration required** this increment.

Updates the Item 4b scope-boundary list: the entire view family is no longer in the "not yet
covered" set. This closes the "same mechanical shape" batch the "Item 4b final sweep" entry called
out; still not covered: `VariantUsage`/`MetadataKeywordUsage`/`ActorUsage` (the three
unverified-against-BNF structs) -- see the next increment.

### Changed: `Membership` rollout continues to `ConstraintDef`/`CalcDef`/`CalcUsage`

Fifth increment of the Item 4b final-sweep follow-up list. Adds `membership: Membership` to
`ConstraintDef` (`src/ast/view.rs`, `kind: OwningMembership`), `CalcDef` (`kind:
OwningMembership`), and `CalcUsage` (`kind: FeatureMembership`).

**Found the same genuine parsing gap a tenth time, but with a twist**: unlike every prior struct in
this rollout, `constraint_def` and `parse_calc_def` (`src/parser/constraint.rs`) already had *some*
visibility handling -- both used `DefinitionPrefixOptions::with_private()`
(`VisibilityPrefix::OptionalPrivate`), which matched a bare `private` prefix but **discarded** it
(never populated `DefinitionPrefixResult::visibility`) and, unlike `Captured`, did not accept
`protected`/`public` at all. Both switched to `.with_captured_visibility()`, a strict superset (adds
`protected`/`public` support and captures the result instead of discarding it) confirmed
behavior-preserving for every previously-accepted input. `calc_usage` (hand-rolled, no
`DefinitionPrefixOptions` involved) had no visibility handling of any kind and now calls
`lex::visibility_prefix` directly at its start, same as every other hand-rolled `*_usage` parser in
this rollout.

**Removed the now-dead `VisibilityPrefix::OptionalPrivate` variant and
`DefinitionPrefixOptions::with_private()`** (`src/parser/definition_prefix.rs`) -- `constraint`/
`calc` were the only two call sites (per that enum variant's own doc comment), and both migrated to
`Captured` above, so keeping the discard-only mode around would have been orphaned dead code (it
was in fact flagging `cargo build`'s `dead_code` lint until removed). The one unit test exercising
`OptionalPrivate`'s `private`-before-`abstract` ordering (`prefix_private_before_abstract_constraint`,
`src/parser/definition_prefix.rs`) was updated to use `.with_captured_visibility()` instead, keeping
the same ordering assertion and additionally asserting the now-captured `visibility` field.

No test-fixture struct-literal ripple and no `src/ast/mod.rs` normalize-match ripple -- none of the
three structs have hand-built literal construction sites or dedicated normalize helpers in this
crate (`ConstraintDef`/`CalcDef`/`CalcUsage` all use the whole-value clone path where they appear in
body enums).

`PARSE_AST_VERSION` bumped 31 -> 32. Added six regression tests locking in visibility capture and
the no-prefix default for `constraint_def`/`calc_def`/`calc_usage` (`src/parser/constraint.rs`).
Full `cargo test` (231 lib tests + full integration suite), `cargo clippy -- -W clippy::all` (same 5
pre-existing warnings, zero new -- the `OptionalPrivate`/`with_private` dead-code warnings introduced
by this increment's own migration were fixed by removing the dead code rather than suppressed), and
the full `SYSML_V2_RELEASE_DIR` validation gate (25/25) are green, with **zero validation snapshot
regeneration required** this increment.

Updates the Item 4b scope-boundary list: `ConstraintDef`/`CalcDef`/`CalcUsage` are no longer in the
"not yet covered" set. Still not covered: the view family and the three unverified-against-BNF
structs -- same reasoning as the "Item 4b final sweep" entry below.

### Changed: `Membership` rollout continues to `OccurrenceDef`/`OccurrenceUsage`/`SuccessionUsage`

Fourth increment of the Item 4b final-sweep follow-up list. Adds `membership: Membership` to
`OccurrenceDef` (`src/ast/structure.rs`, `kind: OwningMembership`), `OccurrenceUsage` (`kind:
FeatureMembership`), and `SuccessionUsage` (`kind: FeatureMembership`).

**Found the same genuine parsing gap a ninth time.** `occurrence_def` (`src/parser/occurrence.rs`)
never accepted a `private`/`protected`/`public` prefix -- confirmed by probing `package P { private
occurrence def O1; }` against the pre-change parser (fell through to recovery). Fixed via
`.with_captured_visibility()` on its `DefinitionPrefixOptions`.

**`OccurrenceUsage`'s four real member-position entry points** (`src/parser/occurrence_body.rs`)
-- `occurrence_usage`, `individual_usage`, `snapshot_usage`, `timeslice_usage` -- each independently
verified against the BNF first: `OccurrenceUsage`/`IndividualUsage`/`PortionUsage` (the
`snapshot`/`timeslice` production) are all `OccurrenceUsagePrefix`-backed (`BasicUsagePrefix` +
optional `individual`/portion-kind), so all four legally carry a visibility prefix and each now
calls `lex::visibility_prefix` at its own start (threaded through the shared `occurrence_usage_tail`
helper via a new `membership: Membership` parameter, since each entry point captures its own
distinct visibility before delegating).

**`then_timeslice_usage`** (the `then timeslice ...` succession-continuation form) does **not** get
real visibility capture -- confirmed against the BNF this is not a distinct production with its own
`BasicUsagePrefix` the way the other four are (no `ThenTimeSliceUsage`/similar production exists
anywhere in `SysML-textual-bnf.kebnf`; `timeslice`/`snapshot` only appear via the shared
`PortionKind` alternative on `OccurrenceUsagePrefix`). Treated as an ad hoc site, `visibility: None`,
same as this rollout's other no-grammar-backing sites, and documented inline on the function.

**`succession_usage`** (the standalone `succession ... first ... then ...;` form,
`src/parser/occurrence_body.rs`) also gets real visibility capture: BNF `SuccessionAsUsage =
UsagePrefix ('succession' UsageDeclaration)? 'first' ... 'then' ...` is `UsagePrefix`-backed (which
includes visibility), and this parser is invoked directly from `occurrence_body_element`'s real
member-position dispatch, not a payload-sharing helper -- confirmed the same way `allocate_usage`
was confirmed in this session's first increment.

`src/ast/mod.rs`'s dedicated `normalize_occurrence_def` helper needed a one-line
`membership: o.membership.clone()` addition; `OccurrenceUsage`/`SuccessionUsage` have no dedicated
normalize functions and use the whole-value clone path, and neither has hand-built literal
construction sites in the test suite.

`PARSE_AST_VERSION` bumped 30 -> 31. Added nine regression tests locking in visibility capture (and
`then_timeslice_usage`'s deliberate lack of it) across `occurrence_def`, `occurrence_usage`,
`individual_usage`, `snapshot_usage`, `timeslice_usage`, `then_timeslice_usage`, and
`succession_usage` (`src/parser/occurrence.rs`, `src/parser/occurrence_body.rs`). Full `cargo test`
(225 lib tests + full integration suite), `cargo clippy -- -W clippy::all` (same 5 pre-existing
warnings, zero new), and the full `SYSML_V2_RELEASE_DIR` validation gate (25/25) are green, with
**zero validation snapshot regeneration required** this increment.

Updates the Item 4b scope-boundary list: `OccurrenceDef`/`OccurrenceUsage`/`SuccessionUsage` are no
longer in the "not yet covered" set. Still not covered: `ConstraintDef`, `CalcDef`/`CalcUsage`, the
view family, and the three unverified-against-BNF structs -- same reasoning as the "Item 4b final
sweep" entry below.

### Changed: `Membership` rollout continues to `MetadataDef`/`MetadataUsage`/`EnumDef`/`EnumerationUsage`

Third increment of the Item 4b final-sweep follow-up list. Adds `membership: Membership` to
`MetadataDef` (`src/ast/structure.rs`, `kind: OwningMembership`), `MetadataUsage` (`kind:
FeatureMembership`), `EnumDef` (`kind: OwningMembership`), and `EnumerationUsage`
(`src/ast/requirement.rs`, `kind: FeatureMembership`) -- `EnumerationUsage` already had `is_end`
from the earlier modifier-completeness audit item; this adds the still-missing `membership`
alongside it.

**Found the same genuine parsing gap an eighth time, across all four parsers.** None of
`metadata_def` (`src/parser/metadata.rs`), `metadata_usage`, `enum_def` (`src/parser/enumeration.rs`),
or `enum_usage` accepted a `private`/`protected`/`public` prefix before this increment -- confirmed
by probing `package P { private metadata def M1; }` and `package P { private enum def E1; }`
against the pre-change parser (both fell through to recovery). Fixed `metadata_def`/`enum_def` via
`.with_captured_visibility()` on their `DefinitionPrefixOptions`, and `metadata_usage`/`enum_usage`
via a direct `lex::visibility_prefix` call at each one's start. `enum_usage`'s visibility capture is
ordered before its existing `is_end` prefix check (visibility, then `end`, then the `enum` keyword),
matching `attribute_usage`'s established `visibility_prefix` -> `EndUsagePrefix`/`RefPrefix` ordering
from the modifier-completeness audit.

`src/ast/mod.rs`'s dedicated `normalize_metadata_def`/`normalize_enum_def`/
`normalize_enumeration_usage` helpers each needed a one-line `membership: ...clone()` addition (they
null out individual fields rather than whole-value-clone); `MetadataUsage` has no dedicated
normalize function and uses the whole-value clone path. No test-fixture struct-literal ripple --
none of the four structs have hand-built literal construction sites in the test suite.

`PARSE_AST_VERSION` bumped 29 -> 30. Added twelve regression tests locking in visibility capture and
the no-prefix default (`src/parser/metadata.rs`, `src/parser/enumeration.rs`). Full `cargo test`
(215 lib tests + full integration suite), `cargo clippy -- -W clippy::all` (same 5 pre-existing
warnings, zero new), and the full `SYSML_V2_RELEASE_DIR` validation gate (25/25) are green, with
**zero validation snapshot regeneration required** this increment.

Updates the Item 4b scope-boundary list: `MetadataDef`/`MetadataUsage`/`EnumDef`/`EnumerationUsage`
are no longer in the "not yet covered" set. Still not covered:
`OccurrenceDef`/`OccurrenceUsage`/`SuccessionUsage`, `ConstraintDef`, `CalcDef`/`CalcUsage`, the view
family, and the three unverified-against-BNF structs -- same reasoning as the "Item 4b final sweep"
entry below.

### Changed: `Membership` rollout continues to `StateDef`/`StateUsage`/`IndividualDef`/`InterfaceDef`

Second increment of the Item 4b final-sweep follow-up list. Adds `membership: Membership` to
`StateDef` (`src/ast/behavior.rs`, `kind: OwningMembership`), `StateUsage` (`kind:
FeatureMembership`), `IndividualDef` (`src/ast/structure.rs`, `kind: OwningMembership`), and
`InterfaceDef` (`src/ast/structure.rs`, `kind: OwningMembership`) -- `Transition` (also in
`state.rs`) is a distinct control-flow construct with no independent membership form of its own and
was left untouched, matching this rollout's precedent of only wiring the field onto real
member-bearing `*Def`/`*Usage` structs.

**Found the same genuine parsing gap a seventh time, across all four parsers.** None of `state_def`
(`src/parser/state.rs`), `state_usage`, `individual_def` (`src/parser/individual.rs`), or
`parse_interface_def` (`src/parser/interface.rs`, backing both `interface_def` and
`interface_def_required`) accepted a `private`/`protected`/`public` prefix before this increment --
confirmed by probing `package P { private state def S1; }`, `package P { private individual def
I1; }`, and `package P { private interface def I1; }` against the pre-change parser (all fell
through to recovery). Fixed `state_def`/`individual_def`/`parse_interface_def` via
`.with_captured_visibility()` on their `DefinitionPrefixOptions`, and `state_usage` via a direct
`lex::visibility_prefix` call at its start, ordered before the optional `abstract` prefix.

**`ExhibitState`** (`src/ast/structure.rs`, the `exhibit state name ...` shorthand parsed by
`part/body.rs::exhibit_state`) has its own `OccurrenceUsagePrefix`-backed visibility grammar per the
BNF's `ExhibitStateUsage` production, but `ExhibitState` itself has no `membership` field and is not
in this item's scope (it is a distinct struct from `StateUsage`, not one of the eleven families this
sweep covers). Its adapter site in `src/parser/part/usage.rs::exhibit_state_as_state_usage`, which
repackages an already-parsed `ExhibitState` into a `StateUsage` (used where a state usage is
expected but the source wrote the `exhibit state` shorthand instead), therefore has no visibility
data available to thread through and sets `visibility: None`, documented inline as an ad hoc site
per this rollout's established convention -- adding `membership` to `ExhibitState` itself, if ever
needed, is a separate, explicitly out-of-scope follow-up.

One test-fixture struct-literal ripple: `tests/validation/parts_interconnection_2a.rs`'s two
hand-built `InterfaceDef` literals (`interface_def_engine_to_transmission`,
`interface_def_driveshaft`) needed `membership: owning_membership()` added (both source
declarations have no explicit visibility prefix). `src/ast/mod.rs`'s `normalize_interface_def`
needed a one-line `membership: i.membership.clone()` addition; `StateDef`/`StateUsage`/
`IndividualDef` have zero hand-built literal construction sites and their consumers all use the
whole-value `n.value.clone()` path.

`PARSE_AST_VERSION` bumped 28 -> 29. Added twelve regression tests locking in visibility capture
and the no-prefix default (`src/parser/state.rs`, `src/parser/individual.rs`,
`src/parser/interface.rs`). Full `cargo test` (207 lib tests + full integration suite), `cargo
clippy -- -W clippy::all` (same 5 pre-existing warnings, zero new), and the full
`SYSML_V2_RELEASE_DIR` validation gate (25/25) are green, with **zero validation snapshot
regeneration required** this increment.

Updates the Item 4b scope-boundary list: `StateDef`/`StateUsage`/`IndividualDef`/`InterfaceDef` are
no longer in the "not yet covered" set. Still not covered: `MetadataDef`/`MetadataUsage`,
`EnumDef`/`EnumerationUsage`, `OccurrenceDef`/`OccurrenceUsage`/`SuccessionUsage`, `ConstraintDef`,
`CalcDef`/`CalcUsage`, the view family, and the three unverified-against-BNF structs -- same
reasoning as the "Item 4b final sweep" entry below.

### Changed: `Membership` rollout continues to `FlowDef`/`FlowUsage`/`AllocationDef`/`AllocationUsage`

First increment of the Item 4b final-sweep follow-up list (see the "Item 4b final sweep" entry
below for the full remaining scope this continues). Adds `membership: Membership` to `FlowDef`
(`src/ast/behavior.rs`, `kind: OwningMembership`), `FlowUsage` (`kind: FeatureMembership`),
`AllocationDef` (`kind: OwningMembership`), and `AllocationUsage` (`kind: FeatureMembership`).

**Found the same genuine parsing gap a sixth time, across all four parsers.** None of `flow_def`
(`src/parser/flow.rs`), `flow_usage_member`, `allocation_def` (`src/parser/allocation.rs`), or
`allocation_usage` accepted a `private`/`protected`/`public` prefix before this increment --
confirmed by probing `package P { private flow def F1; }` and `package P { private allocation def
A1; }` against the pre-change parser (both fell through to recovery). Fixed `flow_def`/
`allocation_def` via `.with_captured_visibility()` on their `DefinitionPrefixOptions`, and
`flow_usage_member`/`allocation_usage` via a direct `lex::visibility_prefix` call at each one's
start, ordered before the optional `abstract` prefix, matching this rollout's established ordering.

**`allocate_usage`** (`src/parser/allocation.rs`, the bare `allocate a to b;` shorthand form) also
got a `lex::visibility_prefix` call, unlike this rollout's usual "ad hoc site, `visibility: None`"
treatment for shared/no-grammar sites -- confirmed against the BNF first: `AllocationUsage =
OccurrenceUsagePrefix AllocationUsageDeclaration UsageBody` where `AllocationUsageDeclaration :
AllocationUsage = 'allocation' UsageDeclaration ('allocate' ConnectorPart)? | 'allocate'
ConnectorPart` -- both the `allocation ... allocate ...` and bare `allocate ... to ...` forms are
alternatives of the *same* production reachable through the *same* `OccurrenceUsagePrefix`, so the
bare-`allocate` shorthand legally carries a visibility prefix too, and `allocate_usage` is invoked
directly from real member-position call sites (`package.rs`), not a payload-sharing helper with no
visibility grammar of its own -- unlike `AllocationUsage`'s truly ad hoc analogues elsewhere in this
rollout (e.g. `ActionUsage`'s `control_node_payload_stmt` site).

No test-fixture struct-literal ripple (`FlowDef`/`FlowUsage`/`AllocationDef`/`AllocationUsage` have
zero hand-built literal construction sites in the test suite; every consumer in `src/ast/mod.rs`'s
normalize matches uses the whole-value `n.value.clone()` path). `PARSE_AST_VERSION` bumped 27 -> 28.
Added ten regression tests locking in visibility capture and the no-prefix default
(`src/parser/flow.rs`, `src/parser/allocation.rs`), including one covering `allocate_usage`'s
visibility prefix specifically. Regenerated the `function_based_behavior_3a` validation snapshot
(contains `flow`/`message` declarations) whose `Debug` output changed shape from the new field; full
`cargo test` (199 lib tests + full integration suite), `cargo clippy -- -W clippy::all` (same 5
pre-existing warnings, zero new), and the full `SYSML_V2_RELEASE_DIR` validation gate (25/25) are
green.

Updates the Item 4b scope-boundary list: `FlowDef`/`FlowUsage`/`AllocationDef`/`AllocationUsage` are
no longer in the "not yet covered" set. Still not covered: `StateDef`/`StateUsage`, `IndividualDef`,
`InterfaceDef`, `MetadataDef`/`MetadataUsage`, `EnumDef`/`EnumerationUsage`,
`OccurrenceDef`/`OccurrenceUsage`/`SuccessionUsage`, `ConstraintDef`, `CalcDef`/`CalcUsage`, the view
family, and the three unverified-against-BNF structs (`VariantUsage`/`MetadataKeywordUsage`/
`ActorUsage`) -- same reasoning as the "Item 4b final sweep" entry below.

### Changed: `AliasDef`/`Import` join the `Membership` rollout -- closes the two structs deferred since the very first increment

Closes the two struct families every prior entry in this rollout explicitly deferred ("`AliasDef`/
`Import` -- `MembershipKind::Alias`/`MembershipKind::Import` variants exist ... but nothing
constructs them yet"). This is the third and last of this session's three increments (see the two
entries below for `RequirementUsage`-family and `ActionDef`/`ActionUsage`); together they close the
item's confirmed scope and this session runs the final sweep documented below.

**`AliasDef`** gets a non-optional `membership: Membership` field, `kind:
`[`MembershipKind::Alias`]` -- the variant reserved since the rollout's first increment, previously
unconstructed. **Found the same genuine parsing gap a fifth time**: BNF `AliasMember : Membership =
MemberPrefix 'alias' ( '<' memberShortName = NAME '>' )? ( memberName = NAME )? 'for' memberElement
= [QualifiedName] RelationshipBody` (`SysML-textual-bnf.kebnf`) legally permits a
`private`/`protected`/`public` prefix before `alias`, but `alias_def` (`src/parser/alias.rs`) never
parsed one at all before this increment -- confirmed by probing `package P { private alias m for
ISQ::mass; }` against the pre-change parser (fell through to recovery). Fixed by calling the shared
`lex::visibility_prefix` at the very start of `alias_def`, same as every hand-rolled usage parser in
this rollout.

**`Import`** gets `membership: Membership`, `kind:` `[`MembershipKind::Import`]`. **Design
decision, since this struct is different from every other one in this rollout**: `Import` already
had its own `visibility: Option<Visibility>` field from before this item (`src/ast/common.rs`), so
the two options left open by the very first increment's scope-boundary note were: (a) add
`membership: Membership` alongside the old field, keeping both, or (b) replace the old field with
`membership`. This lands **(b), a straight replacement** -- `Import.visibility` already captured
exactly the same information `Membership.visibility` does (an optional
`private`/`protected`/`public` prefix, no separate ownership/kind data worth preserving alongside
it), and grepping the whole crate (`src/`, `tests/`) found no in-crate consumer reading
`Import.visibility` other than its own constructor in `import.rs` -- a dual-field design would only
have added a redundant, confusing field with no compatibility benefit for zero real consumers. The
old field's hand-inlined `opt(alt((tag("public"), tag("private"), tag("protected"))))` visibility
match in `import_` was also replaced by the shared `lex::visibility_prefix` call (for consistency
and span capture), so this is a pure behavior-preserving refactor plus the new wrapper -- `Import`
already had full visibility grammar coverage, so (unlike every other struct in this rollout) there
was no parsing gap to fix here.

Fixed the two downstream `Import` struct-literal construction sites in
`tests/validation/parts_interconnection_2a.rs` (both `public import ...;`) via a new
`public_import_membership()` test helper alongside the fixture's existing
`owning_membership()`/`feature_membership()` helpers. `PARSE_AST_VERSION` bumped 26 -> 27 for the
breaking AST-schema change. Added four regression tests (`alias_def`/`import_` visibility capture
and no-prefix default, `src/parser/alias.rs`, `src/parser/import.rs`). Regenerated the
`parts_tree_1a`, `function_based_behavior_3a`, and `functional_allocation_4a` validation snapshots
(all contain `import` declarations) whose `Debug` output changed shape from the field rename; full
`cargo test`, `cargo clippy -- -W clippy::all` (same 5 pre-existing warnings, zero new), and the
full `SYSML_V2_RELEASE_DIR` validation gate (25/25, including `full_library_suite` which exercises
every `import`/`alias` declaration in the Kernel and Systems libraries) are green.

### Changed: first-class `Membership` node extended to `ActionDef`/`ActionUsage`

Second of this session's three increments. Adds `membership: Membership` to `ActionDef`
(`src/ast/behavior.rs`, `kind: OwningMembership`) and `ActionUsage` (`kind: FeatureMembership`).
**Found the same genuine parsing gap again**: `action_def` (`src/parser/action.rs`) never accepted
a `private`/`protected`/`public` prefix -- confirmed by probing `package P { private action def
Foo; }` pre-change. Fixed via `.with_captured_visibility()` on `action_def`'s
`DefinitionPrefixOptions`, and a direct `lex::visibility_prefix` call at the start of the primary
`action_usage` parser (`src/parser/action.rs`), matching every hand-rolled usage parser in this
rollout.

`ActionUsage` has a second, ad hoc construction site with no visibility grammar of its own:
`control_node_payload_stmt` (`src/parser/payload.rs`), the standalone `accept`/`send`
control-node-statement shorthand (e.g. `accept msg : Type;` as its own statement, not part of an
`action ...` declaration) -- this always sets `visibility: None`, matching this rollout's
established convention for ad hoc, no-visibility-grammar sites (see `AttributeUsage`'s three ad hoc
sites in the item's first increment).

No test-fixture struct-literal ripple (`ActionDef`/`ActionUsage` have zero hand-built literal
construction sites in the test suite); only `src/ast/mod.rs`'s dedicated `normalize_action_def`/
`normalize_action_usage` helpers needed a one-line `membership: ...clone()` addition (they null out
individual fields rather than whole-value-clone). `PARSE_AST_VERSION` bumped 25 -> 26. Added four
regression tests locking in visibility capture and the no-prefix default for `action_def`/
`action_usage` (`src/parser/action.rs`). All three gates green (see the combined gate run noted in
the entry above for the full three-increment session).

### Changed: first-class `Membership` node extended to the `RequirementUsage`-family (`RequirementDef`/`RequirementUsage`/`ConcernUsage`/`CaseDef`/`CaseUsage`/`AnalysisCaseDef`/`AnalysisCaseUsage`/`VerificationCaseDef`/`VerificationCaseUsage`/`UseCaseDef`/`UseCaseUsage`)

First of this session's three increments closing the item's confirmed remaining scope (see the
"still not covered" list at the bottom of the previous `ConnectionDef`/`ConnectionUsageMember`
entry). Landed as one increment rather than several smaller ones because every struct in this list
shares one of two parser helpers (`parse_definition_prefix` for every `*Def`, and either a shared
payload builder or a small hand-rolled `case_like_usage_body`/`use_case_usage_tail` helper for every
`*Usage`), so the mechanical shape is identical across all eleven structs -- splitting further would
not have reduced risk, only increased the number of gate cycles for no benefit. Confirmed the
family's exact membership by reading `src/ast/requirement.rs` in full first, per the task's own
instruction not to guess: it covers `RequirementDef`/`RequirementUsage` (`src/parser/requirement.rs`),
`ConcernUsage` (same file -- no separate `ConcernDef` struct exists in this AST; see below),
`CaseDef`/`CaseUsage`/`AnalysisCaseDef`/`AnalysisCaseUsage`/`VerificationCaseDef`/
`VerificationCaseUsage` (`src/parser/case.rs`), and `UseCaseDef`/`UseCaseUsage`
(`src/parser/usecase.rs`). All eleven get a non-optional `membership: Membership` field, `kind:
OwningMembership` on the five `*Def` structs and `kind: FeatureMembership` on the six `*Usage`
structs.

**Found the same genuine parsing gap a fourth time, across all five `*Def` parsers and four of the
six `*Usage` parsers.** None of `requirement_def`, `case_def`, `analysis_case_def`,
`verification_case_def`, or `use_case_def` accepted a visibility prefix before this increment
(confirmed the same way as every prior entry: `package P { private requirement def Foo; }` and
siblings all fell through to recovery pre-change) -- fixed via `.with_captured_visibility()` on each
one's `DefinitionPrefixOptions`. The hand-rolled `case_usage`/`analysis_case_usage`/
`verification_case_usage`/`use_case_usage`/`concern_usage` had the same gap -- fixed via a direct
`lex::visibility_prefix` call at each one's start, ordered before the optional `abstract` keyword
(matching this rollout's established prefix ordering: visibility, then abstract, then the type
keyword).

Two structural wrinkles specific to this family, both handled the same way this rollout has handled
every ad hoc/shared-payload site so far (real visibility only at the true member-position parser,
`visibility: None` everywhere else):
- `RequirementUsage`'s payload is built by a single shared function
  (`parse_requirement_usage_payload_with_abstract`) called from three places: the member-position
  `requirement_usage` parser (captures real visibility, overrides the payload's `membership` field
  after the call), `verify_requirement`'s `verify requirement ...` form, and `usecase.rs`'s
  `objective { requirement ... }` form (neither of the latter two has visibility grammar of its
  own, so the payload always builds `visibility: None` and those two callers don't override it).
- `CaseUsage` is similarly shared by `AnalysisCaseUsage`/`VerificationCaseUsage`, which each parse
  their own visibility prefix independently (all three keywords are mutually exclusive
  alternatives, not a shared entry point) and pass the resulting `Membership` into
  `case_like_usage_body` as a parameter rather than re-deriving it. `UseCaseUsage` similarly has two
  construction call sites: the true member-position `use_case_usage` (captures real visibility) and
  `use_case_usage_in_body` (only reachable via the `then use case ...` control-flow production in
  `then_use_case_usage`, which has no visibility grammar of its own -- `visibility: None`).
- `ConcernUsage` has no separate `ConcernDef` struct in this AST even though the BNF has a distinct
  `ConcernDefinition` production -- `concern_usage` already parses both the `concern` and `concern
  def` textual forms into the one `ConcernUsage` struct, a pre-existing design predating this item
  and out of scope to change here; it gets `kind: FeatureMembership` regardless of which textual
  form matched.

No test-fixture struct-literal ripple (all eleven structs have zero hand-built literal construction
sites in the test suite; every consumer in `src/ast/mod.rs`'s normalize matches uses the whole-value
`n.value.clone()` path). `PARSE_AST_VERSION` bumped 24 -> 25. Added ten regression tests locking in
visibility capture and the no-prefix default across the family (`src/parser/requirement.rs`,
`src/parser/case.rs`, `src/parser/usecase.rs`), including one confirming the `verify requirement
...` payload site stays `visibility: None`.

**Combined gate run for all three of this session's increments** (`RequirementUsage`-family above,
`ActionDef`/`ActionUsage`, and `AliasDef`/`Import` below): `cargo build --all-targets`, `cargo test`
(189 lib tests + full integration suite, all green), `cargo clippy -- -W clippy::all` (same 5
pre-existing `large_enum_variant`/`type_complexity` warnings as every prior entry, zero new), and
the full `SYSML_V2_RELEASE_DIR` validation gate (25/25, including `full_library_suite`, which
exercises every `requirement`/`case`/`action`/`import`/`alias` declaration in the real Kernel and
Systems libraries) are green.

### Item 4b final sweep: remaining member-bearing struct families not covered by this rollout

Per the task's closing instruction, swept the whole `src/ast` tree for every `*Def`/`*Usage`-shaped
struct and cross-checked which already have a `membership` field after this session's three
increments land. **This rollout (Item 4b) is not fully complete** -- the sweep found substantially
more member-bearing struct families than the task anticipated when framing this session as the
"last increment." The following are explicitly *not* covered, left as a documented follow-up rather
than guessed at or rushed through with reduced gate discipline:

- **Same mechanical shape as every struct this rollout has already covered** (a `*Def` parser
  routed through `parse_definition_prefix`, needing only `.with_captured_visibility()`, plus a
  sibling `*Usage` parser needing a `lex::visibility_prefix` call at its start) -- expected to be
  cheap, high-confidence follow-up increments of the identical shape as every entry in this
  changelog, deferred purely because this session's scope was bounded to the three items the task
  explicitly named plus this sweep, not because of any grammar or design obstacle:
  `FlowDef`/`FlowUsage` (`src/parser/flow.rs`), `AllocationDef`/`AllocationUsage`
  (`src/parser/allocation.rs`), `StateDef`/`StateUsage` (`src/parser/state.rs`), `IndividualDef`
  (`src/parser/individual.rs`), `InterfaceDef` (`src/parser/interface.rs`), `MetadataDef`/
  `MetadataUsage` (`src/parser/metadata.rs`), `EnumDef`/`EnumerationUsage`
  (`src/parser/enumeration.rs` -- `EnumerationUsage` already has `is_end` from the modifier-audit
  item but no `membership`), `OccurrenceDef`/`OccurrenceUsage`/`SuccessionUsage`
  (`src/parser/occurrence.rs`/`occurrence_body.rs`), `ConstraintDef` (`src/parser/constraint.rs`),
  `CalcDef`/`CalcUsage` (`src/parser/constraint.rs`), and the view family `ViewDef`/`ViewUsage`/
  `ViewpointDef`/`ViewpointUsage`/`RenderingDef`/`RenderingUsage`/`ViewRenderingUsage`
  (`src/parser/view.rs`).
- **`VariantUsage`** (`src/ast/structure.rs`) -- a variant member inside a `variation part def`
  body; not yet checked against the BNF for whether `VariantUsageElement` legally carries its own
  `MemberPrefix` distinct from the nested usage it wraps. Left unverified rather than guessed at;
  should be confirmed against the grammar before either wiring it in or excluding it for real
  (grammar-backed) reasons.
- **`MetadataKeywordUsage`** (`src/ast/structure.rs`) -- the `#keyword` annotation shorthand
  attached to an element; likely closer to an annotation than a first-class member, but not
  confirmed against the BNF's `MetadataUsage`/annotation productions in this session. Same
  "unverified, not excluded for a confirmed reason" caveat as `VariantUsage`.
- **`ActorUsage`** (`src/ast/requirement.rs`, `usecase.rs`'s `actor_usage`, distinct from the
  larger `RequirementActorDecl`/`ActorDecl` already in this AST) -- a use-case-body actor
  declaration; same "same mechanical shape, not yet verified against the BNF's `MemberPrefix`
  applicability at this exact production" status as the two above.
- **Confirmed *not* real memberships, no field needed**: `ThenUseCaseUsage` (`src/ast/
  requirement.rs`) wraps an already-`membership`-bearing `UseCaseUsage` inside the `then use case
  ...` control-flow clause -- it is the clause, not a member, and its wrapped `UseCaseUsage` already
  carries `visibility: None` at that position (see the `RequirementUsage`-family entry above).
  `Objective` (`src/ast/requirement.rs`) similarly wraps an already-`membership`-bearing
  `RequirementUsage` and is not itself a member.

This list should be treated as the new scope-boundary state for any future continuation of Item 4b,
replacing the shorter "still not covered" lists in every entry below.

### Fixed: `PARSE_AST_VERSION` was left at 20 instead of 21 after the Part extension

Found while starting the next `Membership` continuation: the "extended to `PartDef`/`PartUsage`"
entry below documents `PARSE_AST_VERSION` bumped 20 -> 21, but the actual constant in `src/lib.rs`
was still 20 (only the prior 19 -> 20 bump for the `AttributeDef`/`AttributeUsage` entry had
actually landed in code) -- a genuine documentation/code drift in this still-uncommitted working
tree, not a re-interpretation of either entry's intent. Corrected `PARSE_AST_VERSION` to 21 to match
what the Part entry always claimed, before bumping further for this session's own work below.

### Changed: first-class `Membership` node extended to `ConnectionDef`/`ConnectionUsageMember`

Continues the `Membership` rollout (see `ItemDef`/`ItemUsage` above) to `ConnectionDef` and
`ConnectionUsageMember` (`src/ast/structure.rs`). Note the plan's original "`ConnectionUsage`" name
does not exist in the current AST -- the struct backing a nested `connection` usage member (inside a
part definition body or at package level) is `ConnectionUsageMember`, confirmed against
`src/ast/structure.rs` before assuming otherwise (its parser is `connection_usage_member`, shared
between `src/parser/part/body.rs`'s part-body dispatch and `src/parser/package.rs`'s package-level
dispatch -- both call sites automatically pick up the new field with no changes needed of their own,
since they only invoke the shared parser function). Same mechanical shape as every prior entry:
non-optional `membership: Membership`, `kind: OwningMembership` on `ConnectionDef`, `kind:
FeatureMembership` on `ConnectionUsageMember`.

**Found the same genuine parsing gap a third time, in both directions again.** Neither
`connection_def`/`connection_def_required` nor `connection_usage_member` accepted a visibility
prefix before this increment -- confirmed the same way as `PortDef`/`ItemDef`: `package P { private
connection def Foo; }` and `package P { part p: T { private connection c: C; } }` both failed to
parse as visibility-prefixed declarations pre-change. Fixed using the same `.with_captured_visibility()`
infrastructure from the `PortDef`/`PortUsage` increment: both `connection_def` (which also sets
`.with_hash_annotation()` for its def-less `#annotation` form) and `connection_def_required` now set
`.with_captured_visibility()` on their `DefinitionPrefixOptions`; `connection_usage_member` (a
bespoke hand-rolled parser, not routed through `parse_definition_prefix`) calls the shared
`lex::visibility_prefix` directly at its start, same as `port_usage`/`item_usage`/`part_usage`.

Unlike `PortDef`/`PortUsage`, and matching `ItemDef`/`ItemUsage`, **no test-fixture struct-literal
ripple was needed** -- `ConnectionDef`/`ConnectionUsageMember` have zero hand-built literal
construction sites anywhere in the test suite (every existing consumer only pattern-matches and
clones the whole value via `n.value.clone()` in `src/ast/mod.rs`'s normalize matches; only the
dedicated `normalize_connection_def` helper needed a one-line `membership: c.membership.clone()`
addition, since `ConnectionUsageMember`-bearing enum variants use the direct-clone path with no
dedicated normalize function). `cargo test` and the full `SYSML_V2_RELEASE_DIR` validation gate
(25/25) both stayed green with **zero validation snapshot regeneration required**.

`PARSE_AST_VERSION` bumped 23 -> 24. Added seven regression tests locking in visibility capture
(`private`/`protected`/`public` and the no-prefix default) for `connection_def` and
`connection_usage_member` (`src/parser/connection.rs`). All three gates green: `cargo test`, `cargo
clippy -- -W clippy::all` (same pre-existing warnings only, zero new), and the full
`SYSML_V2_RELEASE_DIR` validation gate (25/25).

Updates the scope-boundary list: `ConnectionDef`/`ConnectionUsageMember` are no longer in the "not
yet covered" set. Still not covered: `RequirementUsage`-family, `ActionDef`/`ActionUsage`, etc., and
`AliasDef`/`Import` -- same reasoning as before. This closes the three struct families explicitly
scoped for this continuation (`PortDef`/`PortUsage`, `ItemDef`/`ItemUsage`,
`ConnectionDef`/`ConnectionUsageMember`); further struct families remain a documented follow-up per
the same "start narrow, extend as needed" discipline this whole `Membership` rollout has used.

### Changed: first-class `Membership` node extended to `ItemDef`/`ItemUsage`

Continues the `Membership` rollout (see `PortDef`/`PortUsage` above) to `ItemDef`
(`src/ast/structure.rs`) and `ItemUsage` (`src/ast/requirement.rs` -- note the struct lives outside
`structure.rs` despite the "Item" name; its parsers are in `src/parser/item.rs` regardless). Same
mechanical shape as every prior entry in this rollout: non-optional `membership: Membership`, `kind:
OwningMembership` on `ItemDef`, `kind: FeatureMembership` on `ItemUsage`.

**Found the same genuine parsing gap again, in both directions.** Neither `item_def`/
`item_def_required` (routed through `parse_definition_prefix`, previously with no visibility option
set) nor the hand-rolled `item_usage` accepted a visibility prefix before this increment --
confirmed the same way as `PortDef`/`PortUsage`: `package P { private item def Foo; }` and `package P
{ part p: T { private item q: Q; } }` both failed to parse as visibility-prefixed declarations
pre-change. Fixed using the exact infrastructure the `PortDef`/`PortUsage` increment introduced:
`item_def`'s options now set `.with_captured_visibility()` (the `VisibilityPrefix::Captured` mode
added last increment), and `item_usage` calls the shared `lex::visibility_prefix` directly at its
start, same as `port_usage`/`part_usage`. `directed_item_usage` (the `in`/`out`/`inout item` form
used in port definition bodies) needed no separate change -- it delegates to `item_usage` internally
and inherits its `membership` field automatically; visibility must precede the direction keyword,
same ordering constraint as every other prefix-stacked usage parser in this crate.

Unlike the `PortDef`/`PortUsage` increment, **no test-fixture struct-literal ripple** was needed:
`ItemDef`/`ItemUsage` have zero hand-built literal construction sites in
`tests/validation/parts_interconnection_2a.rs` or anywhere else in the test suite (every existing
consumer only pattern-matches and clones the whole value via `n.value.clone()` in `src/ast/mod.rs`'s
normalize matches, which needed no changes since neither struct had spans to null out). `cargo test`
and the full `SYSML_V2_RELEASE_DIR` validation gate (25/25) both stayed green with **zero validation
snapshot regeneration required** -- the Systems/Full Library sources exercised by that gate contain
no `item`/`item def` declaration whose `Debug` output the gate checks byte-for-byte against a stored
snapshot.

`PARSE_AST_VERSION` bumped 22 -> 23. Added six regression tests locking in visibility capture
(`private`/`protected`/`public` and the no-prefix default) for both `item_def` and `item_usage`
(`src/parser/item.rs`). All three gates green: `cargo test`, `cargo clippy -- -W clippy::all` (same
pre-existing warnings only, zero new), and the full `SYSML_V2_RELEASE_DIR` validation gate (25/25).

Updates the scope-boundary list: `ItemDef`/`ItemUsage` are no longer in the "not yet covered" set.
Still not covered: `ConnectionDef`/`ConnectionUsageMember`, `RequirementUsage`-family,
`ActionDef`/`ActionUsage`, etc., and `AliasDef`/`Import` -- same reasoning as before.

### Changed: first-class `Membership` node extended to `PortDef`/`PortUsage`

Continues the `Membership` rollout (see the `PartDef`/`PartUsage` entry below) to `PortDef`/
`PortUsage` (`src/ast/structure.rs`, `src/parser/port.rs`). Same mechanical shape: a non-optional
`membership: Membership` field, `kind: OwningMembership` on `PortDef`, `kind: FeatureMembership` on
`PortUsage`, visibility captured at the point each parser previously matched-and-discarded (in
`PortUsage`'s case, "previously" means "never matched at all" -- see the gap below) a
`private`/`protected`/`public` prefix.

**Found the same genuine parsing gap `PartDef` had, in two places this time.** Neither
`port_def`/`port_def_required` nor `port_usage` accepted a visibility prefix before this increment
-- confirmed by probing `package P { private port def Foo; }` and `package P { part p: T { private
port q: Q; } }` against the pre-change parser: both fell through to recovery instead of parsing as a
visibility-prefixed `PortDef`/`PortUsage`. Fixed as part of wiring `Membership` in, matching the
`PartDef` precedent (BNF `DefinitionMember`/`UsageMember` productions both legally permit a
visibility prefix wherever a `*Def`/`*Usage` is legal).

`port_usage` (a bespoke hand-rolled parser, not routed through `parse_definition_prefix`) now calls
the shared `lex::visibility_prefix` directly at its very start, same as `part_usage`. `port_def`/
`port_def_required` (both routed through the shared `parse_definition_prefix`/
`DefinitionPrefixOptions` helper, unlike `part_def`) needed a different mechanism: the existing
`VisibilityPrefix::OptionalPrivate` mode on `DefinitionPrefixOptions` only matched-and-discarded a
bare `private` (kept for its two pre-existing `constraint`/`calc` call sites, unchanged here), so a
new `VisibilityPrefix::Captured` mode plus `DefinitionPrefixOptions::with_captured_visibility()`
builder were added (`src/parser/definition_prefix.rs`) that call `lex::visibility_prefix` and thread
the result through two new `DefinitionPrefixResult` fields (`visibility`, `visibility_span`) --
`None`/zero-span for every other existing call site that doesn't opt in, so this is additive and
does not change behavior for `constraint`/`calc`/`state`/`flow`/etc. `port_def`'s options now set
`.with_captured_visibility()` for both the `def`-optional and `def`-required entry points.

Fixed all 24 downstream `PortDef`/`PortUsage` struct-literal construction sites in
`tests/validation/parts_interconnection_2a.rs` (2 `PortDef`, 22 `PortUsage`, including two nested
inside another `PortUsage`'s body that a mechanical brace-matching pass initially missed and were
fixed by hand). `PARSE_AST_VERSION` bumped 21 -> 22. Added six regression tests locking in
visibility capture (`private`/`protected`/`public` and the no-prefix default) for both `port_def`
and `port_usage` (`src/parser/port.rs`). Regenerated the `functional_allocation_4a` validation
snapshot whose `Debug` output changed shape from the new field. All three gates green: `cargo test`,
`cargo clippy -- -W clippy::all` (same pre-existing warnings only, zero new), and the full
`SYSML_V2_RELEASE_DIR` validation gate (25/25).

Updates the scope-boundary list: `PortDef`/`PortUsage` are no longer in the "not yet covered" set.
Still not covered: `ConnectionDef`/`ConnectionUsageMember`, `ItemDef`/`ItemUsage`,
`RequirementUsage`-family, `ActionDef`/`ActionUsage`, etc., and `AliasDef`/`Import` -- same reasoning
as before.

### Changed: first-class `Membership` node extended to `PartDef`/`PartUsage`

Continues the "first-class `Membership` node" item above from `AttributeDef`/`AttributeUsage` to
`PartDef`/`PartUsage`, following the exact mechanical shape that entry's scope-boundary note
predicted: added the `membership: Membership` field (`OwningMembership` on `PartDef`,
`FeatureMembership` on `PartUsage`), captured via `lex::visibility_prefix` (`src/parser/part/def.rs`,
`src/parser/part/prelude.rs`, `src/parser/part/usage.rs`).

**Found a genuine parsing gap, not just discarded data, while doing this**: unlike
`attribute_def`/`attribute_usage`, `part_def` never parsed a `private`/`protected`/`public` prefix
at all. Confirmed by probing `package P { private part def Foo; }` against the pre-change parser: it
fell through to `ExtendedLibraryDecl` recovery instead of parsing as a visibility-prefixed
`PartDef`. The BNF (`DefinitionMember : OwningMembership = MemberPrefix ownedRelatedElement +=
DefinitionElement`) legally permits a visibility prefix before any definition, including
`PartDefinition`, so this is now fixed as part of wiring `Membership` in, not scoped out.

Fixed all 17 downstream `PartDef`/`PartUsage` struct-literal construction sites in
`tests/validation/parts_interconnection_2a.rs` (a hand-built expected-AST fixture) that needed the
new field. `PARSE_AST_VERSION` bumped 20 → 21. Regenerated the `parts_tree_1a` and
`functional_allocation_4a` validation snapshots for the new field's `Debug` shape. All three gates
green: `cargo test`, `cargo clippy -- -W clippy::all` (zero new warnings), and the full
`SYSML_V2_RELEASE_DIR` validation gate (25/25, including the full/systems library suites).

Updates the previous entry's scope-boundary list: `PartDef`/`PartUsage` are no longer in the "not
yet covered" set. Still not covered: `PortDef`/`PortUsage`, `ConnectionDef`/`ConnectionUsage`,
`ItemDef`/`ItemUsage`, `RequirementUsage`-family, `ActionDef`/`ActionUsage`, etc., and
`AliasDef`/`Import` — same reasoning as before.

### Changed: typed `FeatureValue` on `AttributeDef`/`AttributeUsage`/`PartUsage`/`RefDecl`

Closes gaps-doc item 1 ("Parser work still required" backlog, post-PAR-006). `value:
Option<Node<Expression>>` on these four structs discarded which of the BNF `FeatureValue`
production's five legal forms had actually matched -- bare `= expr` (bind), bare `:= expr`
(assign), `default = expr`, `default := expr`, and bare `default expr` -- even though
`value_part` (`attribute.rs`) and `usage_value_part` (`part/usage.rs`) already syntactically
distinguished all five via `alt()` before calling `expression()` and throwing that information
away. The field is now `Option<Node<FeatureValue>>`, where a new `FeatureValue`
(`src/ast/feature_value.rs`) carries `kind: FeatureValueKind` (`Bind` for `=`, `Assign` for `:=`;
bare `default expr` is `Bind`, matching `=`'s semantics), `is_default: bool` (independent of
`kind` -- `default =`, `default :=`, and bare `default expr` all set this), and the wrapped
`expression: Node<Expression>`.

The two near-duplicate parsers were collapsed into one shared `feature_value_part`
(`src/parser/feature_value.rs`), used by both `attribute.rs` and `part::usage`. A few other call
sites construct a `RefDecl`/`AttributeDef`/`AttributeUsage`'s `value` from a bare expression parsed
by a *different*, `=`-only grammar production (the `subsets target = expr` shorthand's optional
value, and the ad hoc `ref` value parses in `action.rs`/`state.rs`/`part/usage.rs`'s
`part_ref_usage` that predate this shared type): these now go through a new
`wrap_bind_expression` helper that packages the bare expression as a non-`default`
`FeatureValueKind::Bind` `FeatureValue`, since `=` is the only operator those productions ever
accepted.

Fixed a real, previously-undetected parsing bug found while writing this item's regression test:
`usage::optional_typings` treated any `:`-prefixed lookahead as the start of a `: Type` typing
clause unless it was `:>` or `:>>`, but never excluded `:=` -- so `attribute foo := 1;` inside a
usage context (e.g. a part definition body) mis-parsed the `:` of `:=` as a typing colon, failed
to find a valid type name after it, and the whole attribute usage fell through to error recovery.
`optional_typings` now also excludes `:=` from that lookahead, matching its existing `:>`/`:>>`
exclusions.

`PARSE_AST_VERSION` bumped 16 -> 17 for the breaking AST-schema change. Added a regression test
covering all five `FeatureValue` forms across all four in-scope structs (`tests/parser/
structure.rs`), including the `:=`-in-part-def-body fix above. Regenerated the `parts_tree_1a`
validation snapshot whose `Debug` output changed shape from this field-type change; full
`cargo test`, `cargo clippy -- -W clippy::all` (zero new warnings/errors), and the
`SYSML_V2_RELEASE_DIR` validation gate (including full/systems library suites) are green.

### Changed: structured relationship targets on `TypingRelationship`/`SubsettingRelationship`

Closes gaps-doc item 2 ("Parser work still required" backlog, post-PAR-006).
`TypingRelationship::target` and `SubsettingRelationship::target` were plain `String`s built by
two lossy joins: `.`-dotted feature-chain segments and `::`-qualified namespace/type segments were
joined into one string with no way to tell them apart afterward (`specialization_target` in
`usage.rs`), and comma-separated multi-target clauses (e.g. `:> Base, Other`) were joined with
`", "`, losing the fact there were multiple distinct targets (`specialization_targets`). Both
fields are now `Vec<Node<RelationshipTarget>>`, where a new `RelationshipTarget` (`src/ast/
relationship_target.rs`) holds an ordered `Vec<RelationshipTargetSegment>`, each segment carrying
its own `name` and an `Option<SegmentSeparator>` (`ColonColon` or `Dot`) recording how it joins to
the previous segment. `first_target()`/`target_display()` convenience methods on both relationship
structs keep the overwhelmingly common single-target case simple for existing callers that only
need the display string.

This is a new, narrow type deliberately kept separate from the existing `FeatureChain`
(`src/ast/feature_chain.rs`, wired into `Expression::FeatureChainRef` for expression-level dot-chain
parsing) -- `FeatureChain` intentionally excludes `::`-qualification and other expression-postfix
concerns, and widening it would have pulled relationship-target parsing into `expr.rs`'s complexity
for no benefit.

Parser changes: `usage.rs`'s `specialization_target`/`specialization_targets` (subsetting-family
`:>`/`:>>`/`::>`/`=>` targets, dot-chains allowed), `typings`/`conjugated_qualified_name` (`:`/
`defined by` targets, no dot-chains), and `specialization.rs`'s
`parse_optional_definition_specialization`/`typing_target_from_header`/
`specializes_from_header_text` (definition-level `:>`/`specializes` and the package-level bare
`: Type` header fallback from the entry above) all now build `RelationshipTarget` segments via a
new `lex::qualified_name_segments` instead of losing structure through `qualified_name`'s joined
`String`. Every `TypingRelationship`/`SubsettingRelationship` construction site from the prior
PAR-004 work (`attribute.rs`, `part/body.rs`) was updated to match. Plain `type_name: String`
display fields on usage structs (e.g. `PartUsage.type_name`, unrelated to these two relationship
types) keep their prior joined-string behavior via a new `targets_display_string` helper, so this
change is AST-shape-only for those fields -- no parsing behavior changed for them.
`PARSE_AST_VERSION` bumped 15 -> 16 for the breaking AST-schema change.

Added regression tests locking in that a multi-target `:>` clause stays as two distinct
`RelationshipTarget`s rather than one joined string, and that `Vehicle::mass.value`'s `::` and `.`
joins stay distinguishable in the segment list (`src/parser/usage.rs`). Regenerated the two
`sysml-v2-release` validation snapshots (`parts_tree_1a`, `functional_allocation_4a`) whose
`Debug` output changed shape from this field-type change; both were confirmed to still parse
correctly against the real Systems Library and Full Library gates
(`SYSML_V2_RELEASE_DIR=... cargo test --test validation -- --include-ignored`).

### Fixed: package-level bare `: Type` header silently dropped the type reference

Found while scoping PAR-002 work (flagged there as out of scope, fixed separately): the shared
`parse_definition_prefix`/`parse_optional_definition_header_after_identification` header parsing
used by the package-level, `def`-optional `port`, `item`, `connection`, and `constraint`/`calc`
def parsers (kept `DefKeywordMode::Optional` per `definition_prefix.rs`'s module doc, to accept
the real Systems Library's bare `def`-less namespace-level forms) captured a `:>`/`specializes`
clause when present but otherwise discarded the entire `: Type` header text once
`specializes_from_header_text` found no `:>`, with nothing downstream to catch the loss. A
package-level declaration with only a plain type, e.g. `port p1: MyPortType;`, parsed successfully
but produced `PortDef { specializes: None, .. }` -- the `MyPortType` reference vanished with no
diagnostic.

`specialization.rs::parse_optional_definition_header_after_identification` now falls back to
parsing the bare type as a `Typing`-kind `TypingRelationship` (via a new `typing_target_from_header`
helper reusing the existing `qualified_name` lexer, handling the `~`-conjugated form too) when no
`:>`/`specializes` clause is present, instead of returning `None`. This reuses the existing
`specializes: Option<Node<TypingRelationship>>` field already on `PortDef`/`ItemDef`/
`ConnectionDef`/etc. -- `TypingRelationship::kind` already distinguished `Typing` from
`Subclassification` (PAR-004 item 1) but nothing previously populated a package-level `Typing`
variant through this path, so no AST schema change or `PARSE_AST_VERSION` bump was needed. The
existing combined library-shorthand form (`: Type[mult] nonunique :> Base`) is unaffected: when a
`:>`/`specializes` clause is present it still wins, matching prior (tested) behavior.

### Changed: modifier-completeness audit -- `derived`/`constant`/direction swept onto `PartUsage`/`PortUsage`, `end` added

Closes gaps-doc item 3 ("Parser work still required" backlog, post-PAR-006), a completeness audit
of eight usage-prefix modifier concepts against `sysml-v2-release/bnf/*.kebnf`. Re-verified each
finding against the current codebase (post Items 1/2) before writing any code:

- **`unique`/`readonly`**: confirmed no textual grammar production anywhere in
  `sysml-v2-release/bnf/*.kebnf` (only `nonunique` exists as a real keyword; `readonly` appears
  only in the separate graphical-notation BNF, `SysML-graphical-bnf.kgbnf`, not the textual one).
  Out of scope, matching the PAR-003b precedent of not inventing fields with no textual syntax.
- **`variable`**: re-checked the grammar directly -- no `variable`/`'var'` keyword production
  exists anywhere in `SysML-textual-bnf.kebnf`. KerML's own `EndFeaturePrefix`/`BasicFeaturePrefix`
  productions (`KerML-textual-bnf.kebnf`) do have `isVariable ?= 'var'`/`'const' { isVariable =
  true }`, but this parser targets the SysML textual notation (`SysML-textual-bnf.kebnf`'s
  `RefPrefix` uses `'derived'`/`'constant'` instead, already typed as `is_derived`/`is_constant`),
  not KerML's textual notation. Out of scope; no field added.
- **Reference/composite ownership**: confirmed `RefDecl` already structurally captures this
  distinction -- every body enum that can contain a `ref`-declared feature carries a dedicated
  `Ref(Node<RefDecl>)` (or `RefDecl(Node<RefDecl>)`) variant, populated by a separate `ref`-keyword
  parser path (`part_ref_usage`, `action_ref_decl`, `connection.rs`/`interface.rs`/`state.rs`'s
  `ref_decl`/`state_ref`), coexisting alongside the ordinary `PartUsage`/`ItemUsage`/etc. member
  variants in the same enums. Which variant a member parses into already *is* the reference-vs-
  composite distinction; the BNF's only `isComposite` production is on unrelated action control-node
  keywords (`merge`/`decide`/`join`/`fork`), not feature ownership. Not a gap; no field added.
- **`derived`/`constant`**: were typed as `is_derived`/`is_constant: bool` on `AttributeUsage` only.
  BNF `RefPrefix` (§8.2.2.6.2) is reachable through `OccurrenceUsagePrefix -> BasicUsagePrefix ->
  RefPrefix` for every occurrence-based usage kind, confirmed for `PartUsage`
  (`PartUsage = OccurrenceUsagePrefix 'part' Usage`) and `PortUsage`
  (`PortUsage = OccurrenceUsagePrefix 'port' Usage`) specifically. Added `is_derived`/`is_constant:
  bool` to both, parsed via the same `derived`/`constant` keyword-prefix pattern `AttributeUsage`
  already used (`part/usage.rs::part_usage`, `port.rs::port_usage`). `ItemUsage` already had
  `direction: Option<InOut>` from a prior increment and needed no change.
- **`direction`**: swept `Option<InOut>` onto `PartUsage`/`PortUsage` alongside `derived`/`constant`
  above (same `RefPrefix` production carries all three), reusing the existing
  `attribute::direction_prefix` parser. `AttributeUsage`, `PerformInOutBinding`, `ItemUsage`, and
  the `RequirementUsage`-family already had it from prior increments.
- **`end`** (`isEnd ?= 'end'`): confirmed a genuine gap. BNF `UnextendedUsagePrefix : Usage =
  EndUsagePrefix | BasicUsagePrefix` makes `end` and `RefPrefix`'s `derived`/`constant`/direction
  mutually exclusive alternatives (not combinable), reachable only through the full `UsagePrefix`
  production, used by exactly four usage kinds: `AttributeUsage`, `EnumerationUsage`,
  `BindingConnectorAsUsage`, `SuccessionAsUsage`. Added `is_end: bool` to `AttributeUsage`
  (`structure.rs`) and `EnumerationUsage` (`requirement.rs`), parsed in `attribute_usage` and
  `enum_usage` respectively as a mutually-exclusive alternative to the `derived`/`constant` prefix
  (matching the BNF's `isEnd` XOR `RefPrefix` structure). Left `Bind`/`SuccessionUsage` (the AST
  types for `BindingConnectorAsUsage`/`SuccessionAsUsage`) unchanged: no occurrence of a
  keyword-prefixed `end bind`/`end succession`/anonymous `end`-prefixed succession was found
  anywhere in the Systems Library, Kernel Library, or example sources the validation gate exercises,
  and their prefix-parsing entry points are more structurally invasive to extend; flagged as a
  narrower follow-up if a real model ever needs it, rather than speculatively wired now.
  Separately confirmed this is unrelated to the existing `EndDecl`/`end_decl` construct
  (`connection.rs`/`interface.rs`), which models a different grammar production entirely (a
  named connector-end declaration, `end name : Type;` / `DefaultInterfaceEnd`) that this parser
  already handles.

`PARSE_AST_VERSION` bumped 17 -> 18 for the breaking AST-schema change (new fields on
`PartUsage`/`PortUsage`/`AttributeUsage`/`EnumerationUsage`). Added regression tests covering all
new fields and their defaults (`src/parser/attribute.rs`, `tests/parser/structure.rs`).
Regenerated the two `sysml-v2-release` validation snapshots (`parts_tree_1a`,
`functional_allocation_4a`) whose `Debug` output changed shape from the new fields; full
`cargo test`, `cargo clippy -- -W clippy::all` (zero new warnings), and the `SYSML_V2_RELEASE_DIR`
validation gate (including the full/systems library suites) are green.

### Changed: structured `AliasDef.target`

Closes gaps-doc item 4a ("Parser work still required" backlog, post-PAR-006). `AliasDef.target`
(the `for` clause of `alias m for ISQ::mass;`) had the same lossy-textual-target problem item 2
already fixed for `TypingRelationship`/`SubsettingRelationship`: it was a plain `String` built by
`qualified_name`'s `::`-join, with no span and no way to distinguish `::`-qualified segments from
one another once joined. It's now a single `RelationshipTarget`
(`src/ast/relationship_target.rs`, introduced by item 2), holding the same ordered
`Vec<RelationshipTargetSegment>`/`Option<SegmentSeparator>` shape plus its own span. Unlike
`TypingRelationship`/`SubsettingRelationship::target`, this is a bare `RelationshipTarget`, not a
`Vec<Node<RelationshipTarget>>` -- an alias target is always exactly one qualified name per the
BNF's `memberElement = [QualifiedName]` (no comma-separated multi-target concept exists for
`alias ... for`), so the plural wrapper item 2 introduced for `:`/`:>` clauses doesn't apply here.

`src/parser/alias.rs::alias_def` now builds the target via the existing `lex::qualified_name_segments`
(the same segment-building helper item 2's `specialization_target`/`conjugated_qualified_name`
already use) instead of the joined-`String` `qualified_name`, and records the target's own span
around just the qualified-name text (not the whole `alias ... ;` clause).

`PARSE_AST_VERSION` bumped 18 -> 19 for the breaking AST-schema change. Added regression tests
covering both a `::`-qualified alias target (`alias m for ISQ::mass;`) and a bare single-segment
name (`tests/parser/structure.rs`). Regenerated the `function_based_behavior_3a` validation
snapshot (the Systems Library's `alias Torque for ISQ::TorqueValue;` re-export shorthand) whose
`Debug` output changed shape from this field-type change; full `cargo test`,
`cargo clippy -- -W clippy::all` (zero new warnings), and the `SYSML_V2_RELEASE_DIR` validation
gate (including the full/systems library suites) are green.

### Changed: first-class `Membership` node (scoped start, `AttributeDef`/`AttributeUsage` only)

Closes gaps-doc item 4b ("Parser work still required" backlog, post-PAR-006) -- the confirmed-scope
"full architectural treatment" alternative rather than a minimal field patch, but landed as its own
multi-increment sub-effort per the plan, following the same "start narrow, extend as needed"
discipline PAR-004 used for `TypingRelationship`/`SubsettingRelationship`/`ConnectionEnd`/
`InterfaceEnd`. Every def/usage element previously lived as a bare, undifferentiated child in its
owning body's `Vec<Node<XBodyElement>>` -- ownership, visibility, and membership *kind* were not
represented independently of which enum variant the element happened to parse into, and an explicit
`private`/`protected`/`public` prefix (matched by `attribute_def`/`attribute_usage` for years, per
this crate's history with `DefinitionPrefixOptions::with_private()`-style prefix parsing) was
consumed and thrown away rather than captured anywhere.

New types (`src/ast/membership.rs`): `MembershipKind` (`OwningMembership` -- a nested `*Def` that
becomes a new named member of its owning namespace; `FeatureMembership` -- a nested `*Usage` that
contributes a feature to its owning type; `Import` and `Alias`, reserved for the still-unmigrated
`Import`/`AliasDef` struct families noted below, not yet constructed by any parser) and
`Membership { kind, visibility: Option<Visibility>, span }`, reusing the existing `Visibility` enum
(`src/ast/common.rs`). `Membership::owning`/`Membership::feature` are convenience constructors for
the two kinds actually wired up this increment.

**Design decision -- direct field, not a generic wrapper.** Of the two shapes considered (wrap every
body-enum element in a generic `Member<T> { membership, element }`, vs. add a `membership: Membership`
field directly to the shared element structs), this lands the direct-field approach: wrapping every
`Vec<Node<XBodyElement>>` in the crate would have been the single largest mechanical change in this
entire backlog for uniformity most consumers don't need, whereas a direct field lets each struct
family be migrated independently and matches the deliberately incremental style every prior PAR/gaps
item in this backlog has used.

**Scope landed this increment: `AttributeDef` and `AttributeUsage` only** (`structure.rs`) -- chosen
as the highest-traffic starting family, matching Item 1/4a's own working area and PAR-004's precedent
of starting with the field shared by the most structs before extending outward. `AttributeDef` gets a
non-optional `membership: Membership` with `kind: OwningMembership`; `AttributeUsage` gets the same
with `kind: FeatureMembership`. Every one of `AttributeUsage`'s four construction sites in
`attribute.rs` (`attribute_usage` -- the primary parser, now the only one that actually parses a
visibility prefix; `attribute_feature_binding`, `metadata_binding`, and `attribute_usage_shorthand`
-- three ad hoc shapes with no visibility syntax of their own) now build a `Membership`, the latter
three always with `visibility: None` since their grammar productions have no visibility prefix to
capture. `attribute_def`/`attribute_usage`'s inline `alt((tag("private"), tag("protected"),
tag("public")))` visibility-matching (previously duplicated in each function, and in `filter_member`/
`import`/`package.rs`) was consolidated into a new shared `lex::visibility_prefix` helper returning
`(Span, Option<Visibility>)`, used by both.

**Explicitly NOT covered by this increment** -- documented here as the scope boundary for a future
continuation, per this backlog's "deviation noted, scoped explicitly" precedent:
- Every other member-bearing `*Def`/`*Usage` struct family (`PortDef`/
  `PortUsage`, `ConnectionDef`/`ConnectionUsage`, `ItemDef`/`ItemUsage`, `RequirementUsage`-family,
  `ActionDef`/`ActionUsage`, etc.) -- none of these got a `membership` field yet as of this
  increment (`PartDef`/`PartUsage` were extended in the very next entry above). Their body-enum
  parsers largely already have the same discarded `private`/`protected`/`public`-prefix pattern
  `attribute_def`/`attribute_usage` had (many share `DefinitionPrefixOptions`/ad hoc `alt()` prefixes
  the same way), so the mechanical shape of the follow-up is expected to closely mirror this
  increment's `AttributeDef`/`AttributeUsage` work -- add the field, call `lex::visibility_prefix` at
  the same point the def/usage prefix is currently matched-and-discarded, wire the `Membership::owning`/
  `Membership::feature` constructor at each construction site, fix the `src/ast/mod.rs` normalize-match
  ripple, regenerate any validation snapshots whose `Debug` output shape changes.
- `AliasDef`/`Import` -- `MembershipKind::Alias`/`MembershipKind::Import` variants exist (since the
  gaps doc explicitly calls out aliasing as itself a membership form) but nothing constructs them yet;
  `Import` already has its own `visibility: Option<Visibility>` field from before this item, so wiring
  a `Membership` there would need to either replace or wrap that existing field -- left as a follow-up
  design decision rather than guessed at here.
- The generic `Member<T>` wrapper alternative was not built at all (see the design decision above);
  if a future increment finds the per-struct-family approach doesn't scale (e.g. some body-enum
  `Other`/`Error`/`Doc` variant genuinely needs membership info), reconsider then rather than building
  the wrapper speculatively now.
- No new `MembershipKind` variants beyond the four above were added speculatively; per this backlog's
  `unique`/`readonly`/`variable` out-of-scope precedent (CHANGELOG 0.35.0's item 3 entry), further
  kinds (e.g. a dedicated parameter/variant/return-parameter membership) should only be added once a
  real parser site needs to distinguish them.

`PARSE_AST_VERSION` bumped 19 -> 20 for the breaking AST-schema change (new non-optional field on
`AttributeDef`/`AttributeUsage`). Added four regression tests locking in visibility capture (`private`/
`protected`/`public` prefixes and the no-prefix default) and the `OwningMembership`/`FeatureMembership`
kind split for `attribute_def`/`attribute_usage` (`src/parser/attribute.rs`). Regenerated the two
`sysml-v2-release` validation snapshots (`parts_tree_1a`, `function_based_behavior_3a`) whose `Debug`
output changed shape from the new field; full `cargo test`, `cargo clippy -- -W clippy::all` (the same
5 pre-existing `large_enum_variant`/`type_complexity` warnings as before this change, confirmed via a
throwaway `git worktree` checkout of the pre-change commit -- zero *new* warnings), and the
`SYSML_V2_RELEASE_DIR` validation gate (including the full/systems library suites) are green.

## [0.35.0] - 2026-07-15

Closes the gaps-doc PAR-002..006 backlog (definitions/usages in every owning context, typed
declaration modifiers, typed relationship AST nodes, complete expression AST, non-semantic
recovery), on top of 0.34.0's PAR-001 fix. Along the way this also found and fixed 7 real parser
bugs beyond the original scope of each PAR item — 5 def/usage-ambiguity bugs in `flow`, `port`,
`calc`, and `connection` (×2 contexts) parsers that lacked the PAR-001-style `def_required()`
guard, and one case where named invocation arguments (`F(x = a)`, legal SysML v2 syntax) had no
parse path at all and silently dropped the enclosing declaration into recovery. `PARSE_AST_VERSION`
moved from 8 (at 0.34.0) to 15 across this backlog's many breaking AST-schema changes; see the
individual entries below for what changed and why.

### PAR-006b: final disambiguation/recovery audit

Closing audit pass for PAR-006 (make recovery non-semantic), on top of the foundation
`def_required()` documentation landed as PAR-006a. Systematically grepped every `alt(...)`
body-element dispatch site across `src/parser/*.rs` and `src/parser/part/*.rs` for `*_def`/
`*_usage` pairs sharing a keyword, and every `Other`/opaque-capture recovery variant, to confirm
none silently misclassify or silently swallow input.

- **Investigated a possible new PAR-001-class gap, found and documented a real (but different)
  issue**: `package.rs::try_package_body_structure` dispatches `connection_def` then
  `connection_usage_member` at package level, and `connection_def`'s own doc comment claimed
  "nothing else shares the `connection` keyword" at package level -- stale as of PAR-002, which
  added that `connection_usage_member` dispatch. Tried making `connection_def` require `def`
  unless hash-annotated (new `DefKeywordMode::RequiredUnlessAnnotated` in
  `definition_prefix.rs`, since reverted) to close the apparent gap. This broke the
  `SYSML_V2_RELEASE_DIR` gate (`test_systems_library_node_types_no_extended`/
  `test_full_library_node_types_no_extended`): the real Systems Library uses bare, `def`-less
  `connection` declarations with `abstract`/multiplicity/`nonunique`/leading `:>` subsets (e.g.
  `abstract connection connections: Connection[0..*] nonunique :> linkObjects, parts { ... }` in
  `Systems Library/Connections.sysml`) that `connection_usage_member`'s narrower grammar can't
  parse, so they fell all the way through to `ExtendedLibraryDecl` instead of `ConnectionDef` --
  worse than the status quo, not a fix. Root cause: `connection_def`'s generic header parsing
  (`parse_optional_definition_header_after_identification`, a text-scan for `: Type[mult]
  nonunique :> target`) is already a grammar superset of `connection_usage_member` for every
  practical package-level input, so `connection_usage_member`'s package-level dispatch arm is a
  narrow fallback, not a competing classification -- there is no live misclassification bug.
  Documented this finding on `connection.rs::connection_def` and in `definition_prefix.rs`'s
  module doc instead of forcing a guard; same precedent class as the `port`/`calc`/`constraint`
  "tried and reverted" note from CHANGELOG 0.33.0.
- **Confirmed every other `def_required()` site already covers its ambiguous pair**: reviewed
  `action`, `allocation`, `case`/`analysis`/`verification`/use-case, `enum`, `flow`,
  `individual`, `interface`, `item`, `metadata`, `occurrence`, `port` (nested-body via
  `port_def_required`), `requirement`, `state`, and `view`/`viewpoint`/`rendering` dispatch sites
  across `action.rs`, `connection.rs`, `interface.rs`, `part/body.rs`, `part/usage.rs`,
  `package.rs`, `port.rs`, `requirement.rs`, `state.rs`, `usecase.rs`, `view.rs` -- all correctly
  guarded, none missing the pattern documented in `definition_prefix.rs`. `attribute_def`'s
  bespoke `disambiguate_from_usage` parameter (the original PAR-001 mechanism, predates
  `def_required()`) is likewise applied everywhere `attribute_usage` is a dispatch sibling.
- **Confirmed recovery `Other`/opaque-capture variants are a consistent, bounded pattern, not
  silent catch-alls**: `RequirementDefBodyElement::Other`, `UseCaseDefBodyElement::Other`,
  `StateDefBodyElement::Other`, `CalcDefBodyElement::Other`/`ConstraintDefBodyElement::Other`,
  `ViewDefBodyElement::Other`/`ViewBodyElement::Other`, and `PartDefBodyElement::Other` all use
  the same gate: `build_recovery_error_node`'s diagnostic classifier decides whether content
  looks like a genuine syntax error (known diagnostic codes like `missing_member_name`/
  `missing_type_reference`/`unexpected_keyword_in_scope` -> `Error(ParseErrorNode)` with a real
  diagnostic) versus an unrecognized-but-plausible, not-yet-modeled library construct (falls
  through to `Other(preview)`, a bounded text snippet, not an unbounded silent accept). This is
  the same design already reviewed once by PAR-006a (which found and removed the one genuinely
  dead/unreachable `Other` variant, `PortBodyElement::Other`) -- no further dead code or silent
  catch-alls found this pass.
- Added a regression test in `src/parser/connection.rs`
  (`connection_def_accepts_the_bare_abstract_multiplicity_nonunique_subsets_form_that_makes_
  def_required_unsafe`) that locks in the specific real-library shape
  (`abstract connection connections: Connection[0..*] nonunique :> linkObjects, parts { ... }`)
  that made the `def_required_unless_annotated` attempt above unsafe, so a future attempt to
  tighten `connection_def` gets an immediate, specific failure pointing back at this note instead
  of only failing the much slower full-library gate.
- Gate: `cargo test` and `SYSML_V2_RELEASE_DIR` `cargo test --test validation --
  --include-ignored` both green. No functional parser change landed this increment -- the
  `def_required_unless_annotated` fix attempt was reverted once it broke the gate; only the audit
  documentation and the new regression test describing the audited, already-correct behavior were
  kept.

### PAR-005: complete the expression AST

Six items against `src/ast/core.rs`'s `Expression` enum and `src/parser/expr.rs`
(`PARSE_AST_VERSION` bumped 14 -> 15 for the schema change).

- **Item 1 (constructor expressions) + item 3 (feature-chain expressions), landed together**:
  `new Type(...)` is now `Expression::Constructor { type_name: String, args: Vec<Argument> }`
  instead of the synthetic `FeatureRef("new TypeName")` string. `type_name` stays a plain
  qualified-name `String` (consistent with `TypeCheck`/`MetaCast`/`Classification`, which already
  represent qualified type references this way -- a constructor names a *type*, not a dot
  feature-access path). Separately, `path_expression` (`bind`/`connect`/`allocate`/interface-
  connect endpoints) now produces `Expression::FeatureChainRef(FeatureChain)` for genuine
  multi-segment dotted chains (e.g. `engine.fuelCmdPort.flowRate`, `rearAxleAssembly.leftWheel
  .wheelToRoadPort` from `2a-Parts Interconnection.sysml`), adopting the standalone `FeatureChain`
  type PAR-004 item 6 built for exactly this and left unwired. A single segment stays
  `FeatureRef`. The general `expression()` grammar's postfix `.` chaining (ordinary value
  expressions, e.g. inside a calc/constraint body) intentionally still folds into nested
  `MemberAccess` -- it's interleaved with `(...)`/`#(...)`/`::`/`meta`/`->op(...)` postfix
  operators a pure feature chain doesn't carry, so widening it further is out of this item's scope.
  **Bug found and fixed along the way**: `FeatureChain` derived `PartialEq` including its `span`
  field, unlike every other span-bearing AST type in this crate (`Node<T>`, `Multiplicity`,
  `TypingRelationship` all have custom `PartialEq` that ignores span so hand-built expected ASTs
  in tests don't need real source spans). Left as derived, it broke the `2a-Parts Interconnection`
  validation fixture the moment a real span reached the field. Fixed with the same custom-impl
  convention (`src/ast/feature_chain.rs`).
- **Item 2 (collection operators)**: `base->op(...)` (`->collect`, `->select`, `->size()`,
  `->includes()`, etc.) is now `Expression::CollectionOp { op: CollectionOperator, base, args }`
  instead of desugaring into an untyped `MemberAccess` + `Invocation` pair. `CollectionOperator`
  covers the names actually seen in the SysML v2 release tree (`collect`, `select`, `selectOne`,
  `size`, `isEmpty`, `notEmpty`, `includes`, `including`, `excludes`, `excluding`, `excludingAt`,
  `excludingOnce`, `equals`, `forAll`, `exists`, `sum`, `sort`, `filter`, `reduce`) plus `Other
  (String)` so no arrow-invoked name is ever lost or misclassified. A bare `->name` with no
  trailing `(...)` (rare) still falls back to plain `MemberAccess`, matching prior behavior for
  that shape.
- **Item 5 (argument relationships), real bug found and fixed**: `ArgumentList` in the KerML BNF
  (8.2.5.8.3) is `PositionalArgumentList | NamedArgumentList` -- named arguments
  (`NAME '=' ArgumentValue`) are legal, real syntax, not just positional. Confirmed against actual
  Systems Library / example usage (`new RiskLevel(probability = LevelEnum::low)` in
  `RiskMetadata.sysml`; `F(q = 1, p = a)` in `ParameterTest.sysml`; `new IgnitionCmd
  (ignitionOnOff=IgnitionOnOff::on)` in the Simple Vehicle Model). Before this change, `expression()`
  had no way to parse `name = value` inside `(...)` (`=` isn't a binary operator token), so every
  one of these real constructs silently fell into parser recovery for the entire enclosing
  declaration -- a data-loss bug, not just a missing-feature gap. Fixed by giving
  `Expression::Invocation`/`Expression::Constructor`/`Expression::CollectionOp` a shared
  `args: Vec<Argument>` (`Argument { name: Option<String>, value: Node<Expression> }`) and a new
  `argument_list_tail` parser that tries `NAME '='` (rejecting `==`/`===` so equality expressions
  are never misread as a named argument) before falling back to a positional `expression()`.
  Return-parameter relationships (`ReturnRef.return_expression`, `src/ast/requirement.rs`) stay
  scoped to requirement/verification bodies as before -- generalizing a return-parameter concept
  onto every invocation is a materially larger design change, out of this item's scope.
- **Item 4 (metadata access), real grammar gap, not previously covered by `Classification`/
  `MetaCast`**: checked `KerML-textual-bnf.kebnf` before assuming a gap existed (per the PAR-003b
  precedent of not inventing nodes for non-existent productions) and found
  `MetadataAccessExpression = ownedRelationship += ElementReferenceMember '.' 'metadata'` is a
  real, separate production -- distinct from `@Metaclass` (`Classification`, tests classification)
  and `expr meta Metaclass` (`MetaCast`, reflective cast). Added `Expression::MetadataAccess
  (Box<Node<Expression>>)`, parsed as a `.metadata` postfix suffix (literal keyword, not a
  general member name) in `postfix()`.
- **Item 6 (parenthesized marker)**: `Expression::Parenthesized(Box<Node<Expression>>)`. Chose the
  wrapping-variant design over a bool flag threaded onto every variant since the blast radius was
  small and contained (only `parenthesized()` in `expr.rs` produces it, and the two exhaustive
  matches on `Expression` in the whole crate -- `src/ast/mod.rs::normalize_expression_node` and
  `expr.rs` itself -- were the only places needing a new arm). `Expression::Tuple` (multi-element
  parenthesized sequences) doesn't get this wrapper -- it's inherently only expressible with
  parens, so there's nothing extra to mark.
- **All six items ripple-checked against the two exhaustive `Expression` matches in the crate**
  (`src/ast/mod.rs::normalize_expression_node`, `src/parser/expr.rs`'s own tests) -- both are the
  full extent of exhaustive matching on `Expression` outside `expr.rs`; the handful of other
  `Expression::` references across the crate (`action.rs`, `bnf_surface.rs`, `payload.rs`,
  `requirement.rs`) only construct or single-arm-match specific variants and needed no changes.
- New public exports: `Argument`, `CollectionOperator`, `FeatureChain` added to the crate root
  `pub use` list in `src/lib.rs` (previously `FeatureChain` wasn't re-exported at all, since
  PAR-004 built it but deliberately left it unwired).

### PAR-003b (item 1 of 4): typed `ordered`/`nonunique`/`derived`/`constant` on attributes

- **`AttributeDef`/`AttributeUsage` gain typed `ordered: bool` / `nonunique: bool` fields**: the
  `MultiplicityPart` modifiers (BNF §8.2.2.6.6) were previously consumed and thrown away by
  `ignored_feature_modifiers` at all 8 call sites across `src/parser/attribute.rs` (attribute def,
  attribute usage, the `:>>`/`:>` feature-binding shape, and the metadata binding shape). Replaced
  with `feature_modifiers`, which returns a small `FeatureModifiers { ordered, nonunique }` struct
  that callers OR-merge across the (up to three) positions a modifier can legally appear in a
  single declaration, so a later empty match can't silently clear an earlier `true`. Confirmed via
  the validation gate that the Systems Library fixtures actually exercise `ordered` (4 real
  occurrences surfaced in `tests/validation/snapshots/parts_tree_1a.txt` once regenerated).
- **`AttributeUsage` gains typed `is_derived: bool` / `is_constant: bool`**: `attribute_usage` now
  parses the `derived`/`constant` keywords from `RefPrefix` (BNF §8.2.2.6.2) before the `attribute`
  keyword. These are usage-only per the grammar -- `AttributeDefinition` uses `DefinitionPrefix`,
  which has no `derived`/`constant` production, so `AttributeDef` does not get these fields.
- **Scope judgment -- `readonly`, `variable`, `sufficient` are not textual keywords**: checked the
  reserved-word list and every relevant production in `sysml-v2-release/bnf/SysML-textual-bnf.kebnf`
  (and the KerML grammar it builds on). `readonly` never appears as a keyword anywhere in the SysML
  or KerML textual grammars -- `Feature::isReadOnly` is a computed/semantic property, not something
  a `def`/`derived`/`constant`-style prefix keyword expresses syntactically, so there is nothing
  for this parser to capture. `variable` likewise has no SysML textual production (KerML's
  `'var'`/`'const'` pair only appears in an unrelated parameter-declaration context that SysML
  doesn't use). `sufficient` corresponds to KerML's `all` keyword on `ClassifierDeclaration`, but
  `DefinitionDeclaration` in the SysML grammar (`Identification SubclassificationPart?`) never
  includes it -- SysML defs have no textual "sufficient" marker. All three are out of this parser's
  scope; noted here rather than inventing fields with no parseable syntax behind them.

### PAR-003b (items 3-4): effective name and source-range assessment (no code change)

- **"Effective name" is out of parser scope, confirmed by design, not by omission**: KerML defines
  `Element::effectiveName` as the name a feature *without its own declared name* inherits from what
  it redefines -- resolving it requires walking the redefinition/conjugation chain across
  potentially other files/packages, which is exactly the kind of cross-reference resolution this
  crate deliberately does not do (it is a syntax parser producing one file's AST, not a resolver).
  `Identification` (`src/ast/common.rs`) already exposes the two concepts that *are* syntactic --
  `name` and `short_name` -- and that's the full extent of what a single parse can determine.
  Recorded here explicitly per the task's own guidance not to force invented scope.
- **Source ranges for `subsets`/`references`/`crosses` targets: already closed by PAR-004**.
  `SubsettingRelationship` (`src/ast/core.rs`) has carried a real `span` field (covering the
  operator/keyword through the target) since PAR-004 item 2, and `references`/`crosses` on
  `AttributeUsage` are typed as `Option<Node<SubsettingRelationship>>`, so they inherit the same
  span coverage as `subsets`. No further work needed for relationship-target spans.
- **Keyword-only spans (`abstract`, `ordered`, `direction`, etc.) intentionally left as bools**:
  these are captured as plain `bool`/enum fields (e.g. `PartUsage.ordered: bool`,
  `AttributeUsage.direction: Option<InOut>`) with no separate span for the keyword token itself.
  Judgment call: adding a dedicated `Span` next to every single-keyword flag across the AST would
  be a wide, low-value restructuring (these tokens are typically one word, immediately adjacent to
  already-spanned constructs, and no consumer has asked for standalone keyword highlighting) for
  marginal value versus the relationship/target spans that matter for semantic tokens and
  diagnostics. Left as-is; flagging here rather than silently skipping.

### PAR-002 (increment 1 of N): nested `def` kinds in `PartDefBodyElement`

- **Added `StateDef`, `MetadataDef`, `MetadataUsage`, `FlowDef`, `RequirementDef`,
  `OccurrenceDef` to `PartDefBodyElement`** (`src/ast/structure.rs`), wired into
  `part_def_body_element` (`src/parser/part/body.rs`) using the existing standalone
  `state_def`/`metadata_def`/`metadata_usage`/`flow_def`/`requirement_def`/`occurrence_def`
  parsers -- no new parsers needed, these already existed and were already reachable at package
  level (`PackageBodyElement` already had all six), just not nested inside a part definition body.
  Before this, `state def`, `metadata def`, `flow def`, `requirement def`, and `occurrence def`
  written inside a `part def { ... }` body could only be reached indirectly (`exhibit state` for
  state, or not at all for the others) or fell through to `Other`/`Error`.
- **`def_required()` reuse, no new guard needed**: `state_def`, `requirement_def`, and
  `occurrence_def` already call `DefinitionPrefixOptions::def_required()` internally (per
  PAR-006a), so wiring them in required no extra disambiguation work -- a bare (`def`-less)
  declaration always still falls through to the sibling usage arm.
- **Found and fixed a real ambiguity bug while wiring `flow_def`**: `flow_usage_member` (used for
  bare `FlowUsage` dispatch) has no guard against the `def` keyword and was misparsing `flow def
  DataFlow;` as `FlowUsage { name: "def" }` when tried first. Fixed by reordering `flow_def` ahead
  of `flow_usage_member` in `part_def_body_element`'s `alt`, matching the order package-level
  dispatch (`try_package_body_structure` in `src/parser/package.rs`) already used. Caught by the
  new `part_def_body_accepts_nested_flow_def` test before it could regress silently -- exactly the
  PAR-001-class bug this backlog's process discipline is meant to catch.
- **PAR-002 acceptance-criterion tests added**: `state_def_is_same_variant_kind_at_package_level_and_nested_in_part`
  and `requirement_def_is_same_variant_kind_at_package_level_and_nested_in_part`
  (`src/parser/part/body.rs`) parse the same snippet at package level and nested in a part body,
  asserting the same AST variant kind both times.
- **Scope remaining for `PartDefBodyElement`** (not done in this increment, see gaps doc /
  PAR-002 task description): `ConnectionDef` (only `ConnectionUsageMember`, a usage shape, exists
  today), `AllocationDef`/`AllocationUsage`, `ViewDef`/`ViewUsage`, `ViewpointDef`/`ViewpointUsage`,
  `RenderingDef`/`RenderingUsage`, `CaseDef`/`CaseUsage`, `UseCaseDef`/`UseCaseUsage`,
  `AnalysisCaseDef`/`AnalysisCaseUsage`, `VerificationCaseDef`/`VerificationCaseUsage`, `PortDef`
  (has `PortUsage` only -- needs a new `port_def_required()` variant since the standalone `port_def`
  deliberately keeps `def` optional, see its own doc comment, so it cannot be wired in as-is without
  reintroducing a PAR-001-class ambiguity against `port_usage`), `CalcDef` (same issue: `calc_def`
  deliberately keeps `def` optional at namespace level, needs a `calc_def_required()` variant before
  it can be safely nested). `PartUsageBodyElement` (zero Def-kind variants), `PortDefBodyElement`/
  `PortBodyElement`, `InterfaceDefBodyElement`/`ConnectionDefBodyElement` are still unaddressed.
  `PackageBodyElement`'s own gaps (standalone `AttributeUsage`/`ItemUsage`/`PortUsage`,
  `ConnectionUsage`, `RefDecl` usage, `EnumerationUsage`) are also still unaddressed.

### PAR-002 (increment 2 of N): remaining `PartDefBodyElement` def/usage pairs

- **Added `ConnectionDef`, `PortDef`, `CalcDef`, `AllocationDef`/`AllocationUsage`,
  `ViewDef`/`ViewUsage`, `ViewpointDef`/`ViewpointUsage`, `RenderingDef`/`RenderingUsage`,
  `CaseDef`/`CaseUsage`, `UseCaseDef`/`UseCaseUsage`, `AnalysisCaseDef`/`AnalysisCaseUsage`,
  `VerificationCaseDef`/`VerificationCaseUsage` to `PartDefBodyElement`** (`src/ast/structure.rs`),
  wired into `part_def_body_element` (`src/parser/part/body.rs`).
- **Built three new `_required()` def parsers before wiring, per the flagged risk**:
  `port_def_required` (`src/parser/port.rs`), `calc_def_required` (`src/parser/constraint.rs`),
  and `connection_def_required` (`src/parser/connection.rs`), each a thin wrapper around a shared
  `parse_*_def(input, options)` helper that the existing `port_def`/`calc_def`/`connection_def`
  (still `def`-optional, unchanged, still used at package level) now also delegate to. Mirrors
  `interface_def_required`/`item_def_required` in shape. `connection_def_required` intentionally
  does not support the hash-annotation def-less form that `connection_def` does -- nothing in the
  nested-part-body grammar needs that combination today.
- **Found and fixed three more real ambiguity bugs of the same class as `flow_def` in increment
  1**, each caught by a `_not_misparsed_as_*` unit test before landing: `port_usage`,
  `calc_usage`, and `connection_usage_member` all call a bare `name`/`identification` parse
  immediately after their keyword with no guard against the literal token `def`, so stacking the
  new `_def_required` parsers *after* them (the naive wiring) would have made `port def Foo;`,
  `calc def Foo;`, and `connection def Foo;` silently misparse as usages named `"def"`. Fixed by
  ordering every new def parser *before* its usage sibling in `part_def_body_element`'s `alt`,
  matching the precedent already set for `flow_def`/`flow_usage_member`. `allocation_usage`,
  `view_usage`, `viewpoint_usage`, and `rendering_usage` have the identical bare-`name` shape and
  were ordered def-before-usage from the start to avoid the same risk proactively.
- **`case`/`analysis`/`verification`/`use case` needed no new guard**: their `_def` parsers already
  use `DefinitionPrefixOptions::def_required()` (per PAR-006a), and their `_usage` counterparts go
  through `case_like_usage_body`/`use_case_usage_tail`, not a bare `name` call, so no ordering fix
  was needed for this family (still placed def-before-usage for consistency).
- **PAR-002 acceptance-criterion tests added**: `connection_def_is_same_variant_kind_at_package_level_and_nested_in_part`
  and `case_def_is_same_variant_kind_at_package_level_and_nested_in_part`
  (`src/parser/part/body.rs`), covering the two families most at risk of the ambiguity bug class
  found in this increment.
- **Scope remaining, updated**: `PartUsageBodyElement` (zero Def-kind variants), `PortDefBodyElement`/
  `PortBodyElement`, `InterfaceDefBodyElement`/`ConnectionDefBodyElement` still unaddressed.
  `PackageBodyElement`'s gaps (standalone `AttributeUsage`/`ItemUsage`/`PortUsage`,
  `ConnectionUsage`, `RefDecl` usage, `EnumerationUsage`) still unaddressed. `PartDefBodyElement`
  itself is now believed complete against the gaps-doc's original list for that enum.

### PAR-002 (increment 3 of N): standalone usages in `PackageBodyElement`

- **Added `AttributeUsage`, `ItemUsage`, `PortUsage`, `ConnectionUsage`, `Ref`, `EnumerationUsage`
  to `PackageBodyElement`** (`src/ast/package.rs`), wired into `try_package_body_annotations`/
  `try_package_body_structure`/`try_package_body_behavior` (`src/parser/package.rs`), each tried
  immediately after its existing `def`-optional definition counterpart (`attribute_def(.., false)`,
  `port_def`, `item_def`, `connection_def`, `enum_def`). `Ref` reuses `part_ref_usage` (now
  re-exported as `crate::parser::part::part_ref_usage`/`connection_usage_member`), which despite
  the name has no part-specific grammar. Confirmed via BNF: `PackageMember` explicitly allows
  `DefinitionElement | UsageElement`, so bare usages are legal package content, not just
  definitions -- contrary to `attribute_def`'s old doc comment claiming "only definitions are
  legal" at package level.
- **Important finding, confirmed empirically via the validation gate and targeted unit tests**:
  for the four keywords whose standalone `_def` parser is deliberately `def`-optional at package
  level (`attribute`, `port`, `item`, `connection`), that `_def` parser's header grammar
  (`parse_optional_definition_header_after_identification` in `src/parser/specialization.rs`)
  already swallows a plain `name: Type;` shape as part of its own (loosely-validated) header text,
  so ordinary typed usages like `port p1: MyPortType;` are captured as the `Def` variant before
  the new `Usage` variant is ever reached -- not a regression introduced here (this parsing
  predates this increment; the validation gate stayed green with no snapshot changes, confirming
  no stdlib content shifted variant). The new `Usage` variants are real and correctly reachable,
  but only for shapes the `Def` grammar cannot parse at all: attribute's `:>>`-prefixed
  redefinition head (`attribute :>> mass = 5;`, only `attribute_usage`'s `PrefixRedefines` shape
  handles a bare `:>>` immediately after the keyword), port's `:>>`-prefixed head likewise,
  item's `subsets`/`references`/`crosses` clauses (not part of `item_def`'s header grammar), and
  connection's anonymous no-name form (`connection: LinkType;`, `connection_def`'s
  `Identification` requires a name/short_name). Verified each via a dedicated
  `package_body_accepts_standalone_*_usage` test using exactly one of these distinguishing shapes,
  not the common `name: Type;` form (which would have silently asserted against dead code).
- **Not fixed, and intentionally out of scope here**: the `Def`-swallows-typed-usage behavior
  above (losing the `: Type` reference into `specializes: None` on `port p1: MyPortType;`, e.g.)
  looks like a real pre-existing accuracy bug in `parse_optional_definition_header_after_identification`'s
  typing-colon-blob handling, but fixing it is a separate, higher-risk change (it's shared header
  logic used by many definition kinds, not `Usage`-wiring) outside this increment's scope. Flagging
  it here rather than silently working around it.
- **PAR-002 acceptance-criterion test added**: `attribute_usage_with_redefines_is_same_variant_kind_at_package_level_and_nested_in_part`
  (`src/parser/package.rs`) parses the same `:>>`-prefixed attribute usage at package level and
  nested in a part body, asserting the same AST variant kind both times.
- **`connection_usage_member` and `part_ref_usage` made `pub(crate)`** and re-exported from
  `crate::parser::part` so `src/parser/package.rs` can reuse them instead of duplicating the
  parsing logic.

### PAR-002 (increment 4 of N): nested `def` kinds in `PartUsageBodyElement`

- **`PartUsageBodyElement` had zero `Def`-kind variants before this increment.** Added `StateDef`,
  `MetadataDef`, `FlowDef`, `RequirementDef`, `OccurrenceDef`, `PortDef`, `CalcDef`,
  `ConnectionDef` (`src/ast/structure.rs`), wired into `part_usage_body_element`
  (`src/parser/part/usage.rs`) using the same parsers already wired for `PartDefBodyElement` in
  increments 1-2 (`state_def`, `metadata_def`, `flow_def`, `requirement_def`, `occurrence_def`,
  `port_def_required`, `calc_def_required`, `connection_def_required`). Justified by BNF
  `UsageBody = DefinitionBody`: a usage body legally contains nested definitions, not just nested
  usages, the same as a definition body does.
- **Same ordering discipline applied proactively**: `port_def_required`/`flow_def` placed before
  `port_usage`/`flow_usage_member` (both lack a guard against a bare `def` token, per the bugs
  found and fixed in increment 2), avoided from the start rather than caught after the fact this
  time. `calc_def_required`/`connection_def_required`/`state_def`/`metadata_def`/
  `requirement_def`/`occurrence_def` had no usage sibling already dispatched in this body, so no
  ordering risk for those.
- **nom `alt` tuple-arity limit hit and fixed**: adding 8 more branches pushed the flat `alt(...)`
  past nom's ~21-element tuple ceiling (a real compile error, not a lint). Restructured into three
  top-level nested `alt` groups (annotations/state/behavior-ish forms; the new def-kind group;
  port/ref/bind/satisfy/interface/connect/flow) rather than one flat list -- same technique
  already used in `part_def_body_element`.
- **PAR-002 acceptance-criterion test added**:
  `state_def_is_same_variant_kind_in_part_usage_body_as_in_part_def_body`
  (`src/parser/part/usage.rs`) confirms the same `state def` declaration yields `StateDef` whether
  nested in a part *usage* body or a part *definition* body.
- **Scope remaining**: `PortDefBodyElement`/`PortBodyElement`, `InterfaceDefBodyElement`/
  `ConnectionDefBodyElement` still unaddressed (item 4 of the coordinator's remaining list).
  `RequirementUsage`/other Usage-kind gaps on `PartUsageBodyElement` were out of scope for this
  increment (task asked specifically for Def-kind variants here).

### PAR-002 (increment 5 of 5, final): widen `PortDefBodyElement`/`PortBodyElement`/
`InterfaceDefBodyElement`/`ConnectionDefBodyElement`

- **`PortDefBodyElement`**: added `ItemDef` (`item_def_required`) and `EnumerationUsage`
  (`enum_usage`); it already had `AttributeDef`/`AttributeUsage`/`ItemUsage`/`PortUsage` from
  before this backlog. **`PortBodyElement`**: had zero attribute/item coverage -- added
  `AttributeUsage` (`attribute_usage`) and `ItemUsage` (`item_usage`).
- **`InterfaceDefBodyElement`** and **`ConnectionDefBodyElement`**: both had only
  `Doc`/`EndDecl`/`RefDecl`/`ConnectStmt`(+`Error` on the latter) -- no attribute/item/port
  coverage at all. Added `AttributeDef`/`AttributeUsage`, `ItemDef`/`ItemUsage`, `PortDef`/
  `PortUsage` to both, reusing the exact same parsers already wired into `PartDefBodyElement`/
  `PartUsageBodyElement`/`PackageBodyElement` in increments 1-4 (`attribute_def`/`attribute_usage`,
  `item_def_required`/`item_usage`, `port_def_required`/`port_usage`) -- no new parsers needed
  anywhere in this increment.
- **Def-before-usage discipline applied proactively** (no new bugs found this time, unlike
  increments 1-2): `item_def_required` placed before `item_usage`/`directed_item_usage`,
  `port_def_required` before `port_usage`, in every body wired this increment. `port_usage` and
  `item_usage` are the same parsers already confirmed (in increments 1-2 and this one) to lack a
  guard against a bare `def` token, so the ordering matters everywhere they're dispatched, not
  just in the bodies where the bug was originally found.
- **New cross-module imports**: `interface.rs` and `connection.rs` now import from
  `attribute.rs`/`item.rs`/`port.rs`. Checked for import cycles first (`port.rs`/`item.rs`/
  `attribute.rs` import nothing back from `interface.rs`/`connection.rs`) -- none introduced.
- **PAR-002 acceptance-criterion tests added**: one per widened file
  (`item_def_is_same_variant_kind_in_port_def_body_as_item_def_required_parser` in
  `src/parser/port.rs`, `port_def_is_same_variant_kind_in_interface_def_body_as_port_def_required_parser`
  in `src/parser/interface.rs`, `attribute_usage_is_same_variant_kind_in_connection_def_body_as_shared_parser`
  in `src/parser/connection.rs`), each confirming the shared parser accepts the identical snippet
  the new body-enum variant wraps.
- **PAR-002 is now believed complete against the gaps-doc's literal list**: every body enum named
  in the gaps doc's PAR-002 section and the coordinator's backlog (`PackageBodyElement`,
  `PartDefBodyElement`, `PartUsageBodyElement`, `PortDefBodyElement`, `PortBodyElement`,
  `InterfaceDefBodyElement`, `ConnectionDefBodyElement`) now carries the definition/usage variants
  called out as missing, wired with the `def_required()`/`_required` disambiguation guard
  established in PAR-006a everywhere a bare-`def`-vulnerable usage sibling exists in the same
  dispatch.
- **Known out-of-scope follow-up, not fixed here** (flagged for a separate task, not chased in
  this backlog per the coordinator): `parse_optional_definition_header_after_identification`
  (`src/parser/specialization.rs`) silently drops a plain `: Type` reference into an unparsed
  header blob for `def`-optional definitions (e.g. `port p1: MyPortType;` parses as `PortDef` with
  `specializes: None`, losing the type). Found and documented in PAR-002 increment 3; not this
  increment's concern.
- **Final read-through against the gaps doc's PAR-002 section caught one real gap this backlog's
  own tracking list had dropped**: `PartDefBodyElement` had `EnumerationUsage` but no `EnumDef` --
  called out explicitly in the original triage ("has ... `EnumerationUsage` but not `EnumDef`")
  but never actually landed in increments 1-2. Added `EnumDef` to both `PartDefBodyElement` and
  `PartUsageBodyElement` (`enum_def` is `def_required()`-guarded internally, so no new disambiguation
  work needed), plus a `enum_def_is_same_variant_kind_at_package_level_and_nested_in_part`
  acceptance test. With this fix, every def/usage pair from the original per-enum gap list is
  confirmed present.

### PAR-006a: recovery-guard foundation

- **Confirmed the PAR-001 disambiguation fix was already generalized**: `attribute_def`'s
  `disambiguate_from_usage` parameter (the original PAR-001 fix) has a reusable form,
  `DefinitionPrefixOptions::def_required()` in `src/parser/definition_prefix.rs`, already adopted
  by `action`, `allocation`, `case`/`analysis`/`verification`/`use case`, `enum`, `flow`,
  `individual`, `interface` (`interface_def_required`), `item` (`item_def_required`), `metadata`,
  `occurrence`, `requirement`, `state`, and `view`/`viewpoint`/`rendering`. Documented this
  explicitly in `definition_prefix.rs` so PAR-002's new body-enum wiring reuses it instead of
  hand-rolling another bespoke guard, and documented which keywords (`connection`,
  `constraint`/`calc`, `port`) deliberately keep `def` optional and why (the real Systems
  Library uses bare, `def`-less forms for those at namespace level; making `def` required there
  was tried and reverted per the 0.33.0 entry below).
- **Removed dead `PortBodyElement::Other(String)` variant**: the enum declared it, but no parser
  ever constructed it (`port_body_element` in `src/parser/port.rs` only ever produces
  `PortUsage`/`InOutDecl`/`Doc`/`Error`); recovery already falls through to a real
  `Error(Node<ParseErrorNode>)`, not this variant. This was flagged as a potential silent-fallback
  gap during PAR-006 triage but turned out to be unreachable code, not a live bug — removed rather
  than "fixed".
- Reviewed `ParseErrorNode` (`src/ast/common.rs`): its existing fields (`message`, `code`,
  `expected`, `found`, `suggestion`, `category`) are sufficient for the recovery markers needed by
  the rest of this backlog — no new fields added.

### PAR-004 (item 6 of 6): standalone `FeatureChain` type

- **Added `ast::FeatureChain`**: a dot-separated feature chain (e.g.
  `engine.fuelCmdPort.flowRate`) had no dedicated AST node distinct from a `::`-qualified name —
  only `Expression::FeatureRef`/`Expression::MemberAccess` folded chains into nested expression
  nodes with no reusable, standalone shape. New `FeatureChain { segments: Vec<String>, span: Span
  }` in `src/ast/feature_chain.rs`, with a `parser::feature_chain` parser in
  `src/parser/feature_chain.rs` built on the existing `name`/`ws_and_notes` lexer helpers.
  Deliberately **not** wired into `Expression` or `src/parser/expr.rs` — PAR-005 (complete
  expression AST) is expected to adopt this type for its own `path_expression` parsing once it
  lands, without needing to touch `expr.rs`. The parser function is unused today
  (`#[allow(dead_code)]`) until a relationship parser or PAR-005 calls it.

### PAR-004/PAR-003 (item 5 of 6): structured `Multiplicity` bounds

- **Added `ast::Multiplicity`**: multiplicity brackets (`[1..*]`, `[0..1]`, `[3]`) were stored as
  raw `Option<String>` bracket text on 9 fields across `PartUsage`, `PortUsage`, `SuccessionUsage`
  (three fields), `ItemUsage`, `EnumerationUsage`, `IncludeUseCase`, and `ReturnRef` — no
  structured access to lower/upper bounds. New `Multiplicity { lower: Option<Box<Node<Expression>>>,
  upper: Option<Box<Node<Expression>>>, span: Span }`, populated by a new
  `parser::usage::multiplicity_node` that reuses the existing `expression()` parser for bound
  expressions. A bare `[3]` sets `lower == upper == Some(3)`; `[1..*]` sets `upper = None`
  (unbounded). `Multiplicity`'s `PartialEq` ignores `span`, matching `Node<T>`'s existing
  convention, so hand-built expected ASTs in tests don't need to reproduce real spans.
- **Found and fixed a real parsing regression while building this**: an initial version handed the
  whole bracket content to `expression()` in one call. That broke `[1..*]` — `expression()`'s
  binary-operator chain commits once it matches `..` as a range comparison operator and does not
  backtrack when the right-hand side (`*`) fails to parse as a primary expression, so it hard-errors
  instead of returning just the left operand. Caught by
  `part_usage_ordered_before_colon_parses_without_recovery` in `tests/apollo_regressions.rs`, which
  parses `part engines[1..*] ordered : RocketEngine;` — a real Systems Library shape. Fixed by
  scanning for the closing `]` and an optional top-level `..` first, then handing each isolated
  bound substring to `expression()` separately, rather than the whole bracket content at once. This
  is exactly the class of regression this backlog's process discipline (run the full validation
  gate after every change, not just once at the end) is meant to catch.
- **Bumps `PARSE_AST_VERSION` to 10**: changes the schema of 9 existing struct fields
  (`Option<String>` → `Option<Node<Multiplicity>>`), invalidating parse caches built against the
  0.34.x schema.

### PAR-004 (item 1 of 6, scoped): typed `TypingRelationship` for definition-level `specializes`

- **Added `ast::TypingKind`/`ast::TypingRelationship`**: `{ target: String, kind, span: Span,
  is_conjugated: bool, is_implied: bool }`, per the design brief's combined shape (folding in
  PAR-003's conjugation concept). Replaces the `specializes: Option<String>` /
  `specializes_span: Option<Span>` field pair — previously carrying no span, kind, or conjugation
  information — with a single `specializes: Option<Node<TypingRelationship>>` field on all 21
  structs sharing that exact pair (`PartDef`, `ItemDef`, `IndividualDef`, `PortDef`,
  `InterfaceDef`, `ConnectionDef`, `MetadataDef`, `EnumDef`, `OccurrenceDef`, `ActionDef`,
  `FlowDef`, `AllocationDef`, `StateDef`, `RequirementDef`, `CaseDef`, `AnalysisCaseDef`,
  `VerificationCaseDef`, `UseCaseDef`, `ConstraintDef`, `ViewDef`, `ViewpointDef`,
  `RenderingDef`). Tractable as one change because all 21 structs source `specializes` from a
  single parser choke point (`specialization.rs`'s `parse_optional_definition_specialization`),
  which now builds the `TypingRelationship` node directly — `kind` is always
  `Subclassification` and `is_conjugated` is always `false`, matching prior behavior exactly
  (definition-level `:>`/`specializes` clauses don't accept a leading `~` today).
- **Deviation from the brief, noted for a follow-up slice**: `PartUsage`/`PortUsage`'s
  `type_name: String` (required, not `Option<String>`) doesn't match the
  `typing`/`specializes: Option<String>` pair shape the brief describes, so it was left
  untouched. `AttributeDef.typing` / `AttributeUsage.typing` — the actual `:` typing side,
  populated by a different code path (`attribute.rs` and `usage.rs`'s
  `typings()`/`conjugated_qualified_name`, which is where real `~` conjugation parsing already
  happens) — were also not migrated in this pass; conjugation there remains a literal
  `~`-prefixed string, unchanged from before this session.
- Regenerated the `function_based_behavior_3a` and `parts_tree_1a` validation snapshot fixtures
  (schema-only Debug-format diff; confirmed target text/spans/kind are correct before
  regenerating).
- Bumps `PARSE_AST_VERSION` to 11.

### PAR-004 (item 1, remaining slice) + PAR-003 (item 4): typed `:` typing and real `~` conjugation

- **`AttributeDef.typing` / `AttributeUsage.typing`** now use the same
  `Option<Node<TypingRelationship>>` shape as the `specializes` side, closing the deviation noted
  in the previous entry.
- **Real conjugation, not a folded string**: `usage::conjugated_qualified_name` used to return the
  target with a literal `~` prefix folded into the string (`"~PortConjugate"`), so nothing could
  query "is this conjugated" without re-parsing the string. It now returns `(bool, String)` — the
  `~` is stripped from the string and exposed as a real flag — and `usage::typings`/
  `optional_typings` thread that flag through as `(Span, bool, String)` instead of `(Span,
  String)`. `TypingKind::Typing` relationships built from this (`attribute.rs`'s new
  `typing_node`/`typing_relationship_node` helpers, mirroring `specialization.rs`'s
  `subclassification_node`) set `is_conjugated` from the real flag instead of always `false`.
- **No regression for untouched fields**: `optional_typings`/`typings` are also called by
  `occurrence_body.rs`, `part/usage.rs`, `port.rs`, `requirement.rs`, and `usage.rs`'s own
  `merge_usage_header` for fields that stay a plain `String`/`Option<String>` (`PartUsage`/
  `PortUsage.type_name`, `UsageHeader.type_name`) — out of scope per the previous entry's noted
  deviation. Each of those call sites now re-embeds `~name` from the `(bool, String)` pair when
  building its string, so their external behavior is byte-for-byte unchanged; only the internal
  representation moved from "folded in the string" to "tracked separately, then re-folded where a
  typed home doesn't exist yet."
- One pre-existing quirk preserved as-is (not introduced by this change): `attribute_def`'s
  leading-`:>`-subset-as-typing fallback (used when an attribute has no separate `:` typing) now
  builds a `TypingRelationship` with `kind: Subclassification` — correct, since that fallback
  really is reading a `:>`-shaped clause — but has no span to attach (this code path never tracked
  one, even before this change), so it uses `Span::dummy()`.
- Bumps `PARSE_AST_VERSION` to 12.

### PAR-004 (item 2 of 6): typed `SubsettingKind`/`SubsettingRelationship`

- **Added `ast::SubsettingKind`/`ast::SubsettingRelationship`**: `{ target: String, kind, span:
  Span, is_implied: bool }`, mirroring `TypingRelationship`'s shape and its
  `PartialEq`-ignores-`span` convention. Replaces the separate `subsets`/`redefines`/
  `references`/`crosses` `Option<String>` fields with `Option<Node<SubsettingRelationship>>` —
  kept as **separate fields per clause kind, not collapsed into one**, since not every struct
  supports all four (`ConnectionUsageMember` only has `subsets`/`redefines`; `ExhibitState` only
  has `redefines`) — on `AttributeUsage`, `PartUsage`, `PortUsage`, `ConnectionUsageMember`,
  `ExhibitState`, `OccurrenceUsage`, and `RequirementUsage` (the last two found via the same
  grep-for-the-same-shape sweep used for item 1's `specializes` fields; not in the original
  brief's explicit list, but they share the exact pattern). `PartUsage`/`PortUsage.subsets` keeps
  its existing `(target, optional value expression)` tuple shape — just the target is now a typed
  node instead of a bare string.
- Most call sites route through `usage.rs`'s `specialization_clauses` (the `subsetting`/
  `redefinition`/`reference_subsetting`/`cross_subsetting` parsers now build the relationship node
  directly, with a real span from operator through target) or `definition_prefix`'s shared
  plumbing, so the ripple was mostly mechanical. A few ad hoc `:>`/`:>>` prefix shapes parsed
  directly outside `usage.rs` (`attribute.rs`'s `attribute_feature_binding`/`metadata_binding`,
  `part/body.rs`'s `exhibit_state`/`connection_usage_member`) needed their own local
  `subsetting_relationship_node` helper and span capture.
- **Side improvement to the previous entry's noted quirk**: `attribute_def`'s leading-`:>`-subset-
  as-typing fallback used `Span::dummy()` for the resulting `TypingRelationship` because the
  leading subset clause it read from had no span of its own. Now that subsetting clauses carry
  real spans (this item), that fallback reuses the `SubsettingRelationship` node's own span
  instead of a dummy one.
- Regenerated the `functional_allocation_4a` and `parts_tree_1a` validation snapshot fixtures
  (schema-only Debug-format diff; confirmed target text, kind, and real spans before
  regenerating).
- Bumps `PARSE_AST_VERSION` to 13.

### PAR-004 (item 3 of 6): typed `ConnectionEnd`/`InterfaceEnd`

- **Added `ast::ConnectionEnd`**: `{ expression: Node<Expression>, span: Span }`, and
  `ast::InterfaceEnd` as a type alias for it. Replaces the plain `Node<Expression>` endpoints on
  `Connect.from`/`to` and `ConnectStmt.from`/`to`/`extra_ends` with `Node<ConnectionEnd>`,
  distinguishing a connector endpoint from an arbitrary standalone expression elsewhere in the
  AST.
- **`InterfaceEnd` is a type alias, not a duplicate struct**: checked `ConnectStmt`'s actual usage
  sites (`src/parser/interface.rs` and `src/parser/connection.rs`, both building a `ConnectStmt`
  from the same shared `connect_ends` parser shape) and
  `InterfaceUsage::TypedConnect`/`Connection` (`src/parser/part/usage.rs`) — an interface end
  carries nothing beyond what a generic connection end carries, both are just a path expression
  with a span. A distinct struct would have no fields of its own.
- **Deviation, noted for a follow-up**: scoped to `Connect`/`ConnectStmt` only, per the requested
  scope. `InterfaceUsage::TypedConnect`/`Connection`'s own `from`/`to` fields (also
  `Node<Expression>` today, and structurally the same "interface end" case) were left untouched —
  a natural follow-up now that `InterfaceEnd` exists, not done here to keep this change to its
  requested shape.
- `connection.rs` and `interface.rs` each define their own `connect_ends` parser (duplicated, not
  shared between the two files); both were updated in lockstep with a small
  `connection_end`/`connect_end` wrapper. `part/usage.rs`'s `connect_` (the part-usage-level
  `connect` statement, distinct from `connect_stmt`) needed its own wrapper too.
- Bumps `PARSE_AST_VERSION` to 14.

## [0.34.0] - 2026-07-15

### Fixed

- **`attribute_usage` accepts a leading visibility modifier**: 0.33.0 made `attribute_def` require
  an explicit `def` keyword whenever it's dispatched alongside `attribute_usage`, but
  `attribute_usage` itself never learned to accept `private`/`protected`/`public` the way
  `attribute_def` already did. A `def`-less, visibility-prefixed declaration — e.g. `private
  attribute zeroDegreeCelsiusInKelvin: ThermodynamicTemperatureValue = 273.15 [K];`, the shape
  used by the official Systems Library's `IntervalScale` catalog entries in
  `SysML Quantities and Units Library/SI.sysml` — correctly failed `attribute_def` (no `def`) but
  then also failed `attribute_usage` (no visibility handling) and fell through to an opaque
  recovered element instead of a proper `AttributeUsage`. `attribute_usage` now accepts and
  discards the same optional visibility prefix as `attribute_def`.

## [0.33.0] - 2026-07-13

Fixes PAR-001: `attribute def` vs. `attribute` usage were ambiguous in every body that permits
both (part, port, requirement, metadata), and the same class of bug existed for non-connector
`interface` members in part-def bodies. Both are now classified solely by an explicit, mandatory
`def` keyword in those ambiguous body contexts, rather than inferred from typing, modifiers, or
fallback parser ordering.

### Fixed

- **`attribute_def` requires `def`**: previously, `attribute_def` was tried before
  `attribute_usage` in part/port/requirement/metadata bodies and only deferred to
  `attribute_usage` for two narrow cases (`redefines`/`:>>`, or a fully untyped `attribute name =
  value`). A plain typed declaration without `def` — e.g. `attribute temperature :
  Temperature;` — fell through and was silently accepted as an `AttributeDef`. `attribute_def`
  now unconditionally requires `def` whenever it's dispatched alongside `attribute_usage`, so
  classification no longer depends on typing or value presence.
- **`attribute_usage` no longer drops a value bound in a leading `:>` (subsets) clause**: exposed
  by the fix above — `subsetting()` parses `target = value` as one unit, but `attribute_usage`'s
  merge logic kept only the target and discarded the value (e.g. `attribute v :> ISQ::speed = 0.9
  [m/s];` lost its default). The captured value is now threaded through as a fallback when no
  separate value expression follows.
- **`interface_def_required` for part-def bodies**: same bug class as `attribute_def`.
  `interface_usage` only recognizes connector forms (`connect ... to ...`), so a non-connector
  interface member without `def` (e.g. `interface foo : SomeInterfaceType;`) fell through and was
  silently accepted as an `InterfaceDef`. Part-def bodies now dispatch a new
  `interface_def_required` (mirroring the existing `item_def`/`item_def_required` split) that
  mandates `def`; a non-connector interface usage form is not yet supported by this parser and
  correctly surfaces as an explicit recovery/error element with a diagnostic instead of a false
  `InterfaceDef`. Package-level `interface_def` keeps `def` optional — the standard library uses
  bare, `def`-less `interface` usages at namespace level (e.g. `abstract interface interfaces:
  Interface[0..*] nonunique :> connections { ... }` in `Systems Library/Interfaces.sysml`) that
  this parser currently folds into `InterfaceDef`, and there's no dedicated package-level
  `interface_usage` dispatch to catch them instead.
- **`PARSE_AST_VERSION`** bumped from `7` → `8`: definition/usage classification changed for the
  cases above, so cached parses built against 0.32.x schema must be invalidated.

An earlier draft of this fix also made `port_def`, `constraint_def`, and `calc_def` require `def`
unconditionally. That broke the full SysML v2 release validation suite (`cargo test --test
validation -- --include-ignored` with `SYSML_V2_RELEASE_DIR` set): the standard library uses the
same bare, `def`-less usage pattern at namespace level for `port`, `constraint`, and `calc` (e.g.
`abstract port ports : Port[0..*] nonunique :> objects { ... }` in `Systems Library/Ports.sysml`,
and similarly in `Calculations.sysml`/`Constraints.sysml`), and none of these three have a
dedicated usage-form parser to fall back to at that level. All three were reverted to optional
`def`, same as `connection_def` (which was correctly left alone from the start — its
hash-annotation prefix, e.g. `#derivation connection { ... }`, is itself a valid definitional
marker in place of `def`).

### Added

- Regression tests: `test_part_def_body_distinguishes_attribute_def_from_usage_by_def_keyword`
  (the `Sensor` acceptance case — one `AttributeDef`, three `AttributeUsage`s for typed, untyped,
  and initialized forms without `def`) and
  `test_part_def_body_never_misclassifies_non_connector_interface_as_definition` in
  [`tests/parser/structure.rs`](tests/parser/structure.rs).

### Notes

- Verified against the full SysML v2 release validation suite (`cargo test --test validation --
  --include-ignored` with `SYSML_V2_RELEASE_DIR` pointing at a fetched
  `Systems-Modeling/SysML-v2-Release` checkout, matching `.github/workflows/ci.yml`'s `validation`
  job) in addition to the default `cargo test`. Regenerated
  [`tests/validation/snapshots/parts_tree_1a.txt`](tests/validation/snapshots/parts_tree_1a.txt)
  for the expected attribute reclassification in `01-Parts Tree/1a-Parts Tree.sysml`.

## [0.32.0] - 2026-07-06

Extends `variant` members in variation part bodies to support typed inline declarations
(SysML §7.6.7), and surfaces the leading `abstract` prefix on requirement, case, analysis,
verification, and use-case definitions/usages as `is_abstract` on the AST node (previously
accepted at parse time but discarded).

### Added

- **`VariantUsage.typed` / `VariantTypedUsage`**: typed `variant` members inside variation part
  def/usage bodies — `variant part name : Type { … }`, `variant attribute name = expr;`,
  `variant item …`, `variant port …` — in addition to the existing untyped reference form
  (`variant name;`, `typed: None`). `VariantTypedUsage` carries `Part`, `Attribute`, `Item`, or
  `Port` nested usage nodes. `variant_usage()` tries each kind parser before falling back to the
  untyped name-and-semicolon form.
- **`is_abstract` on requirement and case families**: `RequirementDef`, `RequirementUsage`,
  `CaseDef`, `CaseUsage`, `AnalysisCaseDef`, `AnalysisCaseUsage`, `VerificationCaseDef`,
  `VerificationCaseUsage`, `UseCaseDef`, and `UseCaseUsage` each gain `is_abstract: bool` (`true`
  for `abstract requirement def …`, `abstract analysis …`, etc.). Definition parsers read the
  flag from `parse_definition_prefix`; usage parsers capture a leading `abstract` keyword before
  the kind keyword.
- **Regression tests** [`tests/abstract_requirement_analysis_flags.rs`](tests/abstract_requirement_analysis_flags.rs)
  for `is_abstract` on requirement/analysis/verification/use-case defs and usages; extended
  [`tests/variation_variant_body.rs`](tests/variation_variant_body.rs) with the spec's
  `TransmissionChoices` typed `variant part` example.
- **`PARSE_AST_VERSION`** bumped from `6` → `7` to invalidate caches built against the 0.31.x
  schema.

## [0.31.0] - 2026-07-06

Fixes S42-LIM-014: `variant` members inside a `variation part def` body now parse as structured
AST nodes instead of falling through to error recovery. Part usage bodies already supported this
since 0.25.2 (`PartUsageBodyElement::VariantUsage`); part definition bodies did not.

### Added

- **`PartDefBodyElement::VariantUsage`**: `variant` *name* `;` inside a `variation part def` brace body (e.g. `variation part def NavigationSensorSuiteChoice :> SensorAssembly { variant tofImuOnly; … }`). `part_def_body_element()` dispatches via the existing `variant_usage` parser (now `pub(crate)`); `b"variant"` was already in `PART_BODY_STARTERS` from 0.25.2 so recovery did not abort, but unrecognized members were previously misclassified as recovery errors rather than owned `VariantUsage` nodes.
- **Regression test** [`tests/variation_variant_body.rs`](tests/variation_variant_body.rs) for a three-variant `variation part def` body with no recovery `Error` nodes.
- **`PARSE_AST_VERSION`** bumped from `5` → `6` to invalidate caches built against the 0.30.x schema.

## [0.30.0] - 2026-07-03

Closes all 7 open follow-ups listed in `docs/PARSER_BACKLOG_ROADMAP.md` § 5 from the 0.29.0
state/action/connector audit, plus three unrelated `doc`-comment parsing gaps found while
fixing a Babel42 Components-tab bug report.

### Added

- **`doc` support in port usage bodies**: `PortBodyElement` gains a `Doc(Node<DocComment>)` variant. Previously a `doc /* ... */` block inside a `port name : Type { ... }` *usage* body (as opposed to a `port def` body, which already supported it) failed to parse, and error recovery misclassified the doc text as a "bare feature declaration in part definition body".
- **`doc` support in `connection def` bodies**: `ConnectionDefBodyElement` gains `Doc(Node<DocComment>)`. `connection_def_body_element()` also gains an `Error(Node<ParseErrorNode>)` variant; `connection_member_body` is migrated from a hand-rolled recovery loop (whose only fallback silently discarded every member *after* an unrecognized one, not just the bad one) to the shared `parse_structured_brace_members` helper, matching `port_body_brace`.
- **`doc` support in interface usage connect bodies**: `InterfaceUsageBodyElement` gains `Doc(Node<DocComment>)`. Previously a `doc` block inside `interface ... connect ... to ... { ... }` caused the entire interface usage to be discarded as a generic recovery `Error` node one level up (`connect_body_with_elements` had no recovery path at all).
- **`if` / `while` / `terminate` control nodes**: new `IfStmt`, `WhileStmt`, `TerminateStmt` AST nodes and matching `ActionDefBodyElement`/`ActionUsageBodyElement` variants. `if`/`while` bodies are fully structured (`ActionDefBody`, reusing `action_def_body_brace` for real recursion, including nested control nodes), not the opaque `FirstMergeBody` that `decide`/`join`/`fork` use. `terminate` accepts an optional target expression (`terminate;` / `terminate someAction;`). Both `alt()` dispatchers needed nesting into a sub-`alt()` to stay under nom's 21-branch tuple limit.
- **Standalone `succession` usage**: new `SuccessionUsage` AST node (`OccurrenceBodyElement::SuccessionUsage`) for `succession (first)? source then target;` written directly in a definition/occurrence body — distinct from the action-body `FirstStmt`/`MergeStmt` control node and from `succession flow X to Y;`. Also models the multiplicity-bearing form actually used by the SysML Systems Library (`succession [seBeforeNum] first [0..1] sourceEvent then [0..1] self;` in `Flows.sysml`): `SuccessionUsage.multiplicity`/`source_multiplicity`/`target_multiplicity`. Previously swallowed as opaque `Other(String)` text via `DEFINITION_BODY_OPAQUE_STARTERS`.
- **Transition trigger `via`**: `TransitionAccept::Payload`/`Shorthand` each gain an `Option<Node<Expression>>` for a trailing `via <port>` clause (e.g. `accept TurnOn via commPort`). Previously only the `do`-effect `accept`/`send` forms supported `via`; the trigger clause (before `if`/`do`) did not.
- **`satisfy requirement <name> : <Type> by <expr>`**: `Satisfy` gains `inline_requirement: Option<InlineSatisfyRequirement>` for the fuller named/typed requirement-usage form, reusing `optional_typings()` from `usage.rs`. The bare `satisfy <ref> (by <expr>)?;` shorthand is unaffected (`inline_requirement: None`).
- **`assert constraint` / `satisfy` reachable from more scopes**: `PartDefBodyElement` gains `AssertConstraint(Node<AssertConstraintMember>)` and `Satisfy(Node<Satisfy>)` — both previously only reachable from `occurrence def` bodies (`assert constraint`) or package level (`satisfy`), not `part def` bodies. `OccurrenceBodyElement` gains `Satisfy(Node<Satisfy>)` (occurrence def bodies already had `AssertConstraint`). `b"assert"` added to `PART_BODY_STARTERS`; `b"satisfy"` added to `OCCURRENCE_BODY_STARTERS`.
- **KerML arrow-invocation operator**: `postfix()` in `expr.rs` now parses `->name` / `->name(args)` (e.g. `collection->size()`, `powerProfile->size()-1`) at the same precedence level as `.` member access, desugaring into the existing `Expression::MemberAccess`/`Invocation` shapes — no new `Expression` variant, so no downstream exhaustive matches needed updating.
- **`PARSE_AST_VERSION`** bumped from `4` → `5` to invalidate caches built against the 0.29.x schema.

### Changed

- **`AssignStmt.rhs`**: changed from `String` to `Node<Expression>`, unblocked by the arrow-invocation operator above (real models commonly write `x := collection->size();`, which previously required the raw-text fallback).
- **`ForLoop.range` raw-text fallback**: retained as a defensive net (not removed — recovery/fallback paths are kept per project convention), but the arrow-invocation operator above means it's no longer hit for the common case; doc comment updated accordingly.

## [0.29.0] - 2026-07-01

### Added

- **State `do`/`exit` actions**: `StateDefBodyElement` gains `Do(Node<DoAction>)` and `Exit(Node<ExitAction>)` variants, mirroring the existing `Entry` handling. Previously `do action ...` / `exit action ...` in a state body fell through to error recovery; only `entry` was recognised. `b"do"` / `b"exit"` added to `STATE_BODY_STARTERS`.
- **Control nodes `decide` / `join` / `fork`**: new `DecisionStmt`, `JoinStmt`, `ForkStmt` AST nodes and `ActionDefBodyElement`/`ActionUsageBodyElement` variants, parsed the same way as the existing `MergeStmt`. The action-body keyword lists previously listed the non-spec keyword `decision` instead of `decide`, and had no parser at all for `join`/`fork`.
- **Negated `assert` / `satisfy`**: `AssertConstraintMember` and `Satisfy` both gain `is_negated: bool`. `assert not constraint { ... }` and `(assert)? not satisfy X (by Y)?;` now parse; previously `not` after `assert` was unhandled and `assert`-prefixed `satisfy` had no parse path at all (only the bare `satisfy X by Y;` shorthand worked).
- **Structured transition `do` effect**: new `TransitionEffect` enum (`Perform`, `Accept`, `Send`, `Assign`, `Expression`) replaces the raw `Node<Expression>` previously stored on `Transition.effect`. Recognises `do action name : Type`, `do accept payload (: Type)? (via expr)?`, `do send payload (: Type)? (via expr)? (to expr)?`, and `do assign lhs := rhs`; falls back to a bare expression for anything else.
- **`ConnectStmt.extra_ends`**: `ConnectStmt` gains `extra_ends: Vec<Node<Expression>>` for the SysML v2 n-ary connector/interface form `connect (a, b, c, ...)`. The ordinary binary `from ... to ...` form is unaffected (`extra_ends` is empty).
- **`PARSE_AST_VERSION`** bumped from `3` → `4` to invalidate caches built against the 0.28.x schema.

### Changed

- **`ForLoop.range`**: changed from `String` to `Node<Expression>`. The `for x in <range> { ... }` range now parses as a structured expression (e.g. `1..10`); falls back to raw text only when the expression grammar can't parse the range (e.g. KerML `->` arrow-invocation syntax, not yet modelled — see `docs/PARSER_BACKLOG_ROADMAP.md` § 5).
- **`AssignStmt.lhs`**: changed from `String` to `Node<Expression>`, parsed via `path_expression` (matches spec's `AssignmentTargetParameter` feature-chain shape). `AssignStmt.rhs` remains a raw `String` (out of scope for this pass).

See `docs/PARSER_BACKLOG_ROADMAP.md` § 5 for the full list of gaps this closes and the related follow-ups intentionally left open (`if`/`while`/`terminate` control nodes, standalone `succession` usage, transition trigger `accept ... via`, full `satisfy requirement name : Type` form, `assert`/`satisfy` scope wiring, KerML arrow-invocation expressions).

## [0.28.0] - 2026-06-29

### Added

- **`MetadataAnnotation` in use-case, view-def, and calc-def bodies**: `UseCaseDefBodyElement`, `ViewDefBodyElement`, and `CalcDefBodyElement` now carry a `MetadataAnnotation` variant. `@Name` annotations in those bodies are parsed via the structured `metadata_annotation()` path (previously fell through to the generic `Annotation` fallback or were silently skipped). Recovery starters updated: `b"@"` added to `USE_CASE_BODY_STARTERS`, `VIEW_DEF_BODY_STARTERS`, and `CALC_DEF_BODY_STARTERS`.
- **`CaseReturnDecl`**: new AST node modelling `return [attribute] name [: Type] [= expr] ;` and `return :>> name [= expr] ;` in analysis and verification case bodies. Adds `UseCaseDefBodyElement::CaseReturnDecl`. Fields: `name: String`, `name_span: Option<Span>`, `type_name: Option<String>`, `is_redefine: bool`. Previously these forms fell through to `Other`.
- **Rep language diagnostics**: `textual_representation()` now parses `language STRING_VALUE` resiliently. A missing `language` keyword produces a `TextualRepresentation` node with `language_span = None`; an empty language string is flagged. `collect_errors` emits `missing_rep_language` or `invalid_rep_language` (both already in `diagnostic_catalog.rs`) for these cases. Wired in requirement body and package body collectors.
- **`PARSE_AST_VERSION`** bumped from `2` → `3` to invalidate caches built against the 0.27.x schema.
- **Recovery tests for view-def and constraint-def bodies**: `view_def_recovery_inserts_error_node_and_keeps_later_render` and `constraint_def_recovery_inserts_error_node_and_keeps_later_sibling` added to `tests/recovery_diagnostics_integration.rs`, verifying that a malformed token produces a `ParseErrorNode`, surfaces as a diagnostic, and does not abort parsing of subsequent members.

### Fixed

- **`textual_representation()` resilience**: the `language STRING_VALUE` clause is now parsed with soft-failure so a missing `language` keyword produces a structured node (with `language_span = None`) rather than a hard nom error, enabling the error collector to emit a targeted `missing_rep_language` diagnostic.

## [0.27.0] - 2026-06-29

### Added

- **`InOutDecl.value`**: `in`/`out`/`inout` parameter declarations now carry an optional `value: Option<Node<Expression>>` field. The parser recognises `= expr` default-value initialisers after the type annotation and stores them; the error-recovery path yields `None`.
- **`RefBody::Brace { elements }`**: the unit variant `RefBody::Brace` is replaced by a struct variant carrying `elements: Vec<Node<ActionDefBodyElement>>`. Action-context ref bodies (`ref action name: Type { … }`) are fully parsed into structured elements via `parse_structured_brace_members`; other ref-body contexts (state, part, interface, connection) remain opaque and produce an empty element list.
- **`Satisfy.body_elements`**: `Satisfy` gains `body_elements: Option<Vec<Node<ConstraintDefBodyElement>>>`. Braced satisfy bodies now expose their structured constraint members instead of discarding them; semicolon-terminated satisfies yield `None`.
- **`Import.target_span`**: `Import` gains `target_span: Span` recording the source span of the qualified name (excluding `::*` / `::**` suffix), enabling semantic-token providers to highlight only the name portion.
- **`PARSE_AST_VERSION`** bumped from `1` → `2` to invalidate caches built against the 0.26.x schema.

### Fixed

- **Error collection for `RefBody::Brace { elements }`**: `collect_action_def_body_errors` now recurses into `ActionDefBodyElement::RefDecl` bodies via the new `collect_ref_body_errors` helper, surfacing `ParseErrorNode`s nested inside action ref bodies as LSP diagnostics.
- **Error collection for `Satisfy.body_elements`**: `collect_part_usage_body_errors` and `collect_package_body_errors` now walk `Satisfy.body_elements` via `collect_constraint_body_element_errors`, surfacing constraint-body recovery errors inside braced satisfy statements.

## [0.26.0] - 2026-06-26

### Added

- **`serde` feature**: all AST types (`Span`, `Node<T>`, `Expression`, operators, and every `pub struct` / `pub enum` in `core`, `common`, `root`, `package`, `structure`, `behavior`, `requirement`, `view`, `kerml_fallback`) now conditionally derive `serde::Serialize` / `serde::Deserialize` when the `serde` feature is enabled. Enable with `sysml-v2-parser = { version = "0.26.0", features = ["serde"] }`. `DiagnosticCategory` and `DiagnosticSeverity` from `error` also gain the derives so that `ParseErrorNode` (embedded in the AST) round-trips cleanly.
- **`PARSE_AST_VERSION: u32` constant** (in `lib.rs`): must be incremented on any breaking AST schema change. Consumers that cache serialized parse results (e.g. an LSP parse cache keyed by content hash) embed this value in cache entries and reject stale entries on mismatch.

### Fixed

- **Diagnostic collection gaps** in `collect_errors.rs`: `ParseErrorNode`s nested inside the bodies of `CaseDef`, `CaseUsage`, `AnalysisCaseDef`, `AnalysisCaseUsage`, `VerificationCaseDef`, `VerificationCaseUsage`, `ViewpointDef`, `ViewpointUsage`, `RenderingDef`, `PortDef`, `AttributeDef`, `ItemDef`, `IndividualDef`, `MetadataDef`, `MetadataUsage`, `OccurrenceDef`, `OccurrenceUsage`, `AllocationDef`, `AllocationUsage`, `FlowDef`, and `FlowUsage` were silently dropped and never surfaced as LSP diagnostics; they now propagate correctly.
- **`collect_part_def_body_errors`**: errors inside `ExhibitState`, `RequirementUsage`, `OccurrenceUsage`, `AttributeDef`, and `AttributeUsage` members of part definition bodies now surface.
- **`collect_part_usage_body_errors`**: errors inside `OccurrenceUsage` and `AttributeUsage` members of part usage bodies now surface.
- Five new helper collectors introduced: `collect_attribute_body_errors`, `collect_definition_body_errors`, `collect_occurrence_usage_body_errors`, `collect_port_def_body_errors`, `collect_rendering_def_body_errors`.
- **Parser gaps in SysML standard library**: attribute, metadata, occurrence-definition, port-definition, view-definition, and rendering-definition bodies now recognise and capture as `Other` a range of previously-unhandled syntax forms that appear in the SysML standard library (e.g. `ref self`, `item start`, `end source`, `abstract ref port`, `derived ref item`, `binding`, `connection`, `in event occurrence`, `succession`, multi-target `:>>`, and conditional `if ? else` expressions in attribute values). All 94 standard-library files now parse without diagnostics.

## [0.25.4] - 2026-06-12

### Added

- **Generic `FlowUsage`**: unified parser for `flow`, `message`, and `succession flow` with optional name, `of` payload, `from`/`to` or shorthand `expr to expr`, and `DefinitionBody` brace bodies.
- **`FlowUsageKind`** and extended **`FlowUsage`** AST (replaces anonymous **`Flow`** struct in action bodies).
- **`FlowUsage`** wiring in `OccurrenceBodyElement`, `PartDefBodyElement`, `PartUsageBodyElement`, `UseCaseDefBodyElement`, and action bodies (via shared `flow_usage_member`).

### Changed

- **`flow_usage` / `flow_usage_member`**: supersedes named-only package parser and action-body `flow_` helper.
- **`PART_BODY_STARTERS` / `OCCURRENCE_BODY_STARTERS`**: include `flow`, `message`, `succession`.

## [0.25.3] - 2026-06-12

### Fixed

- **State transitions**: `transition <name> first <source> then <target>` no longer sets `is_initial` on named transitions; only unnamed `transition first … then …` forms are initial transitions.

## [0.25.2] - 2026-06-11

### Added

- **`PartUsage.usage_prefix`**: optional `abstract` or `variation` prefix on part usages (package-level `variation part …` and nested part usage bodies).
- **`PartUsageBodyElement::VariantUsage`** and **`VariantUsage`**: `variant` *name* `;` inside variation part usage bodies.
- **`variation` / `variant`** in `PART_BODY_STARTERS` so part usage body recovery does not abort on variation modelling members.

### Changed

- **`part_usage`**: parses leading `abstract` / `variation` before `part` (nested bodies); package-level `part_def_or_usage` propagates `usage_prefix` onto usages.
- **Validation fixtures** updated for the new `PartUsage` field (`usage_prefix: None`).

## [0.25.1] - 2026-06-11

### Added

- **`MetadataKeywordUsage`** in action and usage body element parse paths.
- **`Expression::MetaCast`**: reflective `meta` cast expressions.
- **`about` targets** on metadata annotations and metadata usages.
- **Tests** in [`spec42_diagnostics_ast.rs`](tests/spec42_diagnostics_ast.rs) for metadata keyword, `about`, and meta-cast forms.

## [0.24.0] - 2026-06-10

### Added

- **`ConstraintDefBodyElement::MetadataAnnotation`**: `@Name : Type` in constraint definition bodies (not only generic expressions).
- **`b"@"`** in `CONSTRAINT_DEF_BODY_STARTERS` for structured recovery.
- **Fixture** [`constraint-metadata-annotation.sysml`](tests/fixtures/constraint-metadata-annotation.sysml).
- **`ReturnRef.return_expression`**: structured `return <expr>;` inside verification return-ref bodies.
- **Recovery tests** for state `ref` brace bodies and part-usage bind/ref connect bodies.

### Changed

- **Opaque brace bodies** in `state.rs` (`ref` bodies) and `part/usage.rs` (bind/ref connect bodies) use structured recovery instead of silent `advance_to_closing_brace` (5 sites removed).
- **`use_case_def_body_brace`** uses `parse_structured_brace_members` (removes body-level abort); `ref :>>` and `return ref` inner bodies parse with structured recovery.
- **`return_expression_stmt`** shared between calc and return-ref bodies (was private `calc_return_expression`).

## [0.23.0] - 2026-06-10

### Added

- **`Expression::Classification`**: `@Metaclass` filter/guard forms (e.g. `@SysML::PartUsage`) no longer stored as `FeatureRef("@…")`.
- **`Expression::TypeCheck`**: `istype`, `hastype`, and `as` type tests with optional operand.
- **`Expression::Select` / `Collect`**: structured `.?` / `.**` selector expressions.
- **Typed `stakeholder name : Type;`**: extends `StakeholderMember` while keeping shorthand `stakeholder ConcernRef;`.
- **`MetadataAnnotation`** variants on `StateDefBodyElement` and `PartDefBodyElement` parse paths.
- **Fixtures** [`expression-classification.sysml`](tests/fixtures/expression-classification.sysml), [`stakeholder-typed.sysml`](tests/fixtures/stakeholder-typed.sysml).

### Changed

- **Opaque brace bodies** in `action.rs` and `requirement.rs` use structured recovery instead of silent `advance_to_closing_brace` (11 sites removed).
- **`constraint_body` / `satisfy` connect bodies** delegate to `structured_constraint_body`.
- **`metadata_ref_primary`** emits `Classification` AST nodes.

## [0.22.0] - 2026-06-09

### Added

- **`ItemUsage.direction`**: optional `InOut` on item usages parsed as `in`/`out`/`inout item …` in port def bodies.
- **`directed_item_usage`**: parser path for direction-prefixed item usages (SysML §7.6.3 / port directed-features table).
- **`PortDefBodyElement::ItemUsage`**: port def brace bodies accept directed items before legacy `in_out_decl` pins.
- **`tests/vacuuming_types_parse`**: inline fixtures for directed port items, block/line comments with braces, and optional live-corpus checks via `MBSE_VACUUM_EXAMPLE_DIR`.
- **Fixture** [`tests/fixtures/port-directed-item-inout.sysml`](tests/fixtures/port-directed-item-inout.sysml).

### Fixed

- **`in_out_decl`**: directed port pins accept `:>` subsetting (e.g. `out volume :> ISQSpaceTime::volume`), not only `:` typing.
- **EOF brace balance**: `has_unclosed_brace` / `extra_closing_brace_at_eof` ignore `{`/`}` inside `//` and `/* */` comments (fixes false `missing_closing_brace` on commented-out blocks).
- **Recovery**: `local_recovery_line_boundary` skips `//` line comments correctly; bounds check in `balanced_inline_depth`.

### Changed

- **`direction_prefix`**: `pub(crate)` in [`attribute.rs`](src/parser/attribute.rs) for reuse by item and attribute directed-usage parsers.

## [0.21.0] - 2026-06-09

### Added

- **`AttributeUsage.direction`**: optional `InOut` when parsed as `in`/`out`/`inout attribute …` in port def bodies.
- **`directed_attribute_usage`**: parser path for direction-prefixed attribute usages, including `out attribute redefines …`.

### Fixed

- Port def bodies no longer mis-parse `out attribute redefines name :> Type` as `InOutDecl` with name `redefines`.

## [0.20.0] - 2026-06-08

### Added

- **DefinitionBody parity** — `flow def`, `flow`/`message` usage, `allocation def`, and `allocation`/`allocate` usage brace bodies now parse occurrence-style members (`attribute`, `part`, `occurrence`, `assert constraint`, `doc`, …) via shared [`occurrence_body.rs`](src/parser/occurrence_body.rs), aligned with `occurrence def` bodies.

### Changed

- Doc-only flow/allocation brace bodies now surface as `DefinitionBodyElement::OccurrenceMember(Doc(...))` instead of top-level `DefinitionBodyElement::Doc`.
- Unknown statements in generic `DefinitionBody` brace bodies emit recovery `Error` nodes instead of being silently skipped.

## [0.19.0] - 2026-06-08

### Breaking

- **`ActionUsage.accept` / `ActionUsage.send`**: now `Option<PayloadClause>` (was `Option<(String, String)>`).
- **`Transition`**: added `is_initial`, `accept: Option<TransitionAccept>`; `BinaryOperator` / `UnaryOperator` replace raw operator strings in expressions.

### Added

- **`PayloadClause`**, **`TransitionAccept`**, **`FinalState`** AST members for state-machine accept/send/final syntax.
- **`MetadataKeywordUsage`** (`#keyword`) in part, state, requirement, and use-case bodies.
- **`StakeholderMember`**, **`PurposeMember`**, **`TextualRep`** in requirement/viewpoint bodies.
- **`spec42_diagnostics_ast`** integration tests and fixtures for the June 2026 parser wave.

## [0.18.0] - 2026-06-05

### Breaking

- **`MetadataDef.body`**: now `AttributeBody` (was `DefinitionBody`) so `attribute` members in metadata definitions parse structurally like item definitions.
- **`PackageBodyElement`**: added `MetadataUsage` for package-level `metadata name : Type` declarations.

### Added

- **`MetadataUsage`** AST and `metadata_usage` parser (BNF MetadataUsageDeclaration).
- **Expose feature chains**: `expose` targets accept dot-separated usage segments after the initial qualified name (SysML §7.6.6).

### Removed

- **`invalid_qualified_name_separator`** diagnostic for valid expose feature-chain notation (dots between usage segments).

## [0.17.0] - 2026-06-04

### Breaking

- **`AttributeUsage`**: added `subsets`, `references`, and `crosses` (`Option<String>`) for `:>` / `::>` / `=>` clauses on attribute usages. Manual struct literals and destructuring must include the new fields (`None` when absent).
- **`PortUsage`**: added `references` and `crosses` for the same operators on port usages.

### Added

- **P2–P4 parser debt (complete)**: plans and status in [`docs/PARSER_DEBT_P2_PLAN.md`](docs/PARSER_DEBT_P2_PLAN.md), [`docs/PARSER_DEBT_P3_PLAN.md`](docs/PARSER_DEBT_P3_PLAN.md), [`docs/PARSER_DEBT_P4_PLAN.md`](docs/PARSER_DEBT_P4_PLAN.md); P4 checklist marked done in [`docs/PARSER_TECHNICAL_DEBT.md`](docs/PARSER_TECHNICAL_DEBT.md).
- **Structured view and part definition bodies**: `view_body` and `part_def_body_brace` use `parse_structured_brace_members_with_skip` with scoped recovery (`BodyElementRecover`, `view_body_recovery`); recovery nodes are retained when recovery ends at `}` (fixes empty view bodies and missing expose diagnostics).
- **Definition headers** ([`src/parser/definition_header.rs`](src/parser/definition_header.rs)): shared header parsing; pilot use in item and view definition paths.
- **Expression surface**: `implies` below `or` / `and` in [`src/parser/expr.rs`](src/parser/expr.rs) with unit coverage.
- **Recovery and LSP**: clearer `Many0` / `Many1` messages in [`src/parser/diagnostics.rs`](src/parser/diagnostics.rs); `expose_member` rejects `.` after a qualified expose name; `tests/recovery_body_scopes.rs` adds `part_def_recovery_keeps_later_members`.
- **Module layout (internal, public API unchanged)**: `src/ast.rs` split into `src/ast/`; parser helpers split into `diagnostics.rs`, `recovery.rs`, `collect_errors.rs`, `parse.rs`; `part.rs` split into `src/parser/part/` (`mod`, `prelude`, `body`, `def`, `usage`); integration tests split under `tests/parser/`.

### Changed

- **Port and attribute usages**: wire `references` / `crosses` (and attribute `subsets`) from shared `usage_header` parsing; AST normalization updated in [`src/ast/mod.rs`](src/ast/mod.rs).
- **Validation snapshots**: `parts_tree_1a` and `functional_allocation_4a` AST snapshots refreshed for structured-body and usage-header shapes.
- **BNF compliance test paths**: part grammar references `part/def.rs` and `part/usage.rs` after the part module split.

### Fixed

- **View body recovery**: structured brace loop no longer drops the final recovery `Error` node when the skip ends at `}` (regression that hid invalid `expose` separator diagnostics).
- **Clippy**: `#[allow(clippy::large_enum_variant)]` on affected enums in [`src/ast/structure.rs`](src/ast/structure.rs) after usage AST growth.

### Migration (Spec42 and similar hosts)

1. Bump to `sysml-v2-parser` `0.17.0` (crates.io or tag `v0.17.0`).
2. Extend `AttributeUsage` / `PortUsage` construction and matches with `subsets` / `references` / `crosses` as needed (`None` when not used).
3. Re-run `cargo test`, `cargo test --test validation -- --include-ignored`, and `cargo test --test bnf_compliance` with `SYSML_V2_RELEASE_DIR` set.
4. If you snapshot AST text, refresh fixtures after bumping.

[0.17.0]: https://github.com/elan8/sysml-v2-parser/compare/v0.16.0...v0.17.0

## [0.16.0] - 2026-06-03

### Added

- **Requirement body actors**: `RequirementActorDecl` and `actor_decl` in requirement definition bodies (anonymous `actor : Type;` mirrors existing `subject : Type;`).
- **Enumeration usages in part bodies**: `EnumerationUsage`, `enum_usage` parser, and `PartDefBodyElement::EnumerationUsage` / `PartUsageBodyElement::EnumerationUsage` for `enum name : Type;` inside part definitions and usages.
- **Part definition members**: `ItemUsage` and `CalcUsage` in `part_def_body_element` (library-style `item` / `calc` usages in part defs).
- **Diagnostics taxonomy** ([`src/parser/mod.rs`](src/parser/mod.rs)): `DiagnosticCategory`, `DiagnosticSeverity` on `ParseError`; classification for invalid requirement short names (`id '…'`), bare features in part defs, invalid typing operators, and related recovery codes.
- **Editor-oriented post-processing**: cascade suppression (`recovery_cascade_suppressed`), deduplication by specificity, and `suppress_redundant_closing_brace_errors` when a line already reports an invalid `{…}` statement block.
- **Corpus-oriented checks**: `collect_implicit_attribute_in_part_def_warnings`, `collect_requirement_id_dialect_diagnostics`; Apollo regression test [`tests/apollo_regressions.rs`](tests/apollo_regressions.rs).
- **Recovery fixtures/tests**: anonymous actor in requirement, enum in part def, calc usage in part def, bare feature hint, nested part-def typed usages, requirement `id` dialect hint; glued `}package` now expected to parse cleanly.

### Changed

- **`parse_with_diagnostics`**: no longer emits `missing_statement_separator_between_members` for valid glued `}package` boundaries; stricter trailing-`}` handling at root with `unexpected_closing_brace` where appropriate.
- **Recovery**: `missing_member_name` skips anonymous `subject` / `actor` before `:` only in `"requirement body"` scope (use case `actor:` without a name still diagnosed).
- **`part_usage_body_element`**: nested `alt` to stay within nom tuple limits after new enum arm.

### Fixed

- **False positives** on spec-aligned models: `missing_member_name` on `actor : Type` in requirement bodies; `unexpected_keyword_in_scope` for `enum` in part defs; bogus separator errors at `}package`.
- **SurveillanceDrone-errors** validation expectations aligned with multi-package recovery (four root packages, three member-level errors).

### Migration (Spec42 and similar hosts)

1. Bump to `sysml-v2-parser` `0.16.0` (crates.io or tag `v0.16.0`).
2. Match on `RequirementDefBodyElement::RequirementActorDecl` (not a separate top-level `ActorDecl` in requirement bodies — use case `ActorDecl` remains distinct).
3. Handle `PartDefBodyElement::EnumerationUsage` and `PartUsageBodyElement::EnumerationUsage` in graph builders (or ignore like other usage members).
4. Remove handling for diagnostic code `missing_statement_separator_between_members` if you branched on it.
5. Re-run `cargo test` and validation fixtures after bumping.

[0.16.0]: https://github.com/elan8/sysml-v2-parser/compare/v0.15.0...v0.16.0

## [0.15.0] - 2026-06-03

### Breaking

- **`PortBody`**: removed variant `BraceWithPorts { elements: Vec<Node<PortUsage>> }`. Nested port bodies now use `PortBody::Brace { elements: Vec<Node<PortBodyElement>> }` with structured members (`PortUsage`, `InOutDecl`, `Error`, `Other`). Update exhaustive matches and any code that assumed nested ports were only `PortUsage` nodes.
- **`AttributeBody`**: brace bodies are now `AttributeBody::Brace { elements: Vec<Node<AttributeBodyElement>> }` instead of an opaque skipped brace. Members include nested attributes, doc comments, annotations, and recovery `Error` nodes.
- **`DefinitionBody` / `RenderingDefBody`**: generic definition and rendering definition brace bodies now expose structured `DefinitionBodyElement` / `RenderingDefBodyElement` lists (doc, occurrence members, recovery errors) rather than opaque skipped content for occurrence, rendering, flow, allocation, and metadata families.

### Added

- **BNF compliance gate (100% `implemented`)**: machine-readable map [`docs/bnf_coverage.map`](docs/bnf_coverage.map) and [`tests/bnf_compliance.rs`](tests/bnf_compliance.rs) classify all 640 SysML/KerML textual productions; new tests assert zero `partial` map rules and full production coverage. See [`docs/BNF_COVERAGE.md`](docs/BNF_COVERAGE.md) and [`docs/BNF_COMPLIANCE_MATRIX.md`](docs/BNF_COMPLIANCE_MATRIX.md).
- **Shared usage grammar** ([`src/parser/usage.rs`](src/parser/usage.rs)): `usage_header`, `feature_usage_header`, `specialization_clauses`, `subsetting` / `redefinition`, plus `references` (`::>`) and `crosses` (`=>`) operators; supports `defined by`, `typed by`, conjugated types (`~`), and multiple specialization clauses (last-wins where the AST stores a single target).
- **Structured body parsing** ([`src/parser/body.rs`](src/parser/body.rs)): `parse_structured_brace_members` and `advance_to_closing_brace` replace opaque `skip_until_brace_end` in many high-traffic modules (attribute, part, port, occurrence, rendering, flow, allocation, metadata, connection, interface, import, alias, enumeration, constraint, use case).
- **Expression surface** ([`src/parser/expr.rs`](src/parser/expr.rs)): `select` (`.?`), `collect` (`.**`), and parenthesized sequence expressions; precedence-aware binary/unary chain unchanged as the main `expression()` entry point.
- **BNF surface helpers** ([`src/parser/bnf_surface.rs`](src/parser/bnf_surface.rs)): shared entry points and unit tests for lexical terminals, empty productions, and usage/definition declaration fragments.
- **Lexical operators** ([`src/parser/lex.rs`](src/parser/lex.rs)): `references_operator`, `crosses_operator`, `decimal_value_text`, `string_value`, plus lexical BNF unit tests.
- **Action control nodes**: action definition bodies recognize `accept`, `decision`, `fork`, `join`, `send`, `terminate`, `while`, and `if` starters as control-node action usages.
- **CI**: workflow fetches the pinned SysML v2 release tree and runs `cargo test` with `SYSML_V2_RELEASE_DIR` so the BNF gate and default tests run against normative fixtures on every push.
- **Docs**: updated [`docs/SYSML_V2_COMPLIANCE_GAP.md`](docs/SYSML_V2_COMPLIANCE_GAP.md), [`docs/PARSER_TECHNICAL_DEBT.md`](docs/PARSER_TECHNICAL_DEBT.md), and validation README/snapshots for structured parsing regressions.

### Changed

- **Part and port definitions/usages**: brace bodies parse structured member AST with recovery (`PartDefBody`, `PortDefBody`, `PortBodyElement`) instead of swallowing inner grammar.
- **Action and state definitions**: definition-level bodies use structured member loops with `skip_statement_or_block` recovery (no `skip_until_brace_end` on promoted top-level defs guarded by `bnf_compliance`).
- **Requirement, case, view, and usage families**: migrated to shared `usage_header` / `feature_usage_header` where applicable (requirement/case/analysis/verification/action/state/view/rendering/viewpoint/use-case usages, concern usage, calc definition prefix).
- **Specialization targets**: subsetting and redefinition accept qualified names with dotted feature chains and comma-separated target lists.
- **Validation tests**: `parts_tree_1a`, `parts_interconnection_2a`, `function_based_behavior_3a`, and `functional_allocation_4a` refactored to snapshot-based checks aligned with structured AST shapes.

### Fixed

- **Port nested bodies**: `port` usages inside `port` brace bodies (e.g. left/right redefinitions) parse into `PortBodyElement::PortUsage` instead of a separate `BraceWithPorts` shape.
- **Library typing headers**: `defined by` and `typed by` accepted alongside `:` on usage headers; multiple `:>` / `:>>` / `subsets` / `redefines` clauses parse without spurious recovery on common stdlib patterns.
- **Part `ref` lines**: optional comments and formatting around `ref part` assignments tolerated in part usage bodies.

### Migration (Spec42 and similar hosts)

1. Bump the `sysml-v2-parser` dependency to `0.15.0` (or the matching git revision / path).
2. Replace `PortBody::BraceWithPorts` matches with `PortBody::Brace` and handle `PortBodyElement` (nested ports are `PortBodyElement::PortUsage`).
3. If you read attribute or generic definition brace bodies as opaque text, switch to iterating `AttributeBodyElement` / `DefinitionBodyElement` (or keep using span recovery `Error` / `Other` members for unsupported inner forms).
4. For usage typing and specialization, prefer `usage_header` semantics: `references` / `crosses` may appear in the same clause stream as subsets (stored via the shared specialization path where the AST has a single subsets slot).
5. Run `cargo test`, `cargo test --test bnf_compliance`, and `cargo test --test validation -- --include-ignored` with `SYSML_V2_RELEASE_DIR` pointing at the release BNF tree.

[0.15.0]: https://github.com/elan8/sysml-v2-parser/compare/v0.14.0...v0.15.0

## [0.14.0] - 2026-06-02

### Added

- **Qualified package identifiers**: package and namespace declarations now accept qualified names in the identification position (e.g. `package AstronomyReference::Domain { ... }`) and keep the full qualified path in the AST.
- **`ref part` assignment forms**: part usage bodies now parse `ref part` declarations with optional typing and optional value binding (e.g. `ref part centralBody = sun;`, `ref part orbitingBody : Body = earth;`) without recovery diagnostics.

### Fixed

- **Reference usage grammar coverage**: `ref part` declarations that omit explicit typing are no longer forced into a `:` parse path, aligning parser behavior with SysML v2 reference-usage notation.

### Migration (Spec42 and similar hosts)

1. Bump the `sysml-v2-parser` dependency to `0.14.0` (or the matching git revision / path).
2. If downstream code assumes `package`/`namespace` names are unqualified, update it to handle `::`-qualified identifiers in `Identification.name`.
3. Re-run parser and semantic smoke tests that cover `ref part` declarations with and without type annotations.

[0.14.0]: https://github.com/elan8/sysml-v2-parser/compare/v0.13.0...v0.14.0

## [0.13.0] - 2026-06-01

### Breaking

- **Definition subclassification on AST nodes**: many `*Def` types now include `specializes: Option<String>` and `specializes_span: Option<Span>` when a declaration uses `:>` / `specializes` or a library-style typed header before subclassification (e.g. `abstract connection name : Connection[0..*] :> linkObjects, parts`). Affected types include (among others) `ItemDef`, `IndividualDef`, `InterfaceDef`, `ConnectionDef`, `PortDef`, `RequirementDef`, `ConstraintDef`, `StateDef`, `ActionDef`, `FlowDef`, `AllocationDef`, `MetadataDef`, `OccurrenceDef`, `EnumDef`, and the case/view/use-case definition families. Any manual struct literals or exhaustive construction must set these fields (`None` when absent).

### Added

- **Shared definition prelude** ([`src/parser/definition_prefix.rs`](src/parser/definition_prefix.rs)): `parse_definition_prefix` with `DefinitionPrefixOptions` centralizes `abstract`, optional `private`, optional `#` annotation, keyword/`def`, and header-after-ident parsing for migrated definition parsers.
- **Shared opaque body terminator** ([`src/parser/body.rs`](src/parser/body.rs)): `semicolon_or_opaque_brace_body` for `;` or brace bodies whose inner content is skipped (`flow`, `allocation`, `metadata`, and related usages).
- **Header helper** ([`src/parser/specialization.rs`](src/parser/specialization.rs)): `parse_optional_definition_header_after_identification` handles direct `:>` / `specializes` and typed headers (`: Type[multiplicity] … :> bases`) after `identification`.
- **Docs**: [`docs/PARSER_TECHNICAL_DEBT.md`](docs/PARSER_TECHNICAL_DEBT.md) and [`docs/PARSER_DEBT_P1_PLAN.md`](docs/PARSER_DEBT_P1_PLAN.md) document parser duplication, P1 consolidation (complete), and follow-up P2/P3 work.

### Changed

- **Internal refactor (P1)**: eighteen `*_def` entry points (item, individual, interface, metadata, connection, constraint, port, requirement, state, occurrence, flow, allocation, case/analysis/verification, view/viewpoint/rendering, use case, enum, action) delegate their prelude to `parse_definition_prefix`. `part_def`, `calc_def`, usages, `alias_def`, and `dependency` remain on local preludes by design.
- **Numeric literals**: decimal and scientific-notation forms are parsed more consistently in expression paths.

### Fixed

- **Systems / full library gates**: declarations such as `abstract connection … : Type[…] :> …` and `private abstract constraint def …` map to dedicated definition nodes again (`ExtendedLibraryDecl` count stays at zero with `cargo test -- --include-ignored`).
- **Calc and constraint bodies**: `return` expressions in calculation definitions and constraint bodies parse without swallowing following members.
- **Definition prefix modifier order**: `private` is accepted before `abstract` (stdlib `private abstract constraint def`).

### Migration (Spec42 and similar hosts)

1. Bump the `sysml-v2-parser` dependency to `0.13.0` (or the matching git revision / path).
2. Update any manual `*Def` struct literals to include `specializes` and `specializes_span` (use `None` when not modeled).
3. When building semantics from definitions, read `specializes` / `specializes_span` for subclassification edges; typed library headers populate `specializes` from the `:>` clause after the skipped typing fragment.
4. Re-run `cargo test --test validation -- --include-ignored` after upgrading.

[0.13.0]: https://github.com/elan8/sysml-v2-parser/compare/v0.12.0...v0.13.0

## [0.12.0] - 2026-05-28

### Breaking

- **`AttributeUsage`**: added `typing: Option<String>` and `typing_span: Option<Span>` for the type after `:` or `:>` on attribute usages (e.g. `attribute totalMassKg : MassValue`). Any struct literals or manual construction of `AttributeUsage` must set these fields (use `None` when untyped).

### Fixed

- **Typed attribute usages in usage bodies**: `attribute` name followed by `:` or `:>` and a qualified type name now parses as `AttributeUsage` with `typing` populated, including inside `part` usage bodies. Previously the parser rejected this form in usage contexts (recovery / wrong classification). This matches OMG SysML v2 `AttributeUsage = UsagePrefix 'attribute' Usage`, where typing is part of the usage, not only of `attribute def`.
- **Attribute def vs usage disambiguation**: in definition bodies (`part def`, `port def`, `requirement def`), the parser tries `attribute def` before `attribute usage` so typed declaration members such as `attribute mass :> ISQ::mass` remain `AttributeDef`. Untyped value assignments (`attribute actualMass = measuredMass`), `redefines` / `:>>` forms, and prefix redefinitions (`attribute :>> propellantMass = …`) still parse as `AttributeUsage`. Package- and use-case-level attributes are unchanged (`attribute x = expr` stays `AttributeDef`). Fixes validation fixture `1a-Parts Tree.sysml` and similar library models.
- **`:>` vs `:>>` on attributes**: attribute typing no longer treats `:>>` as a `:>` prefix. Prefix-redefine usages (`attribute :>> currentTime : TimeInstantValue`) accept an optional `: Type` after the redefine target; a following `:>` is left for subsetting (e.g. `attribute :>> outlet :> electricGrid.outlets`). `attribute def` requires a declared name so bare `attribute :>> …` is not misclassified.

### Migration (Spec42 and similar hosts)

1. Bump the `sysml-v2-parser` dependency to `0.12.0` (or the matching git revision).
2. Update `AttributeUsage` struct literals to include `typing` and `typing_span`.
3. When building semantics from attribute usages, read `AttributeUsage::typing` for type edges in **usage** bodies (e.g. nested `part` usages).
4. In **definition** bodies, typed members without `def` (e.g. `attribute massActual: MassValue` in `requirement def`) continue to surface as `AttributeDef`; do not assume every typed `attribute` is an `AttributeUsage`.
5. Re-run `cargo test --test validation -- --include-ignored` after upgrading; the full validation and std-library gates should be green.

[0.12.0]: https://github.com/elan8/sysml-v2-parser/compare/v0.11.0...v0.12.0

## [0.11.0] - 2026-05-28

### Breaking

- **`UseCaseDefBodyElement`**: added new variant `AttributeDef(Node<AttributeDef>)` so that `attribute` definitions inside a `use case def` body are surfaced in the AST. Any exhaustive `match` on `UseCaseDefBodyElement` must add an arm for `AttributeDef`.

### Fixed

- **Transition names vs transition keywords**: optional transition names such as `docked` are no longer dropped when the name shares a prefix with `first`, `if`, `do`, or `then`. The parser now uses whole-keyword detection (`starts_with_keyword`) so `transition docked first docking then charging;` parses correctly.

### Migration (Spec42 and similar hosts)

1. Bump the `sysml-v2-parser` dependency to `0.11.0` (or the matching git revision).
2. If you exhaustively match on `UseCaseDefBodyElement`, add an arm for the new `AttributeDef` variant (carry-through is usually identical to the existing `AttributeDef` arms on `PartDefBodyElement` or `RequirementDefBodyElement`).

[0.11.0]: https://github.com/elan8/sysml-v2-parser/compare/v0.10.0...v0.11.0

## [0.10.0] - 2026-05-13

### Breaking

- **`PartDefBodyElement`**: added new variant `InterfaceDef(Node<InterfaceDef>)` so that nested `interface def` declarations inside a `part def` body are surfaced in the AST. Any exhaustive `match` on `PartDefBodyElement` must add an arm for `InterfaceDef`.
- **`parse_root` strict mode**: a stray trailing `}` after a well-formed root namespace is now reported as `unexpected_closing_brace` instead of being silently accepted. Inputs that previously parsed under `parse_root` but contained extra closing braces will now return an error (these inputs already produced diagnostics from `parse_with_diagnostics`).

### Added

- **Nested `interface def` in part definitions**: `part def` bodies now accept nested `interface def` (and continue to accept `interface` usages), matching the OMG SysML v2 Part 1 textual grammar which lists `InterfaceDefinition` under `DefinitionElement`. New fixtures cover the nested form and assert no recovery diagnostics.
- **Diagnostic code `invalid_bare_identifier_in_action_body` / `invalid_bare_identifier_in_state_body`**: bare identifiers in action and state bodies (e.g. `action a { batCap; maxBatCap; }`) now produce a targeted message naming valid forms (`perform`, `bind`, `in`/`out`, `entry`, `transition`, `then`, …) instead of the generic `unexpected_keyword_in_scope`.
- **Diagnostic code `recovery_cascade_suppressed`**: after three consecutive `missing_semicolon` or `recovered_*` diagnostics in the same body region, a single warning-severity summary replaces the remaining cascade entries, pointing back to the first error to fix.
- **Diagnostic code `recovered_root_body`**: when a root-level `package` / `library` / `standard package` / `namespace` body fails to parse, the recovery path emits one root-scoped error and skips to the next root element, preventing cascades across unrelated definitions in the same file.
- **Docs**: new `docs/CORPUS_MBSE_VACUUM_PARSER_SPEC42_FEEDBACK.md` capturing findings from running the parser/Spec42 stack against the public MBSE vacuum-cleaner robot example, plus a documentation index in `README.md`.

### Fixed

- **`interface` usage with no whitespace before `:`**: `interface : Foo;` (and similar forms without a space between the keyword and the colon) is now accepted.
- **`comment` annotation prefixes**: `comment` annotations tolerate arbitrary tokens between the optional name/about clauses and the opening `/* … */` comment body, matching real-world inputs that include extra metadata before the comment.
- **Part / state body recovery**: classification codes `invalid_bare_identifier_in_action_body`, `invalid_bare_identifier_in_state_body`, `unexpected_keyword_in_scope`, `missing_semicolon`, and `missing_body_or_semicolon` now produce `Other` placeholder elements in `PartDefBody` / `StateDefBody` so downstream tooling can see the skipped span.

### Reliability

- Cascade suppression and the root-body recovery error together significantly reduce diagnostic volume on large real-world corpora where a single structural error previously fanned out into hundreds of follow-up `missing_semicolon` / `recovered_*` entries.

### Migration (Spec42 and similar hosts)

1. Bump the `sysml-v2-parser` dependency to `0.10.0` (or the matching git revision).
2. If you exhaustively match on `PartDefBodyElement`, add an arm for the new `InterfaceDef` variant (carry-through is usually identical to the existing `InterfaceUsage` arm).
3. Diagnostic consumers can opt to treat `recovery_cascade_suppressed` as informational (it carries `severity: Warning`) and to display `recovered_root_body` as the primary error for affected root scopes.

[0.10.0]: https://github.com/elan8/sysml-v2-parser/compare/v0.9.0...v0.10.0

## [0.9.0] - 2026-05-04

### Breaking

- **`AttributeDef`**: added optional field `value: Option<Node<Expression>>` for default / value parts after `=`, `:=`, or `default =` on attribute definitions (e.g. `attribute n: Integer = 0;`). Update any exhaustive matches or struct literals that construct `AttributeDef`.
- **Expression `Span` for parenthesized grouping**: a single expression in parentheses `( expr )` now uses a node span covering the full `(` … `)` in the source (not only the inner expression). Tools that slice source by `Span` (e.g. joining `require constraint` text) may see different byte ranges than in 0.8.x for the same logical tree.
- **Numeric literal parsing**: `literal_only` tries `literal_real` before `literal_integer`, so decimals such as `0.9` parse as reals instead of integer `0` with a stray `.9`. Rare integer-vs-real edge cases in malformed or unusual inputs may produce a different AST than before.

### Fixed

- **Quantity literals**: bracket units such as `[m/s]` or library-style names with `::` inside `[` … `]` parse more reliably into `LiteralWithUnit`.
- **Constraint and calc brace bodies**: optional terminating `;` after each body item is accepted, so chained expressions split with `;` (e.g. `(a <= b); and (c <= d);`) map to multiple `Expression` elements instead of falling through to `Other`.
- **Recovery**: `inout` is included in constraint/calc body recovery keyword lists alongside `in` / `out`.

### Reliability

- Slightly longer preview text for `Other` placeholders in constraint/calc recovery paths (diagnostics).

### Migration (Spec42 and similar hosts)

1. Bump the `sysml-v2-parser` dependency to `0.9.0` (or the matching git revision).
2. Add `value: None` (or the parsed value) wherever you construct `AttributeDef` manually; re-run tests that assert on expression source spans inside parentheses or on joined constraint text.

**Local smoke (optional):** In a Spec42 checkout, add to `.cargo/config.toml` a `[patch."https://github.com/elan8/sysml-v2-parser"]` entry with `sysml-v2-parser = { path = "../sysml-v2-parser" }`, then run `cargo update -p sysml-v2-parser` and `cargo check -p kernel`. Remove the patch afterward unless you intend to keep developing against a local parser build.

[0.9.0]: https://github.com/elan8/sysml-v2-parser/compare/v0.8.0...v0.9.0

[Unreleased]: https://github.com/elan8/sysml-v2-parser/compare/v0.58.0...HEAD
[0.58.0]: https://github.com/elan8/sysml-v2-parser/compare/v0.57.0...v0.58.0

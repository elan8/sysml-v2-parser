# SysML v2 parser status and remaining limits

Current for the **unreleased** `2026-05` pin baseline, an AST schema above 305, see `PARSE_AST_VERSION` (v0.62.0 shipped the
`2026-04` pin with AST schema 305). Use [CONFORMANCE.md](CONFORMANCE.md) for the
precise claim layers and [the migration guide](MIGRATION_0_62.md) for consumer changes.

## Verified baseline

The pinned target is the OMG `2026-05` release, identified by the release, production counts and
grammar hash in [conformance-target](conformance-target). The BNF map classifies all 641 textual
productions as implemented. The strict library gates cover 21 Systems Library files and 94
standard-library files, requiring zero unexpected diagnostics and unstructured nodes outside the
two exact pinned library recovery controls described in [CONFORMANCE.md](CONFORMANCE.md). All 56 pinned
validation models round-trip; 88 of 95 broader examples are tracked round-trip passes.

These are explicit corpus and coverage-map results. They do not establish acceptance of every
legal program or semantic conformance. The [differential oracle](PARSER-ORACLE.md) adds evidence
from an independent parser and an invalid-model corpus; its disagreements require grammar review.
On the pinned release corpus the two parsers agree on all 403 files.

## Known gaps at the 2026-05 pin

The coverage map classifies every production as implemented, but the parser does not handle
these forms correctly. Each entry says whether it rejects a legal form, accepts an illegal one,
or accepts a legal one and loses or misrepresents part of it.

Changed at this pin (the 2026-05 grammar introduced or redefined the production):

- **Qualified or feature-chain target after `->`** (KerML `FunctionOperationExpression`,
  `InstantiatedTypeMember`): `xs->Pkg::f()` and `xs->a.b()` parse **without a diagnostic** as
  member access and format as `xs.Pkg::f::f()` and `xs.a.b()`, which is a different program. Do
  not format documents that use these forms. A simple-name target such as `xs->f()` is
  unaffected. The target production is defined only at 2026-05 (2026-04 referenced the undefined
  `InvocationTypeMember`), but the misparse predates the pin: it is unchanged since 2026-04.
- **Visibility on enumeration-body annotations** (SysML `AnnotatingMember`):
  `enum def E { private doc /* x */ }` reports a recovered enumeration-body element.
  Unprefixed annotations are unaffected.
- **Filter package over a namespace import** (SysML `FilterPackage`, `FilterPackageImport`):
  `private import Q::*[@M];` and `private import Q::*[@M][@N];` report a recovered package-body
  element. `Q[@M]` and `Q::**[@M]` are unaffected.
- **Reserved metadata segment diagnostic** (SysML `PrefixMetadataMember`, `QualifiedName`): an
  unquoted reserved segment in a `#` metadata head, now including `new` (`#new`, `#Q::new`), is
  rejected by strict parsing, but the editor parser reports it with the warning-level
  `unsupported_annotation_syntax` code (category `unsupportedgrammarform`), which describes
  invalid input as an unsupported legal form. The recovery classifier inspects only the first
  character after the sigil, so the same misclassification predates the pin for every other
  reserved segment (for example `#Q::part`). The quoted spellings `#'new'` and `#Q::'new'` are
  valid.

These limits predate the 2026-05 pin and are unchanged by it:

- **Reserved keywords as qualified-name segments on permissive reference paths** (KerML and SysML
  `QualifiedName`): imports and typing targets accept unquoted reserved segments without a
  diagnostic (`private import Q::part;`, `part p : Q::part;`). At this pin this also covers
  SysML `new` (`private import Q::new;`), which became invalid there only now.
- **`PayloadFeature` leading multiplicity** (KerML `PayloadFeature`, SysML `PayloadFeature`): the
  `OwnedMultiplicity OwnedFeatureTyping` alternative is not implemented, so the legal
  `flow f of [2] T from a.x to b.y;` is rejected in both languages. The illegal `of [2]` without
  a typing is rejected for the same reason, not because the 2026-05 typing requirement is
  enforced. The typing-first form `of T [2]` is accepted.
- **Untyped actor in a requirement body** (SysML `ActorMember`): `actor a;` in a requirement
  definition, requirement usage or framed concern reports a recovered requirement-body element.
  A typed `actor a : T;` is accepted.
- **Framed concern reference** (SysML `FramedConcernUsage`, first alternative): the target of
  `frame f;` and `frame g { ... }` is recorded as a declared name, not as a reference. The same
  form also accepts a value part (`frame g = true;`) that the alternative does not allow.
- **Framed concern clause loss** (SysML `FramedConcernUsage`, `FeatureSpecializationPart`,
  `ConstraintUsageDeclaration`): a framed concern keeps only its typing, multiplicity, subsetting,
  redefinition and value part. The parser accepts, without a diagnostic, and then discards
  multiplicity modifiers (`frame concern e : C[1] ordered;`), `references` and `crosses` clauses
  (`frame concern e : C references x;`), and a value attached to a subsetting
  (`frame concern e :> a = 1;`). Formatting such a frame writes a different program. **Do not
  format documents whose framed concerns use these clauses.**
- **Framed concern with an extension keyword** (SysML `FramedConcernUsage`, second alternative):
  `frame #M c;` reports a recovered requirement-body element.
- **`istype`, `hastype`, `as` and `meta` grouping and chaining** (KerML `ClassificationExpression`,
  `MetaclassificationExpression`, operator precedence note 2): these four operators are still
  parsed as primary postfixes. They bind tighter than unary and binary operators, so
  `a + b istype T` parses **without a diagnostic** as `a + (b istype T)` and `not x as T` as
  `not (x as T)`, and they chain (`x istype A istype B`, `x as A.b` read as `(x as A).b`,
  `x istype A[0]`). Their type references also accept unquoted reserved words
  (`x hastype part`). A classification test `@` or `@@` directly after an unparenthesized one of
  these (`x istype A @ B`, `not x istype A @ B`, `a + x istype A @ B`) is refused with a diagnostic,
  while `(x istype A) @ B` parses typed.
- **Bitwise `|` and `&` precedence** (KerML `BinaryOperator`, operator precedence note 2, Table 6):
  both are parsed at the additive level, the same tier as `+` and `-`. They therefore bind tighter
  than range, the relational, classification and equality operators, and `and`/`xor`/`or` (Table 6
  ranks `&` with `and` and `|` with `or`, below equality). `a | b and c` and `a | b == c` group as
  `(a | b) and c` and `(a | b) == c`, `a | b + c` as `(a | b) + c`, and `a & b < c` as `(a & b) < c`,
  where Table 6 gives `a | (b and c)`, `a | (b == c)`, `a | (b + c)` and `a & (b < c)`. Any tighter
  operator after `|`/`&` (`+`, `<`, `..`) can also regroup a test: `x @ A | n1 + 1` groups as
  `((x @ A) | n1) + 1`, `x @ A | n1 < 3` as `((x @ A) | n1) < 3`, and `n1 < m | @A` as
  `n1 < (m | @A)`, while `x @ A | n1` is accepted as `(x @ A) | n1` because a test may be followed
  by `|`. A classification test whose operand would contain a `|` or `&` that no equality, logical,
  `implies` or `??` operator has sealed is refused with a diagnostic (`recovered_part_def_body_element`
  in a part def body), although the grammar accepts these forms: `a | b @ T`, `a | b + c @ T`,
  `a | b < c @ T`, `a & b <= c @ T`, `a & b @ T`, `a & b @@ Tag`, `a & b .. c @ T` and
  `x @ A | y @ B` (KerML groups these as `a | (b @ T)`, `a | ((b + c) @ T)`, `a | ((b < c) @ T)`,
  `a & ((b <= c) @ T)`, `a & (b @ T)`, `a & (b @@ Tag)`, `a & ((b .. c) @ T)` and
  `(x @ A) | (y @ B)`). The parenthesized forms `(a | b) @ T`, `(a | b) < c @ T` and `a | (b @ T)`
  parse typed. A test directly after a bitwise operator that a looser operator has sealed
  (`a | b == c @ T`) groups as `(a | b) == (c @ T)`, the equality gap above
  (KerML: `a | (b == (c @ T))`).
- **`and` and `or` FORMAT** (pre-existing, not changed by the 2026-05 pin): the formatter writes `and` and
  `or` as `&&` and `||` (`BinaryOperator::as_str`), which the pinned grammar does not contain
  (`ConditionalBinaryOperator` is `'??' | 'or' | 'and' | 'implies'`). The parser accepts both spellings
  as aliases, so AST round trips pass while the formatted text is not grammar-valid. **Do not format
  documents that use `and` or `or`.**
- **`meta` operand** (KerML `MetaclassificationExpression`, `MetadataArgumentMember`):
  `x.y meta M` and `(a + b) meta M` are accepted without a diagnostic. The pinned operand is a
  bare `QualifiedName`, as it already is for `@@`.
- **Spaced global qualifier** (KerML `QualifiedName`, `'$' '::'`): `$ ::Pkg::T`, with trivia
  between `$` and `::`, is rejected in every reference position, including `x @ $ ::Pkg::T` and
  `x @@ $ ::Pkg::M`. The compact `$::Pkg::T` is accepted.

Compatibility effect of the pin: SysML `new` is now a reserved keyword. An unquoted `new`
declaration or short name reports `reserved_declaration_name`. A `#` metadata head with an
unquoted `new` segment (`#new`, `#Q::new`) no longer forms a metadata prefix and is rejected by
strict parsing; the editor diagnostic for it is currently misclassified (see above). The quoted
spellings `'new'`, `#'new'` and `#Q::'new'` stay valid.

## What changed in v0.58.0

Permissive declaration and body-member fallbacks have been removed. The old `ExtendedLibraryDecl`,
`FeatureDecl`, `ClassifierDecl`, `KermlSemanticDecl` and `KermlFeatureDecl` variants no longer exist.
A failed declaration is retained as malformed recovery, rather than accepted because its first
keyword was recognized. Supported KerML forms now use typed declarations.

Extended definitions and named usages reach their legal body owners. Action and calculation
bodies retain case-family usages and nested definitions; case/use-case/state bodies retain typed
variant membership. State entry/do/exit declarations and values keep their complete syntax, and
subactions use the action-body grammar. Migrated typing fields preserve every authored target.
Short names and anonymous identification use their grammar-owned slots. Reserved-name validation
uses the selected SysML or KerML vocabulary.

## Remaining work

- **Reference/cross subsetting cardinality:** repeated `references` or `crosses` clauses are kept
  as separate relationships. The metamodel allows a feature at most one of each; the parser
  leaves that check to semantic validation.
- **Dependency prefix metadata ownership:** in `#Tag dependency d from A to B;`, the grammar
  (`Dependency = PrefixMetadataAnnotation* 'dependency' ...`) makes `#Tag` owned by the
  dependency, but the parser keeps it as a sibling prefix metadata member before the `Dependency`
  node, in every body that accepts it.
- **Language selector after deserialization:** the SysML/KerML selector also gates grammar, for
  example SysML relationship bodies reject the KerML-only `feature` member. Document validation
  does not re-check those gates, so a serialized KerML `dependency A to B { feature e; }` whose
  `name_language` is changed to `sysml` deserializes and emits syntax that SysML parsing rejects.
- **Grammar combinations and field retention:** a coverage-map classification does not guarantee
  every nesting, prefix and specialization combination. New findings need source-based regression
  snapshots and fixes in the owning production.
- **Shared grammar components:** definition/usage/specialization ownership remains distributed
  across construct-specific ASTs. Continue justified, family-sized vertical migrations; do not
  replace them with a universal node or compatibility mirrors.
- **Formatting breadth:** the ten broader example gaps and future corpus findings still need
  triage. Keep strict parse, opacity, emission, reparse and AST-fidelity failures distinct.
- **Recovery quality:** malformed and incomplete editor input still needs precise local spans,
  stable diagnostic codes and evidence that later siblings survive. See [ERROR_RECOVERY.md](ERROR_RECOVERY.md).
- **Semantic rules:** name resolution, typing, cross-reference validity, well-formedness and
  derived/implicit abstract syntax remain outside this parser's conformance claim.

Use [GitHub issues](https://github.com/elan8/sysml-v2-parser/issues) for live open/closed status.
The [roadmap](PARSER_BACKLOG_ROADMAP.md) and [technical-debt notes](PARSER_TECHNICAL_DEBT.md)
also contain dated design history; they must not override the current grammar pin or CI evidence.

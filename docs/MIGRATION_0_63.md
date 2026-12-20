# Migrating to v0.63.0

This guide covers upgrading from v0.62.0. The crate version is `0.63.0`, the minimum Rust version
stays **1.88**, and `PARSE_AST_VERSION` moves from **305 to 310**. Schemas 306 to 309 were
intermediate development versions; 310 is the released schema to target. The grammar pin moves
from the SysML v2 `2026-04` release to `2026-05`. Reparse source documents to rebuild caches.
Serialized v0.62.0 envelopes are rejected rather than upgraded by deserialization.

## Model changes

| Text | v0.63.0 behavior |
| --- | --- |
| `part new : A;`, `attribute new;`, `<new> x;` in SysML | Reports a reserved-name diagnostic: `new` is a SysML keyword at the `2026-05` pin. `'new'` and `new A()` are unchanged, and `new` is still a valid KerML name |
| `#new part p;`, `#Q::new part p;` | No longer form a metadata prefix; the member is recovered. `#'new'` is valid |
| `x @ T`, `x @@ M` | Parse as classification and metaclassification tests with KerML precedence |
| `[@part]`, `@Pkg::part`, `@A.b`, `@A()`, `Pkg::part @ A`, `n1 + @A`, `not @T` | Recovered as malformed, as in the OMG Pilot. Quote the name or parenthesize: `[@'part']`, `not (@T)`, `(@A).b` |
| `decide <'d1'> d1;`, `fork f [*];`, `join j :> k;` | Parse; a control node declares a full usage declaration |
| `decide A::d;` | Recovered: a control node declares a name, not a qualified name |
| `dependency from A to B;` in a part usage, use case, state, port, connection and many other bodies | Parses as a typed `Dependency` member |
| `dependency from to B;` | A client or supplier is never an unquoted reserved word |
| `feature x;` in a SysML dependency or other relationship body | Rejected; only KerML relationship bodies own feature members |
| `requirement r : R;`, `concern c : C;` in `occurrence def` and `item def` bodies | Parse as typed members |
| `satisfy r.braking by v;` in an `item def` body | Parses as a typed member |

## Consumer changes

### Classification tests

`Expression::Classification { metaclass }` is removed. An operand-less `@M` is now
`Expression::TypeCheck { kind: TypeCheckKind::At, operand: None, type_name }`, the same node an
infix `x @ T` produces with `operand: Some(..)`. `TypeCheckKind` gains `At`, and `Expression`
gains `MetaClassification { operand, metaclass }` for `x @@ M`.

```rust
// v0.62.0
Expression::Classification { metaclass } => { /* filter metadata test */ }
// v0.63.0
Expression::TypeCheck { kind: TypeCheckKind::At, operand: None, type_name } => { /* same */ }
Expression::MetaClassification { operand, metaclass } => { /* new */ }
```

`Expression::is_classification()` now matches every `@` form, with or without an operand, and
`is_type_check()` also matches them. Test `is_classification()` first when the two must be routed
differently, or match on `operand`.

### Control nodes

`MergeStmt`, `DecisionStmt`, `JoinStmt` and `ForkStmt` replace
`declaration: ControlNodeDeclaration` with `declaration: Option<Node<UsageDeclaration>>`, and
`ControlNodeDeclaration` is removed. `None` is a node with no declaration (`merge;`). Read the
name from `declaration.value.identification`, and the multiplicity, typing and specializations
from the same `UsageDeclaration` that action nodes already use.

```rust
// v0.62.0
match &stmt.declaration {
    ControlNodeDeclaration::Anonymous => None,
    ControlNodeDeclaration::Named(expr) => name_of(expr),
}
// v0.63.0
stmt.declaration.as_ref().and_then(|d| d.value.identification.name)
```

A control node's name is a declaration label and no longer allocates a reference-arena entry, so
reference indices after it shift.

### New body-element variants

These enums gain a `Dependency(Node<Dependency>)` variant; exhaustive matches must handle it:
`UseCaseDefBodyElement`, `PartUsageBodyElement`, `AttributeBodyElement`, `PortDefBodyElement`,
`PortBodyElement`, `InterfaceDefBodyElement`, `InterfaceUsageBodyElement`,
`ConnectionDefBodyElement`, `OccurrenceBodyElement`, `StateDefBodyElement`,
`ConstraintDefBodyElement`, `CalcDefBodyElement`, `RenderingDefBodyElement` and
`RenderingUsageBodyElement`.

`OccurrenceBodyElement` also gains `RequirementUsage` and `ConcernUsage`, and
`AttributeBodyElement` gains `RequirementUsage`, `ConcernUsage` and `Satisfy`. A consumer that
lowers a `part def` body already handles all of these members and can reuse that code.

### Reserved word and grammar pin

`SupportedGrammar::release_tag` is `2026-05`, and the reserved-keyword table for SysML gains `new`.
A consumer that keeps its own keyword list, or tests the size of the table, must add it
(128 to 129 keywords).

### Semantic projection

The S-expression projection (`semantic_format`) changes shape in a few places: dependency
identification and framed concern multiplicity, subsets, redefines and value are shown, more
member bodies are projected, and a stray closing parenthesis is gone from the flow,
collection-operator-body and guarded-succession projections. Consumers that parse the output,
or keep snapshots of it, must regenerate them.

## Reparsing

`PARSE_AST_VERSION` is checked on deserialization, so a cache written by v0.62.0 fails to load
rather than yielding a stale tree. Reparse from source. The same source can produce a different
result at the `2026-05` pin (an unquoted SysML `new` name, `not @T`), so do not relabel old
envelopes.

## v0.63.1

`PARSE_AST_VERSION` is **311**. A state usage without a name whose specialization stands in for it
(`state :>> logic { … }`, `state redefines logic`, `state :> logic;`) now parses to a `StateUsage`
with `name: None` and the specialization in `redefines`, `subsets` or `references`; v0.63.0
recovered it as a malformed member. No type changed. Reparse cached documents, and read
`StateUsage::name` as optional where it was assumed present.

# Migrating to v0.62.0

This guide covers upgrading from v0.61.0. The crate version is `0.62.0`, the minimum Rust version
stays **1.88**, and `PARSE_AST_VERSION` moves from **295 to 305**. Schemas 296 to 304 were
intermediate development versions; 305 is the released schema to target. Reparse source
documents to rebuild caches. Serialized v0.61.0 envelopes are rejected rather than upgraded by
deserialization.

## Model changes

| Text | v0.62.0 behavior |
| --- | --- |
| `references a, b` or `crosses c, d` | Reports a syntax error; each clause names one target, as the grammar requires |
| `x ::> a references b;` (two reference-subsetting clauses) | Retains two separate relationships instead of merging them into one |
| `connect (a, b, c);` as a standalone member | Parses, keeps its occurrence prefix and visibility, and round-trips |
| `connect (a, b);` | Keeps the parenthesized form; it is no longer rewritten to `a to b` |
| `end e references r :> s;` on a connection end | Keeps the ordinary subsetting next to the reference subsetting |
| `private fork f;` and visibility on `join`, `merge`, `decide` | Retains the visibility on the control node |
| Items, connections, views and other structure usages in state bodies | Parse as typed members |
| Packages and library packages in action, occurrence, state, requirement and part usage bodies | Parse as typed members |
| KerML `feature subsets f …` and name-less `redefines` followed by typing, multiplicity or further specializations | Parse as typed features in type bodies |
| KerML binary, n-ary and prefixed connectors, typed bindings and successions with body-owned ends | Parse with their declared end names and authored operator spelling |
| Parts, items, keyword-less redefinitions, shared definitions and usages, variants, imports and source successions in views | Parse as typed view body members |
| Typed aliases and KerML relationship bodies | Semantic projections show their comments and textual representations |

Repeated reference or cross subsettings are syntactically valid, but the metamodel allows a
feature at most one of each. The parser keeps both so that semantic validation can report this;
it does not report it itself.

## Consumer changes

### Reference and cross subsetting

Every `references` and `crosses` field changes from `Option<Node<SubsettingRelationship>>` (or
`Option<Box<…>>`) to `Vec<Node<SingleTargetSubsetting>>`, one entry per authored clause, in source
order. `SingleTargetSubsetting` has one `target` and the authored `spelling`; the field or
specialization variant that owns it gives the relationship kind. The KerML
`FeatureSpecialization::ReferenceSubsetting` and `CrossSubsetting` variants carry the same node.
`SubsettingRelationship` remains for `subsets` and `redefines`, which can list several targets.

```rust
// v0.61.0
if let Some(rel) = &usage.references { /* rel.value.targets */ }
// v0.62.0
for rel in &usage.references { /* rel.value.target */ }
```

### Connector ends

`ConnectionUsageMember` replaces `connect_from`, `connect_to` and `connect_extra_ends` with
`connector: Option<ConnectorPart>`. `ConnectStmt` and `Connect` replace `from`, `to` and
`extra_ends` with `connector: ConnectorPart`, and add `prefix` and `membership`. `ConnectorPart`
is either `Binary { from, to }` or `Nary { first, second, remaining }`. A two-end parenthesized
list is `Nary`.

`EndDecl` gains `subsets` for an ordinary subsetting beside a reference subsetting.

### KerML connectors and successions

`KermlConnectorMember` replaces `name`, `from` and `to` with `identification`, `prefix`,
`member_span`, `conjugates`, `relationship_parts` and `form: KermlConnectorForm` (`Feature`,
`Binary` or `Nary`). `KermlConnectorEnd` replaces `references` with `declared_name`, so an end
name is no longer read as a reference target.
Successions keep an optional `KermlSuccessionEnds` pair; when it is absent, the type body owns the
ends.

### New variants and fields

| AST type | Change |
| --- | --- |
| `ForkStmt`, `JoinStmt`, `MergeStmt`, `DecisionStmt` | Add `membership` |
| `ActionDefBodyElement` | Adds `ConstraintUsage` |
| `VerifyRequirementMember` (reference form) | Adds an authored `body` |
| State, action, occurrence, requirement and part usage body enums | Add `Package` and `LibraryPackage`; state bodies add structure usage variants |
| View definition and view usage body enums | Add part, item, redefinition, shared definition and usage, variant, import and source succession variants |

Update struct literals and exhaustive matches. The visitor, emitter and semantic snapshot
projection handle every new field and variant; consumers with their own projections must handle
them too. Keep reference IDs with their owning `ParsedDocument`.

## Conformance

The parser and the independent reference parser now agree on all 403 files of the pinned
release corpus, so `tests/parser_oracle_release.tsv` holds no exceptions. 88 of the 95 broader
examples are tracked round trips, up from 85.

The OMG grammar pin is unchanged. See [CONFORMANCE.md](CONFORMANCE.md) for corpus limits and the
two pinned library recovery exceptions. Successful parsing does not establish semantic validity.

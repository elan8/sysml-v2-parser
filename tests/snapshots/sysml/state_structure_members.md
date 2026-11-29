# META
~~~sexpr
(snapshot (type semantic) (description "State definitions and state usages admit StructureUsageMember, retaining visibility, occurrence kind, endpoint pairs, and nested bodies. SysML v2 clauses 8.2.2.5, 8.2.2.17 and 8.2.2.18."))
~~~
# SOURCE
~~~sysml
package StateStructure {
    state def Machine {
        private ref item counter : Counter;
        protected occurrence checkpoint : Checkpoint;
        connection link connect a to b;
        interface bus;
        allocation assignChannels allocate a to b;
        flow transport of Data from a to b;
        public view overview;
        rendering depiction;
    }
    state machine {
        item sample;
        event occurrence ready;
        protected connection link;
        private interface bus;
        allocation channelMap;
        message notice of Notice from a to b;
        view statusView;
        rendering statusRendering;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "state_structure_members.md"
    (diagnostics
      (diagnostic (code "recovered_state_body_element") (severity error) (category parseerror) (span (offset 486) (line 16) (column 9) (len 31)) (message "unexpected token in state body"))
    )
  )
)
~~~
# FORMAT
~~~sexpr
(stable-idempotent)
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 84) (line 3) (column 36) (len 7)) (segments (segment 0 (token "Counter") (name "Counter") (separator none) (span (offset 84) (line 3) (column 36) (len 7)))))
    (reference r1 (scope relative) (span (offset 179) (line 5) (column 33) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 179) (line 5) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 184) (line 5) (column 38) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 184) (line 5) (column 38) (len 1)))))
    (reference r3 (scope relative) (span (offset 253) (line 7) (column 44) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 253) (line 7) (column 44) (len 1)))))
    (reference r4 (scope relative) (span (offset 258) (line 7) (column 49) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 258) (line 7) (column 49) (len 1)))))
    (reference r5 (scope relative) (span (offset 287) (line 8) (column 27) (len 4)) (segments (segment 0 (token "Data") (name "Data") (separator none) (span (offset 287) (line 8) (column 27) (len 4)))))
    (reference r6 (scope relative) (span (offset 297) (line 8) (column 37) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 297) (line 8) (column 37) (len 1)))))
    (reference r7 (scope relative) (span (offset 302) (line 8) (column 42) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 302) (line 8) (column 42) (len 1)))))
    (reference r8 (scope relative) (span (offset 566) (line 18) (column 27) (len 6)) (segments (segment 0 (token "Notice") (name "Notice") (separator none) (span (offset 566) (line 18) (column 27) (len 6)))))
    (reference r9 (scope relative) (span (offset 578) (line 18) (column 39) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 578) (line 18) (column 39) (len 1)))))
    (reference r10 (scope relative) (span (offset 583) (line 18) (column 44) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 583) (line 18) (column 44) (len 1)))))
  )
  (root (package (visibility none) (name "StateStructure") (body brace (state-def (name "Machine") (modifiers) (body brace (item-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference true) (individual false) (portion none) (extensions)) (declaration "counter") (short-name none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body semicolon)) (occurrence (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration "checkpoint") (short-name none) (target none) (body semicolon)) (connection-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "link") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (connect (binary (from (expression (span (offset 179) (line 5) (column 33) (len 1)) (ref r1))) (to (expression (span (offset 184) (line 5) (column 38) (len 1)) (ref r2))))) (body semicolon)) (interface-usage (form declaration) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "bus") (short-name none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (part none) (body semicolon)) (allocation-usage (name "assignChannels") (short-name none) (typing none) (ends (connector-end (multiplicity none) (target (ref r3)) (references none)) (connector-end (multiplicity none) (target (ref r4)) (references none))) (body semicolon)) (flow-usage (kind flow) (visibility none) (declaration (declared (name "transport") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (value none) (payloads (payload (of (span (offset 284) (line 8) (column 24) (len 2))) (feature (name none) (type (ref r5)) (conjugated false) (multiplicity none)))) (endpoints (from (connector-end (multiplicity none) (target (ref r6)) (references none))) (to (connector-end (multiplicity none) (target (ref r7)) (references none)))))) (body (body semicolon))) (view (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "overview") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (references none) (crosses none) (redefines none) (value none) (body semicolon)) (rendering-usage (abstract false) (name "depiction") (short-name none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body semicolon)))) (state-usage (name "machine") (short-name none) (prefix (direction none) (derived false) (abstract false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (item-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration "sample") (short-name none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body semicolon)) (occurrence (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (event true) (declaration "ready") (short-name none) (target none) (body semicolon)) (connection-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "link") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (connect) (body semicolon)) (malformed (code "recovered_state_body_element") (found "private interface bus;") (span (offset 486) (line 16) (column 9) (len 31))) (allocation-usage (name "channelMap") (short-name none) (typing none) (ends) (body semicolon)) (flow-usage (kind message) (visibility none) (declaration (declared (name "notice") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (value none) (payloads (payload (of (span (offset 563) (line 18) (column 24) (len 2))) (feature (name none) (type (ref r8)) (conjugated false) (multiplicity none)))) (endpoints (from (connector-end (multiplicity none) (target (ref r9)) (references none))) (to (connector-end (multiplicity none) (target (ref r10)) (references none)))))) (body (body semicolon))) (view (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "statusView") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (references none) (crosses none) (redefines none) (value none) (body semicolon)) (rendering-usage (abstract false) (name "statusRendering") (short-name none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body semicolon)))))))
)
~~~

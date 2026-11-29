# META
~~~sexpr
(snapshot (type recovery) (description "Malformed state structure usage members recover before valid visibility-prefixed siblings in state definitions and usages. SysML v2 clauses 8.2.2.17 and 8.2.2.18."))
~~~
# SOURCE
~~~sysml
package BrokenStateStructure {
    state def Machine {
        private item missing : ;
        protected connection later;
    }
    state machine {
        private occurrence incomplete : ;
        protected item later;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "state_structure_members_recovery.md"
    (diagnostics
      (diagnostic (code "recovered_state_body_element") (severity error) (category parseerror) (span (offset 63) (line 3) (column 9) (len 33)) (message "unexpected token in state body"))
      (diagnostic (code "recovery_cascade_suppressed") (severity warning) (category parseerror) (span (offset 63) (line 3) (column 9) (len 33)) (message "suppressed 1 cascading recovered diagnostic after earlier recovery errors"))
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
  )
  (root (package (visibility none) (name "BrokenStateStructure") (body brace (state-def (name "Machine") (modifiers) (body brace (malformed (code "recovered_state_body_element") (found "private item missing : ;") (span (offset 63) (line 3) (column 9) (len 33))) (connection-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "later") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (connect) (body semicolon)))) (state-usage (name "machine") (short-name none) (prefix (direction none) (derived false) (abstract false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (malformed (code "recovered_state_body_element") (found "private occurrence incomplete : ;") (span (offset 158) (line 7) (column 9) (len 42))) (item-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration "later") (short-name none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body semicolon)))))))
)
~~~

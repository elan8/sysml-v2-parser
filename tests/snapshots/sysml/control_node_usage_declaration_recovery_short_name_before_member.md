# META
~~~sexpr
(snapshot (type malformed) (description "A short-name-only control node missing its body must not swallow a following reserved member starter on the next line as its long name; the malformed decision is recovered and the following anonymous fork stays typed, while a quoted reserved name after a short name stays valid."))
~~~
# SOURCE
~~~sysml
package ControlNodeRecoveryShortNameBeforeMember {
    action def Act {
        decide <'d1'>
        fork;
        decide <'d2'> 'fork';
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_short_name_before_member.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 80) (line 3) (column 9) (len 22)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeRecoveryShortNameBeforeMember") (body brace (action-def (name "Act") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "decide <'d1'>") (span (offset 80) (line 3) (column 9) (len 22))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration none) (body semicolon (span (span (offset 106) (line 4) (column 13) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "fork") (short-name "d2") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 136) (line 5) (column 29) (len 1))))))))))
)
~~~

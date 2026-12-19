# META
~~~sexpr
(snapshot (type recovery) (description "A conjugated target after the first in a strict control-node typing list (`fork f : T, ~P;`) is legal SysML but unsupported (#261); it is left unconsumed and recovered rather than silently dropping its conjugation flag, and the following sibling stays typed."))
~~~
# SOURCE
~~~sysml
package ControlNodeRecoveryConjugatedListTarget {
    action def T;
    port def P;
    action def Act {
        fork f : T, ~P;
        join j;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_conjugated_list_target.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 113) (line 5) (column 9) (len 24)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeRecoveryConjugatedListTarget") (body brace (action-def (name "T") (modifiers) (specializes none) (body semicolon)) (port-def (name "P") (modifiers) (specializes none) (body semicolon)) (action-def (name "Act") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "fork f : T, ~P;") (span (offset 113) (line 5) (column 9) (len 24))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 143) (line 6) (column 15) (len 1))))))))))
)
~~~

# META
~~~sexpr
(snapshot (type recovery) (description "An Identification short name must be closed by an angle bracket, so decide with an unclosed short name is recovered as an action body element and the fork with a complete short name that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeUnclosedShortName {
    action def B {
        decide <'d2' d2;
        fork <'f1'> f1;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_unclosed_short_name.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 66) (line 3) (column 9) (len 25)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeUnclosedShortName") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "decide <'d2' d2;") (span (offset 66) (line 3) (column 9) (len 25))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f1") (short-name "f1") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 105) (line 4) (column 23) (len 1))))))))))
)
~~~

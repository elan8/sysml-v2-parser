# META
~~~sexpr
(snapshot (type recovery) (description "A dotted feature chain is not a NAME either, so merge a.b is not a UsageDeclaration and is recovered as an action body element while the decide that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeDottedName {
    action def B {
        merge a.b;
        decide d1;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_dotted.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 59) (line 3) (column 9) (len 19)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeDottedName") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "merge a.b;") (span (offset 59) (line 3) (column 9) (len 19))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d1") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 87) (line 4) (column 18) (len 1))))))))))
)
~~~

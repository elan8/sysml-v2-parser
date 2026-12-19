# META
~~~sexpr
(snapshot (type recovery) (description "SysML spells a typing only with a colon or defined by, so the KerML typed by after a control node name is recovered as an action body element, and the merge that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeTypedBy {
    action def T;
    action def B {
        decide d typed by T;
        merge m;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_typed_by.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 74) (line 4) (column 9) (len 29)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeTypedBy") (body brace (action-def (name "T") (modifiers) (specializes none) (body semicolon)) (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "decide d typed by T;") (span (offset 74) (line 4) (column 9) (len 29))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 110) (line 5) (column 16) (len 1))))))))))
)
~~~

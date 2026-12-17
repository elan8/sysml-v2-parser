# META
~~~sexpr
(snapshot (type recovery) (description "A control node declares a feature, so its UsageDeclaration names it and never refers to another element: a qualified name after decide is not a declaration, and the member becomes a recovered action body element while the merge that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeQualifiedName {
    action def A {
        action d;
    }
    action def B {
        decide A::d;
        merge m1;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_qualified.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 105) (line 6) (column 9) (len 21)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeQualifiedName") (body brace (action-def (name "A") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "d") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)))) (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "decide A::d;") (span (offset 105) (line 6) (column 9) (len 21))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m1") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 134) (line 7) (column 17) (len 1))))))))))
)
~~~

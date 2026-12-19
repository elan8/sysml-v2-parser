# META
~~~sexpr
(snapshot (type recovery) (description "After then, a control node still takes a UsageDeclaration, not a reference path, so then decide A::d is recovered instead of naming the node A or referencing A::d, and the then join that follows keeps its typed shape. DIAGNOSTICS must show one error-severity recovery diagnostic whose span starts at then decide and covers then decide A::d;, and the AST must show that malformed member, an empty references arena, and the then join j with its typed declaration named j."))
~~~
# SOURCE
~~~sysml
package ControlNodeThenQualified {
    action def A {
        action d;
    }
    action def B {
        then decide A::d;
        then join j;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_then_qualified.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 105) (line 6) (column 9) (len 26)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeThenQualified") (body brace (action-def (name "A") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "d") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)))) (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "then decide A::d;") (span (offset 105) (line 6) (column 9) (len 26))) (then-control (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 142) (line 7) (column 20) (len 1)))))))))))
)
~~~

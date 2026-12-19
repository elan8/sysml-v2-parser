# META
~~~sexpr
(snapshot (type recovery) (description "An action usage body reaches control nodes through the same production as an action definition body, so a qualified name after join is recovered there too and the fork that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeQualifiedInActionUsage {
    action def A {
        action d;
    }
    action b {
        join A::d;
        fork f1;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_qualified_in_action_usage.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 110) (line 6) (column 9) (len 19)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeQualifiedInActionUsage") (body brace (action-def (name "A") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "d") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)))) (action-usage (keyword action) (name "b") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (malformed (code "recovered_action_body_element") (found "join A::d;") (span (offset 110) (line 6) (column 9) (len 19))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f1") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 136) (line 7) (column 16) (len 1))))))))))
)
~~~

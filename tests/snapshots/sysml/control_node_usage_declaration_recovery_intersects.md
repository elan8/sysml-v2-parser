# META
~~~sexpr
(snapshot (type recovery) (description "SysML FeatureSpecialization is typing, subsetting, reference, cross or redefinition and has no KerML intersects clause, so fork with an intersects clause is recovered as an action body element and the join that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeIntersects {
    action def B {
        action x;
        fork f intersects x;
        join j;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_intersects.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 77) (line 4) (column 9) (len 29)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeIntersects") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "x") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (malformed (code "recovered_action_body_element") (found "fork f intersects x;") (span (offset 77) (line 4) (column 9) (len 29))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 112) (line 5) (column 15) (len 1))))))))))
)
~~~

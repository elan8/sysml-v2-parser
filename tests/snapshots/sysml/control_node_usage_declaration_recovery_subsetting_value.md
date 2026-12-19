# META
~~~sexpr
(snapshot (type recovery) (description "A control node is followed by its ActionBody, not a ValuePart, and FeatureSpecialization has no subsetting value, so merge with a subsetting followed by a value is recovered as an action body element instead of retaining the value, and the fork that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeSubsettingValue {
    action def B {
        action x;
        merge m :> x = 1;
        fork f;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_subsetting_value.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 82) (line 4) (column 9) (len 26)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeSubsettingValue") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "x") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (malformed (code "recovered_action_body_element") (found "merge m :> x = 1;") (span (offset 82) (line 4) (column 9) (len 26))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 114) (line 5) (column 15) (len 1))))))))))
)
~~~

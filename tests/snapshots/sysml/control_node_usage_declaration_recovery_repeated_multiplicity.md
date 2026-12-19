# META
~~~sexpr
(snapshot (type recovery) (description "FeatureSpecializationPart holds at most one MultiplicityPart, so join with two multiplicities is recovered as an action body element instead of keeping one of them, and the fork that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeRepeatedMultiplicity {
    action def B {
        join j [1] [2];
        fork f;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_repeated_multiplicity.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 69) (line 3) (column 9) (len 24)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeRepeatedMultiplicity") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "join j [1] [2];") (span (offset 69) (line 3) (column 9) (len 24))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 99) (line 4) (column 15) (len 1))))))))))
)
~~~

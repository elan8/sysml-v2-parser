# META
~~~sexpr
(snapshot (type recovery) (description "A standalone ordered keyword is the whole MultiplicityPart, so a later multiplicity after a subsetting is a second MultiplicityPart and the join is recovered as an action body element, and the fork that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeSplitMultiplicityPart {
    action def B {
        action x;
        join j ordered :> x [2];
        fork f;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_split_multiplicity_part.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 88) (line 4) (column 9) (len 33)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeSplitMultiplicityPart") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "x") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (malformed (code "recovered_action_body_element") (found "join j ordered :> x [2];") (span (offset 88) (line 4) (column 9) (len 33))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 127) (line 5) (column 15) (len 1))))))))))
)
~~~

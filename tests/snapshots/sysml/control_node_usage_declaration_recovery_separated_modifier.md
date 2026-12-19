# META
~~~sexpr
(snapshot (type recovery) (description "The ordered keyword of a MultiplicityPart must directly follow its multiplicity, so a decision that puts it after a subsetting is recovered as an action body element instead of being moved next to the multiplicity, and the fork that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeSeparatedModifier {
    action def B {
        action x;
        decide d [1] :> x ordered;
        fork f;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_separated_modifier.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 84) (line 4) (column 9) (len 35)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeSeparatedModifier") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "x") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (malformed (code "recovered_action_body_element") (found "decide d [1] :> x ordered;") (span (offset 84) (line 4) (column 9) (len 35))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 125) (line 5) (column 15) (len 1))))))))))
)
~~~

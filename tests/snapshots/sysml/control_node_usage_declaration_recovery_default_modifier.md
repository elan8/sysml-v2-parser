# META
~~~sexpr
(snapshot (type recovery) (description "SysML MultiplicityPart spells only ordered and nonunique, so a join with the default spelling unique is recovered as an action body element, and the fork that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeDefaultModifier {
    action def B {
        join j unique;
        fork f;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_default_modifier.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 64) (line 3) (column 9) (len 23)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeDefaultModifier") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "join j unique;") (span (offset 64) (line 3) (column 9) (len 23))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 93) (line 4) (column 15) (len 1))))))))))
)
~~~

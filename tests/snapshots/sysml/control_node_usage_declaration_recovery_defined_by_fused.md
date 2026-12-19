# META
~~~sexpr
(snapshot (type recovery) (description "The defined by typing spelling is two keyword tokens, so in decide d defined byT the word byT is one name, not the keyword by, and the control node is recovered instead of being typed by T. DIAGNOSTICS must show one recovered_action_body_element error whose span starts at decide and covers decide d defined byT;, and the AST must show that malformed member, an empty references arena, and the following merge m with its typed declaration named m."))
~~~
# SOURCE
~~~sysml
package ControlNodeDefinedByFused {
    action def T;
    action def B {
        decide d defined byT;
        merge m;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_defined_by_fused.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 81) (line 4) (column 9) (len 30)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeDefinedByFused") (body brace (action-def (name "T") (modifiers) (specializes none) (body semicolon)) (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "decide d defined byT;") (span (offset 81) (line 4) (column 9) (len 30))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 118) (line 5) (column 16) (len 1))))))))))
)
~~~

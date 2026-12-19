# META
~~~sexpr
(snapshot (type recovery) (description "ControlNodePrefix takes its slots in RefPrefix order, so `constant in join j;` is not a control node and recovers as a single member, while the following valid prefixed control node still parses."))
~~~
# SOURCE
~~~sysml
package ControlNodePrefixRecovery {
    action def Act {
        constant in join j;
        in fork g;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_prefix_recovery.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 65) (line 3) (column 9) (len 28)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodePrefixRecovery") (body brace (action-def (name "Act") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "constant in join j;") (span (offset 65) (line 3) (column 9) (len 28))) (fork (prefix (direction in) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "g") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 102) (line 4) (column 18) (len 1))))))))))
)
~~~

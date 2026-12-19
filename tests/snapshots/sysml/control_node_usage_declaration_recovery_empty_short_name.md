# META
~~~sexpr
(snapshot (type recovery) (description "An Identification short name is a NAME, so empty angle brackets after merge are recovered as an action body element and the join with only a short name that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeEmptyShortName {
    action def B {
        merge <> m;
        join <'j1'>;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_empty_short_name.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 63) (line 3) (column 9) (len 20)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeEmptyShortName") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "merge <> m;") (span (offset 63) (line 3) (column 9) (len 20))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name none) (short-name "j1") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 94) (line 4) (column 20) (len 1))))))))))
)
~~~

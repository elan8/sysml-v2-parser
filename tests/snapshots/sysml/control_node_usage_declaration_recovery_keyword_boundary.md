# META
~~~sexpr
(snapshot (type recovery) (description "A control keyword ends on a token boundary, so decided is a bare identifier rather than decide followed by a name, and the decide that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeKeywordBoundary {
    action def B {
        decided;
        decide d;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_keyword_boundary.md"
    (diagnostics
      (diagnostic (code "invalid_bare_identifier_in_action_body") (severity error) (category parseerror) (span (offset 64) (line 3) (column 9) (len 17)) (message "bare identifier `decided` is not a valid action body member"))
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
  (root (package (visibility none) (name "ControlNodeKeywordBoundary") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "invalid_bare_identifier_in_action_body") (found "decided;") (span (offset 64) (line 3) (column 9) (len 17))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 89) (line 4) (column 17) (len 1))))))))))
)
~~~

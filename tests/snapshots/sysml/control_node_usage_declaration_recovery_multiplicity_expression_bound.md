# META
~~~sexpr
(snapshot (type recovery) (description "MultiplicityExpressionMember is LiteralExpression or FeatureReferenceExpression, not an arbitrary expression, so a control node multiplicity bound written as the sum 1 + 2 is recovered instead of being read as an expression or truncated to 1. DIAGNOSTICS must show one recovered_action_body_element error whose span starts at join and covers join j [1 + 2];, and the AST must show that malformed member, an empty references arena, and the following fork with its typed shape and no declaration."))
~~~
# SOURCE
~~~sysml
package ControlNodeMultiplicityExpressionBound {
    action def B {
        join j [1 + 2];
        fork;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_multiplicity_expression_bound.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 76) (line 3) (column 9) (len 24)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeMultiplicityExpressionBound") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "join j [1 + 2];") (span (offset 76) (line 3) (column 9) (len 24))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration none) (body semicolon (span (span (offset 104) (line 4) (column 13) (len 1))))))))))
)
~~~

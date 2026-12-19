# META
~~~sexpr
(snapshot (type recovery) (description "A qualified name after fork is not a UsageDeclaration even when a braced ActionBody follows, so the whole member including its braces is recovered as one action body element and the join that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeQualifiedBracedBody {
    action def A {
        action d;
    }
    action def B {
        fork A::d { }
        join j1;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_qualified_braced_body.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 111) (line 6) (column 9) (len 22)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeQualifiedBracedBody") (body brace (action-def (name "A") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "d") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)))) (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "fork A::d { }") (span (offset 111) (line 6) (column 9) (len 22))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j1") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 140) (line 7) (column 16) (len 1))))))))))
)
~~~

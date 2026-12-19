# META
~~~sexpr
(snapshot (type recovery) (description "A second typing after the multiplicity (`decide d : A [1] : C;`) is legal SysML but unsupported (#261); because the control node declaration holds one typing clause, it is recovered as an action body element instead of dropping one of the types, and the merge that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeSecondTyping {
    action def A;
    action def C;
    action def B {
        decide d : A [1] : C;
        merge m;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_second_typing.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 97) (line 5) (column 9) (len 30)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeSecondTyping") (body brace (action-def (name "A") (modifiers) (specializes none) (body semicolon)) (action-def (name "C") (modifiers) (specializes none) (body semicolon)) (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "decide d : A [1] : C;") (span (offset 97) (line 5) (column 9) (len 30))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 134) (line 6) (column 16) (len 1))))))))))
)
~~~

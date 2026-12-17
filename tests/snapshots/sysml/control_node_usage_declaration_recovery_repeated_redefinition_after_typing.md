# META
~~~sexpr
(snapshot (type recovery) (description "A repeated Redefinitions clause after a typing (`join j1 redefines a : T redefines b;`) is legal SysML but unsupported (#261); it is recovered instead of being merged into the first clause, while merge m2 stays typed and the references arena stays empty."))
~~~
# SOURCE
~~~sysml
package ControlNodeRepeatedRedefinitionAfterTyping {
    action def T;
    action def B {
        action a;
        action b;
        join j1 redefines a : T redefines b;
        merge m2;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_repeated_redefinition_after_typing.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 134) (line 6) (column 9) (len 45)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeRepeatedRedefinitionAfterTyping") (body brace (action-def (name "T") (modifiers) (specializes none) (body semicolon)) (action-def (name "B") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "a") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (action-usage (keyword action) (name "b") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (malformed (code "recovered_action_body_element") (found "join j1 redefines a : T redefines b;") (span (offset 134) (line 6) (column 9) (len 45))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m2") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 187) (line 7) (column 17) (len 1))))))))))
)
~~~

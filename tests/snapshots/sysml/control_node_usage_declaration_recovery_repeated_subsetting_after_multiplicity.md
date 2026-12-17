# META
~~~sexpr
(snapshot (type recovery) (description "A repeated Subsettings clause after a multiplicity (`decide d2 :> a [1] :> b;`) is legal SysML but unsupported (#261); it is recovered instead of being merged into the first clause, while fork f1 stays typed and the references arena stays empty."))
~~~
# SOURCE
~~~sysml
package ControlNodeRepeatedSubsettingAfterMultiplicity {
    action def B {
        action a;
        action b;
        decide d2 :> a [1] :> b;
        fork f1;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_repeated_subsetting_after_multiplicity.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 120) (line 5) (column 9) (len 33)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeRepeatedSubsettingAfterMultiplicity") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "a") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (action-usage (keyword action) (name "b") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (malformed (code "recovered_action_body_element") (found "decide d2 :> a [1] :> b;") (span (offset 120) (line 5) (column 9) (len 33))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f1") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 160) (line 6) (column 16) (len 1))))))))))
)
~~~

# META
~~~sexpr
(snapshot (type recovery) (description "A subsetting operator needs a target, so decide with a dangling subsetting is recovered as an action body element and the action that follows keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeDanglingSubsetting {
    action def B {
        action x;
        decide d3 :> ;
        action finish;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_dangling_subsetting.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 85) (line 4) (column 9) (len 23)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeDanglingSubsetting") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "x") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (malformed (code "recovered_action_body_element") (found "decide d3 :> ;") (span (offset 85) (line 4) (column 9) (len 23))) (action-usage (keyword action) (name "finish") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)))))))
)
~~~

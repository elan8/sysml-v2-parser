# META
~~~sexpr
(snapshot (type recovery) (description "References and Crosses take exactly one target, so a control node whose reference subsetting ::> is followed by a comma list is recovered instead of dropping or merging the second target. DIAGNOSTICS must show one recovered_action_body_element error whose span starts at join and covers join j ::> x, y;, and the AST must show that malformed member, a references arena with no entry for x or y, and the following fork with its typed shape and no declaration."))
~~~
# SOURCE
~~~sysml
package ControlNodeSingleTargetList {
    action def B {
        action x;
        action y;
        join j ::> x, y;
        fork;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_single_target_list.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 101) (line 5) (column 9) (len 25)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeSingleTargetList") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "x") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (action-usage (keyword action) (name "y") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (malformed (code "recovered_action_body_element") (found "join j ::> x, y;") (span (offset 101) (line 5) (column 9) (len 25))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration none) (body semicolon (span (span (offset 130) (line 6) (column 13) (len 1))))))))))
)
~~~

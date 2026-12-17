# META
~~~sexpr
(snapshot (type recovery) (description "A subsetting operator with no target does not take the reserved keyword of the next control node as its target, so the decision is recovered and the fork on the next line stays a separate typed member."))
~~~
# SOURCE
~~~sysml
package ControlNodeDanglingSubsetting {
    action def B {
        decide d :>
        fork;
        join j;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_dangling_subsetting_before_member.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 67) (line 3) (column 9) (len 20)) (message "unexpected token in action body"))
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
  (root (package (visibility none) (name "ControlNodeDanglingSubsetting") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "decide d :>") (span (offset 67) (line 3) (column 9) (len 20))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration none) (body semicolon (span (span (offset 91) (line 4) (column 13) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 107) (line 5) (column 15) (len 1))))))))))
)
~~~

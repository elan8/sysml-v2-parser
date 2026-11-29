# META
~~~sexpr
(snapshot (type recovery) (description "A malformed visibility-prefixed control node retains its recovery span and leaves the following prefixed member. SysML v2 clauses 8.2.2.17.1 and 8.2.2.17.3."))
~~~
# SOURCE
~~~sysml
package BrokenControl {
    action def A {
        private fork invalid +;
        protected join later;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_member_visibility_recovery.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 51) (line 3) (column 9) (len 32)) (message "unexpected token in action body"))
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
    (reference r0 (scope relative) (span (offset 98) (line 4) (column 24) (len 5)) (segments (segment 0 (token "later") (name "later") (separator none) (span (offset 98) (line 4) (column 24) (len 5)))))
  )
  (root (package (visibility none) (name "BrokenControl") (body brace (action-def (name "A") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "private fork invalid +;") (span (offset 51) (line 3) (column 9) (len 32))) (join (visibility protected (span (offset 83) (line 4) (column 9) (len 10))) (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (named (expression (span (offset 98) (line 4) (column 24) (len 5)) (ref r0)))) (body semicolon (span (span (offset 103) (line 4) (column 29) (len 1))))))))))
)
~~~

# META
~~~sexpr
(snapshot (type recovery) (description "An unterminated unrecognized member in a state usage body is recovered without consuming the dependency on the next line, which keeps its typed Dependency shape together with the attribute after it."))
~~~
# SOURCE
~~~sysml
package DependencyRecovery {
    part def A;
    part def B;
    state s {
        ???
        dependency d1 from A to B;
        attribute ok;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_recovery_in_state_usage_body.md"
    (diagnostics
      (diagnostic (code "recovered_state_body_element") (severity error) (category parseerror) (span (offset 83) (line 5) (column 9) (len 12)) (message "unexpected token in state body"))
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
    (reference r0 (scope relative) (span (offset 114) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 114) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 119) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 119) (line 6) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "DependencyRecovery") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (state-usage (name "s") (short-name none) (prefix (direction none) (derived false) (abstract false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (malformed (code "recovered_state_body_element") (found "???") (span (offset 83) (line 5) (column 9) (len 12))) (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (attribute-usage (declaration-name "ok") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))))
)
~~~

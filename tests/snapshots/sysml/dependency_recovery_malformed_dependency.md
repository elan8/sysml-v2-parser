# META
~~~sexpr
(snapshot (type recovery) (description "A malformed dependency member with no supplier in a use case definition body fails as a dependency and is recovered up to the next member, the following valid dependency and attribute keep their typed shape, and the failed attempt leaves no references in the arena."))
~~~
# SOURCE
~~~sysml
package DependencyRecovery {
    part def A;
    part def B;
    use case def U {
        dependency broken from A to ;
        dependency d1 from A to B;
        attribute ok;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_recovery_malformed_dependency.md"
    (diagnostics
      (diagnostic (code "recovered_use_case_body_element") (severity error) (category parseerror) (span (offset 90) (line 5) (column 9) (len 38)) (message "unexpected token in use case body"))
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
    (reference r0 (scope relative) (span (offset 147) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 147) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 152) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 152) (line 6) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "DependencyRecovery") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (use-case-def (name "U") (modifiers) (body brace (malformed (code "recovered_use_case_body_element") (found "dependency broken from A to ;") (span (offset 90) (line 5) (column 9) (len 38))) (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (attribute-usage))))))
)
~~~

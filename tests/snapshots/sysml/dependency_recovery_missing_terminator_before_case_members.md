# META
~~~sexpr
(snapshot (type recovery) (description "A dependency with a missing terminator in a use case definition body, followed on the next lines by a nested `use case` usage and a `verification` case usage. `use` and `verification` start members that this body dispatches, so recovery stops at the end of the dependency line instead of running to the `;` of `use case child;`. Expected DIAGNOSTICS: exactly one error whose span ends before `use` on line 6. Expected AST: the use case def keeps the typed use case usage `child`, the typed verification case usage `v` and the attribute `ok`."))
~~~
# SOURCE
~~~sysml
package DependencyRecovery {
    part def A;
    part def B;
    use case def U {
        dependency d from A to B
        use case child;
        verification v;
        attribute ok;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_recovery_missing_terminator_before_case_members.md"
    (diagnostics
      (diagnostic (code "missing_semicolon") (severity error) (category parseerror) (span (offset 90) (line 5) (column 9) (len 33)) (message "missing semicolon before next declaration"))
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
  (root (package (visibility none) (name "DependencyRecovery") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (use-case-def (name "U") (modifiers) (body brace (malformed (code "missing_semicolon") (found "dependency d from A to B") (span (offset 90) (line 5) (column 9) (len 33))) (use-case-usage (declaration (name "child") (short-name none) (abstract false) (type none) (subsets none)) (variation false) (body semicolon)) (verification-case-usage (declaration (name "v") (short-name none) (abstract false) (type none) (subsets none)) (body semicolon)) (attribute-usage))))))
)
~~~

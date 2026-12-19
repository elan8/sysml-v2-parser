# META
~~~sexpr
(snapshot (type recovery) (description "A dependency whose client list is the reserved word `to` (`dependency from to B;`) in a use case definition body is not a dependency: an unquoted reserved keyword is not a Name, so neither DependencyDeclaration alternative accepts it. Expected DIAGNOSTICS: exactly one error, `recovered_use_case_body_element`, whose span covers only the `dependency from to B;` line. Expected AST: the use case def keeps the typed dependency `d1` (client A, supplier B), the typed dependency whose client is the quoted name `'from'` (a legal Name) with supplier B, and the attribute `ok`; the reference arena holds no unquoted `to` or `from` reference, because the rejected endpoint is refused before any reference is allocated."))
~~~
# SOURCE
~~~sysml
package DependencyRecovery {
    part def A;
    part def B;
    use case def U {
        dependency from to B;
        dependency d1 from A to B;
        dependency 'from' to B;
        attribute ok;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_recovery_reserved_client.md"
    (diagnostics
      (diagnostic (code "recovered_use_case_body_element") (severity error) (category parseerror) (span (offset 90) (line 5) (column 9) (len 30)) (message "unexpected token in use case body"))
    )
  )
)
~~~
# FORMAT
~~~sysml
package DependencyRecovery {
    part def A;
    part def B;
    use case def U {
        dependency from to B;
        dependency d1 from A to B;
        dependency from 'from' to B;
        attribute ok;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 139) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 139) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 144) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 144) (line 6) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 166) (line 7) (column 20) (len 6)) (segments (segment 0 (token "'from'") (name "from") (separator none) (span (offset 166) (line 7) (column 20) (len 6)))))
    (reference r3 (scope relative) (span (offset 176) (line 7) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 176) (line 7) (column 30) (len 1)))))
  )
  (root (package (visibility none) (name "DependencyRecovery") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (use-case-def (name "U") (modifiers) (body brace (malformed (code "recovered_use_case_body_element") (found "dependency from to B;") (span (offset 90) (line 5) (column 9) (len 30))) (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)) (attribute-usage))))))
)
~~~

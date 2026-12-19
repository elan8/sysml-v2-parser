# META
~~~sexpr
(snapshot (type recovery) (description "An unterminated unrecognized member in a rendering definition body is recovered without consuming the dependency on the next line, which keeps its typed Dependency shape together with the dependency after it."))
~~~
# SOURCE
~~~sysml
package DependencyRecovery {
    part def A;
    part def B;
    rendering def R {
        ???
        dependency d1 from A to B;
        dependency d2 from B to A;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_recovery_in_rendering_def_body.md"
    (diagnostics
      (diagnostic (code "recovered_rendering_def_body_element") (severity error) (category parseerror) (span (offset 91) (line 5) (column 9) (len 12)) (message "unexpected token in rendering definition body"))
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
    (reference r0 (scope relative) (span (offset 122) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 122) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 127) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 127) (line 6) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 157) (line 7) (column 28) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 157) (line 7) (column 28) (len 1)))))
    (reference r3 (scope relative) (span (offset 162) (line 7) (column 33) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 162) (line 7) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "DependencyRecovery") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (rendering-def (name "R") (short-name none) (modifiers) (specializes none) (body brace (malformed (code "recovered_rendering_def_body_element") (found "???") (span (offset 91) (line 5) (column 9) (len 12))) (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification (short-name none) (name "d2")) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)))))))
)
~~~

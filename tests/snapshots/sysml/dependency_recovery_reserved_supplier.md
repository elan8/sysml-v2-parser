# META
~~~sexpr
(snapshot (type recovery) (description "A dependency whose supplier list is the reserved word `part` (`dependency d0 from A to part;`) in a part usage body is not a dependency, because an unquoted reserved keyword is not a Name. Expected DIAGNOSTICS: exactly one error whose span covers only the `dependency d0 from A to part;` line. Expected AST: the part usage `p` keeps the typed dependency `d1` (client A, supplier B) and the attribute `ok`; no dependency `d0` appears, and the reference arena holds only the A and B references of `d1`."))
~~~
# SOURCE
~~~sysml
package DependencyRecovery {
    part def A;
    part def B;
    part p {
        dependency d0 from A to part;
        dependency d1 from A to B;
        attribute ok;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_recovery_reserved_supplier.md"
    (diagnostics
      (diagnostic (code "recovered_part_usage_body_element") (severity error) (category parseerror) (span (offset 82) (line 5) (column 9) (len 38)) (message "unexpected token in part usage body"))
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
    (reference r0 (scope relative) (span (offset 139) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 139) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 144) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 144) (line 6) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "DependencyRecovery") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "p") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (malformed (code "recovered_part_usage_body_element") (found "dependency d0 from A to part;") (span (offset 82) (line 5) (column 9) (len 38))) (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (attribute-usage (declaration-name "ok") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))))
)
~~~

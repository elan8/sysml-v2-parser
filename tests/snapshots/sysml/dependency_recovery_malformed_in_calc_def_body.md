# META
~~~sexpr
(snapshot (type recovery) (description "A malformed dependency member with no supplier (`dependency broken from A to ;`) in a calculation definition body fails as a dependency and is recovered up to the next member. Expected DIAGNOSTICS: exactly one error whose span covers only the malformed line. Expected AST: the calc def `K` keeps the typed dependency `d1` (client A, supplier B) and the attribute `ok`; no dependency `broken` appears, and the failed attempt leaves no reference to A in the arena beyond the one owned by `d1`."))
~~~
# SOURCE
~~~sysml
package DependencyRecovery {
    part def A;
    part def B;
    calc def K {
        dependency broken from A to ;
        dependency d1 from A to B;
        attribute ok;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_recovery_malformed_in_calc_def_body.md"
    (diagnostics
      (diagnostic (code "recovered_calc_body_element") (severity error) (category parseerror) (span (offset 86) (line 5) (column 9) (len 38)) (message "unexpected token in calc body"))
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
    (reference r0 (scope relative) (span (offset 143) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 143) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 148) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 148) (line 6) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "DependencyRecovery") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (calc-def (name "K") (modifiers) (body brace (malformed (code "recovered_calc_body_element") (found "dependency broken from A to ;") (span (offset 86) (line 5) (column 9) (len 38))) (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (attribute-usage (declaration-name "ok") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))))
)
~~~

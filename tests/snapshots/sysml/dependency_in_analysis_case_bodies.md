# META
~~~sexpr
(snapshot (type semantic) (description "Analysis case bodies (`analysis def`, `analysis`) accept named, unnamed and #Tag-prefixed dependency members. The named and unnamed ones are typed Dependency elements with client and supplier references; the #Tag prefix is currently projected as a sibling prefix metadata member, not as metadata owned by the dependency."))
~~~
# SOURCE
~~~sysml
package AnalysisCaseDependencies {
    part def A;
    part def B;
    metadata def Tag;
    analysis def Y {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    analysis y {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_in_analysis_case_bodies.md"
    (diagnostics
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
    (reference r0 (scope relative) (span (offset 137) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 137) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 142) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 142) (line 6) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 169) (line 7) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 169) (line 7) (column 25) (len 1)))))
    (reference r3 (scope relative) (span (offset 174) (line 7) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 174) (line 7) (column 30) (len 1)))))
    (reference r4 (scope relative) (span (offset 186) (line 8) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 186) (line 8) (column 10) (len 3)))))
    (reference r5 (scope relative) (span (offset 217) (line 9) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 217) (line 9) (column 28) (len 1)))))
    (reference r6 (scope relative) (span (offset 222) (line 9) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 222) (line 9) (column 33) (len 1)))))
    (reference r7 (scope relative) (span (offset 275) (line 12) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 275) (line 12) (column 28) (len 1)))))
    (reference r8 (scope relative) (span (offset 280) (line 12) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 280) (line 12) (column 33) (len 1)))))
    (reference r9 (scope relative) (span (offset 307) (line 13) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 307) (line 13) (column 25) (len 1)))))
    (reference r10 (scope relative) (span (offset 312) (line 13) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 312) (line 13) (column 30) (len 1)))))
    (reference r11 (scope relative) (span (offset 324) (line 14) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 324) (line 14) (column 10) (len 3)))))
    (reference r12 (scope relative) (span (offset 355) (line 15) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 355) (line 15) (column 28) (len 1)))))
    (reference r13 (scope relative) (span (offset 360) (line 15) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 360) (line 15) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "AnalysisCaseDependencies") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (analysis-case-def (name "Y") (modifiers) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)) (metadata-keyword-usage (type (ref r4)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r5)) (suppliers (ref r6)) (body semicolon)))) (analysis-case-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "y") (short-name none) (type none) (subsets none) (redefines none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r7)) (suppliers (ref r8)) (body semicolon)) (dependency (identification none) (clients (ref r9)) (suppliers (ref r10)) (body semicolon)) (metadata-keyword-usage (type (ref r11)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r12)) (suppliers (ref r13)) (body semicolon)))))))
)
~~~

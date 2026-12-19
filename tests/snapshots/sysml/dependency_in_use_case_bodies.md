# META
~~~sexpr
(snapshot (type semantic) (description "Use case bodies (`use case def`, `use case`, `include use case`) accept named, unnamed and #Tag-prefixed dependency members. The named and unnamed ones are typed Dependency elements with client and supplier references; the #Tag prefix is currently projected as a sibling prefix metadata member, not as metadata owned by the dependency."))
~~~
# SOURCE
~~~sysml
package UseCaseDependencies {
    part def A;
    part def B;
    metadata def Tag;
    use case def U {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    use case u {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    include use case j {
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
  (document "dependency_in_use_case_bodies.md"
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
    (reference r0 (scope relative) (span (offset 132) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 132) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 137) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 137) (line 6) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 164) (line 7) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 164) (line 7) (column 25) (len 1)))))
    (reference r3 (scope relative) (span (offset 169) (line 7) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 169) (line 7) (column 30) (len 1)))))
    (reference r4 (scope relative) (span (offset 181) (line 8) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 181) (line 8) (column 10) (len 3)))))
    (reference r5 (scope relative) (span (offset 212) (line 9) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 212) (line 9) (column 28) (len 1)))))
    (reference r6 (scope relative) (span (offset 217) (line 9) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 217) (line 9) (column 33) (len 1)))))
    (reference r7 (scope relative) (span (offset 270) (line 12) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 270) (line 12) (column 28) (len 1)))))
    (reference r8 (scope relative) (span (offset 275) (line 12) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 275) (line 12) (column 33) (len 1)))))
    (reference r9 (scope relative) (span (offset 302) (line 13) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 302) (line 13) (column 25) (len 1)))))
    (reference r10 (scope relative) (span (offset 307) (line 13) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 307) (line 13) (column 30) (len 1)))))
    (reference r11 (scope relative) (span (offset 319) (line 14) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 319) (line 14) (column 10) (len 3)))))
    (reference r12 (scope relative) (span (offset 350) (line 15) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 350) (line 15) (column 28) (len 1)))))
    (reference r13 (scope relative) (span (offset 355) (line 15) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 355) (line 15) (column 33) (len 1)))))
    (reference r14 (scope relative) (span (offset 416) (line 18) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 416) (line 18) (column 28) (len 1)))))
    (reference r15 (scope relative) (span (offset 421) (line 18) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 421) (line 18) (column 33) (len 1)))))
    (reference r16 (scope relative) (span (offset 448) (line 19) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 448) (line 19) (column 25) (len 1)))))
    (reference r17 (scope relative) (span (offset 453) (line 19) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 453) (line 19) (column 30) (len 1)))))
    (reference r18 (scope relative) (span (offset 465) (line 20) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 465) (line 20) (column 10) (len 3)))))
    (reference r19 (scope relative) (span (offset 496) (line 21) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 496) (line 21) (column 28) (len 1)))))
    (reference r20 (scope relative) (span (offset 501) (line 21) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 501) (line 21) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "UseCaseDependencies") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (use-case-def (name "U") (modifiers) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)) (metadata-keyword-usage (type (ref r4)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r5)) (suppliers (ref r6)) (body semicolon)))) (use-case-usage (declaration (name "u") (short-name none) (abstract false) (type none) (subsets none)) (variation false) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r7)) (suppliers (ref r8)) (body semicolon)) (dependency (identification none) (clients (ref r9)) (suppliers (ref r10)) (body semicolon)) (metadata-keyword-usage (type (ref r11)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r12)) (suppliers (ref r13)) (body semicolon)))) (include (target (use-case (name "j") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none))) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r14)) (suppliers (ref r15)) (body semicolon)) (dependency (identification none) (clients (ref r16)) (suppliers (ref r17)) (body semicolon)) (metadata-keyword-usage (type (ref r18)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r19)) (suppliers (ref r20)) (body semicolon)))))))
)
~~~

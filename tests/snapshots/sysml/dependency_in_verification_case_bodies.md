# META
~~~sexpr
(snapshot (type semantic) (description "Verification case bodies (`verification def`, `verification`) accept named, unnamed and #Tag-prefixed dependency members. The named and unnamed ones are typed Dependency elements with client and supplier references; the #Tag prefix is currently projected as a sibling prefix metadata member, not as metadata owned by the dependency."))
~~~
# SOURCE
~~~sysml
package VerificationCaseDependencies {
    part def A;
    part def B;
    metadata def Tag;
    verification def T {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    verification t {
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
  (document "dependency_in_verification_case_bodies.md"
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
    (reference r0 (scope relative) (span (offset 145) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 145) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 150) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 150) (line 6) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 177) (line 7) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 177) (line 7) (column 25) (len 1)))))
    (reference r3 (scope relative) (span (offset 182) (line 7) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 182) (line 7) (column 30) (len 1)))))
    (reference r4 (scope relative) (span (offset 194) (line 8) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 194) (line 8) (column 10) (len 3)))))
    (reference r5 (scope relative) (span (offset 225) (line 9) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 225) (line 9) (column 28) (len 1)))))
    (reference r6 (scope relative) (span (offset 230) (line 9) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 230) (line 9) (column 33) (len 1)))))
    (reference r7 (scope relative) (span (offset 287) (line 12) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 287) (line 12) (column 28) (len 1)))))
    (reference r8 (scope relative) (span (offset 292) (line 12) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 292) (line 12) (column 33) (len 1)))))
    (reference r9 (scope relative) (span (offset 319) (line 13) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 319) (line 13) (column 25) (len 1)))))
    (reference r10 (scope relative) (span (offset 324) (line 13) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 324) (line 13) (column 30) (len 1)))))
    (reference r11 (scope relative) (span (offset 336) (line 14) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 336) (line 14) (column 10) (len 3)))))
    (reference r12 (scope relative) (span (offset 367) (line 15) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 367) (line 15) (column 28) (len 1)))))
    (reference r13 (scope relative) (span (offset 372) (line 15) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 372) (line 15) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "VerificationCaseDependencies") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (verification-case-def (name "T") (modifiers) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)) (metadata-keyword-usage (type (ref r4)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r5)) (suppliers (ref r6)) (body semicolon)))) (verification-case-usage (declaration (name "t") (short-name none) (abstract false) (type none) (subsets none)) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r7)) (suppliers (ref r8)) (body semicolon)) (dependency (identification none) (clients (ref r9)) (suppliers (ref r10)) (body semicolon)) (metadata-keyword-usage (type (ref r11)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r12)) (suppliers (ref r13)) (body semicolon)))))))
)
~~~

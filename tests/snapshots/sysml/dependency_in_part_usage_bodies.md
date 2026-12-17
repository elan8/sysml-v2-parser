# META
~~~sexpr
(snapshot (type semantic) (description "Part usage bodies (`part`, `ref`) accept named, unnamed and #Tag-prefixed dependency members. The named and unnamed ones are typed Dependency elements with client and supplier references; the #Tag prefix is currently projected as a sibling prefix metadata member, not as metadata owned by the dependency."))
~~~
# SOURCE
~~~sysml
package PartUsageDependencies {
    part def A;
    part def B;
    metadata def Tag;
    part p {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    ref r {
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
  (document "dependency_in_part_usage_bodies.md"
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
    (reference r0 (scope relative) (span (offset 126) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 126) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 131) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 131) (line 6) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 158) (line 7) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 158) (line 7) (column 25) (len 1)))))
    (reference r3 (scope relative) (span (offset 163) (line 7) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 163) (line 7) (column 30) (len 1)))))
    (reference r4 (scope relative) (span (offset 175) (line 8) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 175) (line 8) (column 10) (len 3)))))
    (reference r5 (scope relative) (span (offset 206) (line 9) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 206) (line 9) (column 28) (len 1)))))
    (reference r6 (scope relative) (span (offset 211) (line 9) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 211) (line 9) (column 33) (len 1)))))
    (reference r7 (scope relative) (span (offset 259) (line 12) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 259) (line 12) (column 28) (len 1)))))
    (reference r8 (scope relative) (span (offset 264) (line 12) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 264) (line 12) (column 33) (len 1)))))
    (reference r9 (scope relative) (span (offset 291) (line 13) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 291) (line 13) (column 25) (len 1)))))
    (reference r10 (scope relative) (span (offset 296) (line 13) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 296) (line 13) (column 30) (len 1)))))
    (reference r11 (scope relative) (span (offset 308) (line 14) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 308) (line 14) (column 10) (len 3)))))
    (reference r12 (scope relative) (span (offset 339) (line 15) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 339) (line 15) (column 28) (len 1)))))
    (reference r13 (scope relative) (span (offset 344) (line 15) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 344) (line 15) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "PartUsageDependencies") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "p") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)) (metadata-keyword-usage (type (ref r4)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r5)) (suppliers (ref r6)) (body semicolon)))) (ref (name "r") (short-name none) (prefix (direction none) (derived false) (usage-prefix none) (constant false)) (extensions) (kind none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (value none) (redefines none) (subsets none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r7)) (suppliers (ref r8)) (body semicolon)) (dependency (identification none) (clients (ref r9)) (suppliers (ref r10)) (body semicolon)) (metadata-keyword-usage (type (ref r11)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r12)) (suppliers (ref r13)) (body semicolon)))))))
)
~~~

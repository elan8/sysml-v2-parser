# META
~~~sexpr
(snapshot (type semantic) (description "State bodies (`state def`, `state`, `exhibit state`) accept named, unnamed and #Tag-prefixed dependency members. The named and unnamed ones are typed Dependency elements with client and supplier references; the #Tag prefix is currently projected as a sibling prefix metadata member, not as metadata owned by the dependency."))
~~~
# SOURCE
~~~sysml
package StateDependencies {
    part def A;
    part def B;
    metadata def Tag;
    state def S {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    state s {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    exhibit state x {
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
  (document "dependency_in_state_bodies.md"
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
    (reference r0 (scope relative) (span (offset 127) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 127) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 132) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 132) (line 6) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 159) (line 7) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 159) (line 7) (column 25) (len 1)))))
    (reference r3 (scope relative) (span (offset 164) (line 7) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 164) (line 7) (column 30) (len 1)))))
    (reference r4 (scope relative) (span (offset 176) (line 8) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 176) (line 8) (column 10) (len 3)))))
    (reference r5 (scope relative) (span (offset 207) (line 9) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 207) (line 9) (column 28) (len 1)))))
    (reference r6 (scope relative) (span (offset 212) (line 9) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 212) (line 9) (column 33) (len 1)))))
    (reference r7 (scope relative) (span (offset 262) (line 12) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 262) (line 12) (column 28) (len 1)))))
    (reference r8 (scope relative) (span (offset 267) (line 12) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 267) (line 12) (column 33) (len 1)))))
    (reference r9 (scope relative) (span (offset 294) (line 13) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 294) (line 13) (column 25) (len 1)))))
    (reference r10 (scope relative) (span (offset 299) (line 13) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 299) (line 13) (column 30) (len 1)))))
    (reference r11 (scope relative) (span (offset 311) (line 14) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 311) (line 14) (column 10) (len 3)))))
    (reference r12 (scope relative) (span (offset 342) (line 15) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 342) (line 15) (column 28) (len 1)))))
    (reference r13 (scope relative) (span (offset 347) (line 15) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 347) (line 15) (column 33) (len 1)))))
    (reference r14 (scope relative) (span (offset 405) (line 18) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 405) (line 18) (column 28) (len 1)))))
    (reference r15 (scope relative) (span (offset 410) (line 18) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 410) (line 18) (column 33) (len 1)))))
    (reference r16 (scope relative) (span (offset 437) (line 19) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 437) (line 19) (column 25) (len 1)))))
    (reference r17 (scope relative) (span (offset 442) (line 19) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 442) (line 19) (column 30) (len 1)))))
    (reference r18 (scope relative) (span (offset 454) (line 20) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 454) (line 20) (column 10) (len 3)))))
    (reference r19 (scope relative) (span (offset 485) (line 21) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 485) (line 21) (column 28) (len 1)))))
    (reference r20 (scope relative) (span (offset 490) (line 21) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 490) (line 21) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "StateDependencies") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (state-def (name "S") (modifiers) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)) (metadata-keyword-usage (type (ref r4)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r5)) (suppliers (ref r6)) (body semicolon)))) (state-usage (name "s") (short-name none) (prefix (direction none) (derived false) (abstract false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r7)) (suppliers (ref r8)) (body semicolon)) (dependency (identification none) (clients (ref r9)) (suppliers (ref r10)) (body semicolon)) (metadata-keyword-usage (type (ref r11)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r12)) (suppliers (ref r13)) (body semicolon)))) (exhibit (declaration "x") (short-name none) (state none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r14)) (suppliers (ref r15)) (body semicolon)) (dependency (identification none) (clients (ref r16)) (suppliers (ref r17)) (body semicolon)) (metadata-keyword-usage (type (ref r18)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r19)) (suppliers (ref r20)) (body semicolon)))))))
)
~~~

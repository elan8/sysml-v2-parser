# META
~~~sexpr
(snapshot (type semantic) (description "Calculation bodies (`calc def`, `calc`) accept named, unnamed and #Tag-prefixed dependency members. The named and unnamed ones are typed Dependency elements with client and supplier references; the #Tag prefix is currently projected as a sibling prefix metadata member, not as metadata owned by the dependency. The body of an ordinary result declaration (`return r : B { ... }`, SysML ReturnParameterMember owning a DefaultReferenceUsage) also accepts a dependency. The result declaration projection shows only its name, so the AST shows neither the dependency node nor its arena references for that case; DIAGNOSTICS (empty) and FORMAT (stable-idempotent) are the coverage, and extending the projection is tracked in #264."))
~~~
# SOURCE
~~~sysml
package CalcDependencies {
    part def A;
    part def B;
    metadata def Tag;
    calc def K {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
        return r : B {
            dependency d3 from A to B;
        }
    }
    calc k {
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
  (document "dependency_in_calc_bodies.md"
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
    (reference r0 (scope relative) (span (offset 125) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 125) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 130) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 130) (line 6) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 157) (line 7) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 157) (line 7) (column 25) (len 1)))))
    (reference r3 (scope relative) (span (offset 162) (line 7) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 162) (line 7) (column 30) (len 1)))))
    (reference r4 (scope relative) (span (offset 174) (line 8) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 174) (line 8) (column 10) (len 3)))))
    (reference r5 (scope relative) (span (offset 205) (line 9) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 205) (line 9) (column 28) (len 1)))))
    (reference r6 (scope relative) (span (offset 210) (line 9) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 210) (line 9) (column 33) (len 1)))))
    (reference r7 (scope relative) (span (offset 331) (line 15) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 331) (line 15) (column 28) (len 1)))))
    (reference r8 (scope relative) (span (offset 336) (line 15) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 336) (line 15) (column 33) (len 1)))))
    (reference r9 (scope relative) (span (offset 363) (line 16) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 363) (line 16) (column 25) (len 1)))))
    (reference r10 (scope relative) (span (offset 368) (line 16) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 368) (line 16) (column 30) (len 1)))))
    (reference r11 (scope relative) (span (offset 380) (line 17) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 380) (line 17) (column 10) (len 3)))))
    (reference r12 (scope relative) (span (offset 411) (line 18) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 411) (line 18) (column 28) (len 1)))))
    (reference r13 (scope relative) (span (offset 416) (line 18) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 416) (line 18) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "CalcDependencies") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (calc-def (name "K") (modifiers) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)) (metadata-keyword-usage (type (ref r4)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r5)) (suppliers (ref r6)) (body semicolon)) (return-declaration (name "r") (short-name none)))) (calc-usage (name "k") (short-name none) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r7)) (suppliers (ref r8)) (body semicolon)) (dependency (identification none) (clients (ref r9)) (suppliers (ref r10)) (body semicolon)) (metadata-keyword-usage (type (ref r11)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r12)) (suppliers (ref r13)) (body semicolon)))))))
)
~~~

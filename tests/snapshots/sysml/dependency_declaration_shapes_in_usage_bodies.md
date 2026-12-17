# META
~~~sexpr
(snapshot (type semantic) (description "Dependency members in part usage and use case usage bodies keep every DependencyDeclaration shape: short name with name, short name without name, qualified and multiple clients and suppliers, the keyword-less client list, and a braced relationship body with a doc comment. The source is deliberately non-canonical: formatting writes the keyword-less client list with `from` and the doc comment on its own line, and reparsing preserves the semantic projection."))
~~~
# SOURCE
~~~sysml
package Shapes {
    part def A;
    part def B;
    part def C;
    part p {
        dependency <s1> d1 from A, Shapes::B to C;
        dependency <s2> from A to B, C;
        dependency A, B to Shapes::C;
        dependency d2 from A to B {
            doc /* rationale */
        }
    }
    use case u {
        dependency <s1> d1 from A, Shapes::B to C;
        dependency <s2> from A to B, C;
        dependency A, B to Shapes::C;
        dependency d2 from A to B {
            doc /* rationale */
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_declaration_shapes_in_usage_bodies.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package Shapes {
    part def A;
    part def B;
    part def C;
    part p {
        dependency <s1> d1 from A, Shapes::B to C;
        dependency <s2> from A to B, C;
        dependency from A, B to Shapes::C;
        dependency d2 from A to B {
            doc
            /* rationale */
        }
    }
    use case u {
        dependency <s1> d1 from A, Shapes::B to C;
        dependency <s2> from A to B, C;
        dependency from A, B to Shapes::C;
        dependency d2 from A to B {
            doc
            /* rationale */
        }
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 110) (line 6) (column 33) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 110) (line 6) (column 33) (len 1)))))
    (reference r1 (scope relative) (span (offset 113) (line 6) (column 36) (len 9)) (segments (segment 0 (token "Shapes") (name "Shapes") (separator none) (span (offset 113) (line 6) (column 36) (len 6))) (segment 1 (token "B") (name "B") (separator colon-colon) (span (offset 121) (line 6) (column 44) (len 1)))))
    (reference r2 (scope relative) (span (offset 126) (line 6) (column 49) (len 1)) (segments (segment 0 (token "C") (name "C") (separator none) (span (offset 126) (line 6) (column 49) (len 1)))))
    (reference r3 (scope relative) (span (offset 158) (line 7) (column 30) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 158) (line 7) (column 30) (len 1)))))
    (reference r4 (scope relative) (span (offset 163) (line 7) (column 35) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 163) (line 7) (column 35) (len 1)))))
    (reference r5 (scope relative) (span (offset 166) (line 7) (column 38) (len 1)) (segments (segment 0 (token "C") (name "C") (separator none) (span (offset 166) (line 7) (column 38) (len 1)))))
    (reference r6 (scope relative) (span (offset 188) (line 8) (column 20) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 188) (line 8) (column 20) (len 1)))))
    (reference r7 (scope relative) (span (offset 191) (line 8) (column 23) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 191) (line 8) (column 23) (len 1)))))
    (reference r8 (scope relative) (span (offset 196) (line 8) (column 28) (len 9)) (segments (segment 0 (token "Shapes") (name "Shapes") (separator none) (span (offset 196) (line 8) (column 28) (len 6))) (segment 1 (token "C") (name "C") (separator colon-colon) (span (offset 204) (line 8) (column 36) (len 1)))))
    (reference r9 (scope relative) (span (offset 234) (line 9) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 234) (line 9) (column 28) (len 1)))))
    (reference r10 (scope relative) (span (offset 239) (line 9) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 239) (line 9) (column 33) (len 1)))))
    (reference r11 (scope relative) (span (offset 340) (line 14) (column 33) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 340) (line 14) (column 33) (len 1)))))
    (reference r12 (scope relative) (span (offset 343) (line 14) (column 36) (len 9)) (segments (segment 0 (token "Shapes") (name "Shapes") (separator none) (span (offset 343) (line 14) (column 36) (len 6))) (segment 1 (token "B") (name "B") (separator colon-colon) (span (offset 351) (line 14) (column 44) (len 1)))))
    (reference r13 (scope relative) (span (offset 356) (line 14) (column 49) (len 1)) (segments (segment 0 (token "C") (name "C") (separator none) (span (offset 356) (line 14) (column 49) (len 1)))))
    (reference r14 (scope relative) (span (offset 388) (line 15) (column 30) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 388) (line 15) (column 30) (len 1)))))
    (reference r15 (scope relative) (span (offset 393) (line 15) (column 35) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 393) (line 15) (column 35) (len 1)))))
    (reference r16 (scope relative) (span (offset 396) (line 15) (column 38) (len 1)) (segments (segment 0 (token "C") (name "C") (separator none) (span (offset 396) (line 15) (column 38) (len 1)))))
    (reference r17 (scope relative) (span (offset 418) (line 16) (column 20) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 418) (line 16) (column 20) (len 1)))))
    (reference r18 (scope relative) (span (offset 421) (line 16) (column 23) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 421) (line 16) (column 23) (len 1)))))
    (reference r19 (scope relative) (span (offset 426) (line 16) (column 28) (len 9)) (segments (segment 0 (token "Shapes") (name "Shapes") (separator none) (span (offset 426) (line 16) (column 28) (len 6))) (segment 1 (token "C") (name "C") (separator colon-colon) (span (offset 434) (line 16) (column 36) (len 1)))))
    (reference r20 (scope relative) (span (offset 464) (line 17) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 464) (line 17) (column 28) (len 1)))))
    (reference r21 (scope relative) (span (offset 469) (line 17) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 469) (line 17) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "Shapes") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (part-def (name "C") (modifiers) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "p") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (dependency (identification (short-name "s1") (name "d1")) (clients (ref r0) (ref r1)) (suppliers (ref r2)) (body semicolon)) (dependency (identification (short-name "s2") (name none)) (clients (ref r3)) (suppliers (ref r4) (ref r5)) (body semicolon)) (dependency (identification none) (clients (ref r6) (ref r7)) (suppliers (ref r8)) (body semicolon)) (dependency (identification (short-name none) (name "d2")) (clients (ref r9)) (suppliers (ref r10)) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 261) (line 10) (column 19) (len 11)) (normalized "rationale "))))))) (use-case-usage (declaration (name "u") (short-name none) (abstract false) (type none) (subsets none)) (variation false) (body brace (dependency (identification (short-name "s1") (name "d1")) (clients (ref r11) (ref r12)) (suppliers (ref r13)) (body semicolon)) (dependency (identification (short-name "s2") (name none)) (clients (ref r14)) (suppliers (ref r15) (ref r16)) (body semicolon)) (dependency (identification none) (clients (ref r17) (ref r18)) (suppliers (ref r19)) (body semicolon)) (dependency (identification (short-name none) (name "d2")) (clients (ref r20)) (suppliers (ref r21)) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 491) (line 18) (column 19) (len 11)) (normalized "rationale "))))))))))
)
~~~

# META
~~~sexpr
(snapshot (type semantic) (description "Attribute bodies (`attribute def`, and `attribute` owned by a part definition) accept named, unnamed and #Tag-prefixed dependency members. The named and unnamed ones are typed Dependency elements with client and supplier references; the #Tag prefix is currently projected as a sibling prefix metadata member, not as metadata owned by the dependency. The other members parsed with the attribute body also accept a dependency: an enumeration usage body (`enum e : E { ... }`) and a default reference usage body (`r : B { ... }`) in a part definition, where the AST shows the typed dependency inside the usage body, and an individual definition body (`individual def I { ... }`). The package-level individual definition projection is a marker, so the AST shows neither the dependency node nor its arena references for that case; DIAGNOSTICS (empty) and FORMAT (stable-idempotent) are the coverage, and extending the projection is tracked in #264."))
~~~
# SOURCE
~~~sysml
package AttributeDependencies {
    part def A;
    part def B;
    metadata def Tag;
    enum def E;
    attribute def V {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    part def H {
        attribute v {
            dependency d1 from A to B;
            dependency from A to B;
            #Tag
            dependency d2 from A to B;
        }
        enum e : E {
            dependency d3 from A to B;
        }
        r : B {
            dependency d4 from A to B;
        }
    }
    individual def I {
        dependency d5 from A to B;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_in_attribute_bodies.md"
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
    (reference r0 (scope relative) (span (offset 151) (line 7) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 151) (line 7) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 156) (line 7) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 156) (line 7) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 183) (line 8) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 183) (line 8) (column 25) (len 1)))))
    (reference r3 (scope relative) (span (offset 188) (line 8) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 188) (line 8) (column 30) (len 1)))))
    (reference r4 (scope relative) (span (offset 200) (line 9) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 200) (line 9) (column 10) (len 3)))))
    (reference r5 (scope relative) (span (offset 231) (line 10) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 231) (line 10) (column 28) (len 1)))))
    (reference r6 (scope relative) (span (offset 236) (line 10) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 236) (line 10) (column 33) (len 1)))))
    (reference r7 (scope relative) (span (offset 315) (line 14) (column 32) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 315) (line 14) (column 32) (len 1)))))
    (reference r8 (scope relative) (span (offset 320) (line 14) (column 37) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 320) (line 14) (column 37) (len 1)))))
    (reference r9 (scope relative) (span (offset 351) (line 15) (column 29) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 351) (line 15) (column 29) (len 1)))))
    (reference r10 (scope relative) (span (offset 356) (line 15) (column 34) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 356) (line 15) (column 34) (len 1)))))
    (reference r11 (scope relative) (span (offset 372) (line 16) (column 14) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 372) (line 16) (column 14) (len 3)))))
    (reference r12 (scope relative) (span (offset 407) (line 17) (column 32) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 407) (line 17) (column 32) (len 1)))))
    (reference r13 (scope relative) (span (offset 412) (line 17) (column 37) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 412) (line 17) (column 37) (len 1)))))
    (reference r14 (scope relative) (span (offset 442) (line 19) (column 18) (len 1)) (segments (segment 0 (token "E") (name "E") (separator none) (span (offset 442) (line 19) (column 18) (len 1)))))
    (reference r15 (scope relative) (span (offset 477) (line 20) (column 32) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 477) (line 20) (column 32) (len 1)))))
    (reference r16 (scope relative) (span (offset 482) (line 20) (column 37) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 482) (line 20) (column 37) (len 1)))))
    (reference r17 (scope relative) (span (offset 507) (line 22) (column 13) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 507) (line 22) (column 13) (len 1)))))
    (reference r18 (scope relative) (span (offset 542) (line 23) (column 32) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 542) (line 23) (column 32) (len 1)))))
    (reference r19 (scope relative) (span (offset 547) (line 23) (column 37) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 547) (line 23) (column 37) (len 1)))))
  )
  (root (package (visibility none) (name "AttributeDependencies") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (enum-def (name "E") (body semicolon)) (attribute-def (declaration-name "V") (short-name none) (modifiers) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (value none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)) (metadata-keyword-usage (type (ref r4)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r5)) (suppliers (ref r6)) (body semicolon)))) (part-def (name "H") (modifiers) (body brace (attribute-usage (declaration-name "v") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r7)) (suppliers (ref r8)) (body semicolon)) (dependency (identification none) (clients (ref r9)) (suppliers (ref r10)) (body semicolon)) (metadata-keyword-usage (type (ref r11)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r12)) (suppliers (ref r13)) (body semicolon)))) (enumeration-usage (name "e") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r14)))) (body brace (dependency (identification (short-name none) (name "d3")) (clients (ref r15)) (suppliers (ref r16)) (body semicolon)))) (default-reference-usage (prefix (direction none) (derived false) (variance none) (constant false)) (declaration-name "r") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r17)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (dependency (identification (short-name none) (name "d4")) (clients (ref r18)) (suppliers (ref r19)) (body semicolon)))))) (individual-def (modifiers)))))
)
~~~

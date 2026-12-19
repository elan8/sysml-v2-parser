# META
~~~sexpr
(snapshot (type semantic) (description "Port bodies (`port def`, `port`) accept named and unnamed dependency members as typed Dependency elements with client and supplier references, and #Tag-prefixed ones where the body supports prefix metadata members; the #Tag prefix is currently projected as a sibling prefix metadata member, not as metadata owned by the dependency."))
~~~
# SOURCE
~~~sysml
package PortDependencies {
    part def A;
    part def B;
    metadata def Tag;
    port def Q {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    port q {
        dependency d1 from A to B;
        dependency from A to B;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_in_port_bodies.md"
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
    (reference r7 (scope relative) (span (offset 259) (line 12) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 259) (line 12) (column 28) (len 1)))))
    (reference r8 (scope relative) (span (offset 264) (line 12) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 264) (line 12) (column 33) (len 1)))))
    (reference r9 (scope relative) (span (offset 291) (line 13) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 291) (line 13) (column 25) (len 1)))))
    (reference r10 (scope relative) (span (offset 296) (line 13) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 296) (line 13) (column 30) (len 1)))))
  )
  (root (package (visibility none) (name "PortDependencies") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (port-def (name "Q") (modifiers) (specializes none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)) (metadata-keyword-usage (type (ref r4)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r5)) (suppliers (ref r6)) (body semicolon)))) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "q") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r7)) (suppliers (ref r8)) (body semicolon)) (dependency (identification none) (clients (ref r9)) (suppliers (ref r10)) (body semicolon)))))))
)
~~~

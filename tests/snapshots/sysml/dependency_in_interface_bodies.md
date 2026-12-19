# META
~~~sexpr
(snapshot (type semantic) (description "Interface bodies (`interface def`, `interface`) accept named and unnamed dependency members as typed Dependency elements with client and supplier references, and #Tag-prefixed ones where the body supports prefix metadata members; the #Tag prefix is currently projected as a sibling prefix metadata member, not as metadata owned by the dependency."))
~~~
# SOURCE
~~~sysml
package InterfaceDependencies {
    part def A;
    part def B;
    metadata def Tag;
    interface def F {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    interface f {
        dependency d1 from A to B;
        dependency from A to B;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_in_interface_bodies.md"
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
    (reference r0 (scope relative) (span (offset 135) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 135) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 140) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 140) (line 6) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 167) (line 7) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 167) (line 7) (column 25) (len 1)))))
    (reference r3 (scope relative) (span (offset 172) (line 7) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 172) (line 7) (column 30) (len 1)))))
    (reference r4 (scope relative) (span (offset 184) (line 8) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 184) (line 8) (column 10) (len 3)))))
    (reference r5 (scope relative) (span (offset 215) (line 9) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 215) (line 9) (column 28) (len 1)))))
    (reference r6 (scope relative) (span (offset 220) (line 9) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 220) (line 9) (column 33) (len 1)))))
    (reference r7 (scope relative) (span (offset 274) (line 12) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 274) (line 12) (column 28) (len 1)))))
    (reference r8 (scope relative) (span (offset 279) (line 12) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 279) (line 12) (column 33) (len 1)))))
    (reference r9 (scope relative) (span (offset 306) (line 13) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 306) (line 13) (column 25) (len 1)))))
    (reference r10 (scope relative) (span (offset 311) (line 13) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 311) (line 13) (column 30) (len 1)))))
  )
  (root (package (visibility none) (name "InterfaceDependencies") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (interface-def (name "F") (modifiers) (specializes none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)) (metadata-keyword-usage (type (ref r4)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r5)) (suppliers (ref r6)) (body semicolon)))) (interface-usage (form declaration) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "f") (short-name none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (part none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r7)) (suppliers (ref r8)) (body semicolon)) (dependency (identification none) (clients (ref r9)) (suppliers (ref r10)) (body semicolon)))))))
)
~~~

# META
~~~sexpr
(snapshot (type semantic) (description "Rendering bodies (`rendering def`, `rendering`) accept named and unnamed dependency members as typed Dependency elements with client and supplier references."))
~~~
# SOURCE
~~~sysml
package RenderingDependencies {
    part def A;
    part def B;
    metadata def Tag;
    rendering def R {
        dependency d1 from A to B;
        dependency from A to B;
    }
    rendering r {
        dependency d1 from A to B;
        dependency from A to B;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_in_rendering_bodies.md"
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
    (reference r4 (scope relative) (span (offset 226) (line 10) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 226) (line 10) (column 28) (len 1)))))
    (reference r5 (scope relative) (span (offset 231) (line 10) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 231) (line 10) (column 33) (len 1)))))
    (reference r6 (scope relative) (span (offset 258) (line 11) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 258) (line 11) (column 25) (len 1)))))
    (reference r7 (scope relative) (span (offset 263) (line 11) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 263) (line 11) (column 30) (len 1)))))
  )
  (root (package (visibility none) (name "RenderingDependencies") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (rendering-def (name "R") (short-name none) (modifiers) (specializes none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)))) (rendering-usage (abstract false) (name "r") (short-name none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r4)) (suppliers (ref r5)) (body semicolon)) (dependency (identification none) (clients (ref r6)) (suppliers (ref r7)) (body semicolon)))))))
)
~~~

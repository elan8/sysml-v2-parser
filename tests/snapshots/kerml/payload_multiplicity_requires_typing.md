# META
~~~sexpr
(snapshot (type malformed) (description "The 2026-05 KerML PayloadFeature production requires an OwnedFeatureTyping after a leading OwnedMultiplicity, so `of [2]` is illegal. The parser does not implement the leading-multiplicity alternative at all, so both `of [2]` (illegal) and `of [2] T` (legal, a known gap) are rejected; this fixture pins only the illegal form, recovered as a whole flow with a diagnostic, while the following typing-first payload flow `of T [2]` and feature keep their typed shape.") (name-language kerml))
~~~
# SOURCE
~~~sysml
package PayloadMultiplicity {
    flow f of [2] from a.x to b.y;
    flow g of T [2] from a.x to b.y;
    feature retained;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "payload_multiplicity_requires_typing.md"
    (diagnostics
      (diagnostic (code "recovered_package_body_element") (severity error) (category parseerror) (span (offset 34) (line 2) (column 5) (len 30)) (message "unexpected token in package body"))
    )
  )
)
~~~
# FORMAT
~~~sysml
package PayloadMultiplicity {
    flow f of [2] from a.x to b.y;
    flow g of T[2] from a.x to b.y;
    feature retained;
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language kerml)
  (references
    (reference r0 (scope relative) (span (offset 79) (line 3) (column 15) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 79) (line 3) (column 15) (len 1)))))
    (reference r1 (scope relative) (span (offset 90) (line 3) (column 26) (len 3)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 90) (line 3) (column 26) (len 1))) (segment 1 (token "x") (name "x") (separator dot) (span (offset 92) (line 3) (column 28) (len 1)))))
    (reference r2 (scope relative) (span (offset 97) (line 3) (column 33) (len 3)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 97) (line 3) (column 33) (len 1))) (segment 1 (token "y") (name "y") (separator dot) (span (offset 99) (line 3) (column 35) (len 1)))))
  )
  (root (package (visibility none) (name "PayloadMultiplicity") (body brace (malformed (code "recovered_package_body_element") (found "flow f of [2] from a.x to b.y;") (span (offset 34) (line 2) (column 5) (len 30))) (flow-usage (kind flow) (visibility none) (declaration (declared (name "g") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (value none) (payloads (payload (of (span (offset 76) (line 3) (column 12) (len 2))) (feature (name none) (type (ref r0)) (conjugated false) (multiplicity (lower none) (upper (expression (span (offset 82) (line 3) (column 18) (len 1)) (integer 2))))))) (endpoints (from (connector-end (multiplicity none) (target (ref r1)))) (to (connector-end (multiplicity none) (target (ref r2))))))) (body (body semicolon))) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "retained") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)))))
)
~~~

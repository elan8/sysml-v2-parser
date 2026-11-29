# META
~~~sexpr
(snapshot (type recovery) (description "KerML type-body recovery stops after the malformed connector body and preserves both following binding members.") (name-language kerml))
~~~
# SOURCE
~~~sysml
package Connectors {
    class A {
        feature a : A;
        feature b : A;
        connector c1 from a to b;
        abstract connector c2 = c1;
        connector = c2 {
            end feature references a;
            end feature references b;
        }
        binding a = b;
        binding ab of a = b;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "connector_recovery_preserves_bindings.md"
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
  (name-language kerml)
  (references
    (reference r0 (scope relative) (span (offset 55) (line 3) (column 21) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 55) (line 3) (column 21) (len 1)))))
    (reference r1 (scope relative) (span (offset 78) (line 4) (column 21) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 78) (line 4) (column 21) (len 1)))))
    (reference r2 (scope relative) (span (offset 107) (line 5) (column 27) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 107) (line 5) (column 27) (len 1)))))
    (reference r3 (scope relative) (span (offset 112) (line 5) (column 32) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 112) (line 5) (column 32) (len 1)))))
    (reference r4 (scope relative) (span (offset 147) (line 6) (column 33) (len 2)) (segments (segment 0 (token "c1") (name "c1") (separator none) (span (offset 147) (line 6) (column 33) (len 2)))))
    (reference r5 (scope relative) (span (offset 171) (line 7) (column 21) (len 2)) (segments (segment 0 (token "c2") (name "c2") (separator none) (span (offset 171) (line 7) (column 21) (len 2)))))
    (reference r6 (scope relative) (span (offset 211) (line 8) (column 36) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 211) (line 8) (column 36) (len 1)))))
    (reference r7 (scope relative) (span (offset 249) (line 9) (column 36) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 249) (line 9) (column 36) (len 1)))))
    (reference r8 (scope relative) (span (offset 278) (line 11) (column 17) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 278) (line 11) (column 17) (len 1)))))
    (reference r9 (scope relative) (span (offset 282) (line 11) (column 21) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 282) (line 11) (column 21) (len 1)))))
    (reference r10 (scope relative) (span (offset 307) (line 12) (column 23) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 307) (line 12) (column 23) (len 1)))))
    (reference r11 (scope relative) (span (offset 311) (line 12) (column 27) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 311) (line 12) (column 27) (len 1)))))
  )
  (root (package (visibility none) (name "Connectors") (body brace (kerml-classifier (keyword class) (abstract false) (name "A") (multiplicity none) (specializes none) (conjugates none) (body brace (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "a") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "b") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r1))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (kerml-connector (visibility none) (member false) (all false) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name "c1") (short-name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (binary (from-keyword true) (from (connector-end (multiplicity none) (target (ref r2)))) (to (connector-end (multiplicity none) (target (ref r3))))) (body semicolon)) (kerml-connector (visibility none) (member false) (all false) (prefix (head basic) (direction none) (derived false) (abstract true) (portion none) (variability none) (metadata)) (name "c2") (short-name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (feature (value (feature-value (kind bind) (default false) (expression (expression (span (offset 147) (line 6) (column 33) (len 2)) (ref r4)))))) (body semicolon)) (kerml-connector (visibility none) (member false) (all false) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name none) (short-name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (feature (value (feature-value (kind bind) (default false) (expression (expression (span (offset 171) (line 7) (column 21) (len 2)) (ref r5)))))) (body brace (kerml-feature (prefix (head end) (constant false) (cross none) (metadata)) (kind feature) (member false) (all false) (name none) (specializations (reference-subsetting (relationship (kind references) (spelling keyword) (target (ref r6))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (kerml-feature (prefix (head end) (constant false) (cross none) (metadata)) (kind feature) (member false) (all false) (name none) (specializations (reference-subsetting (relationship (kind references) (spelling keyword) (target (ref r7))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)))) (binding (all false) (name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (inline-ends (pair (of false) (left (connector-end (multiplicity none) (target (ref r8)))) (right (connector-end (multiplicity none) (target (ref r9)))))) (body semicolon)) (binding (all false) (name "ab") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (inline-ends (pair (of true) (left (connector-end (multiplicity none) (target (ref r10)))) (right (connector-end (multiplicity none) (target (ref r11)))))) (body semicolon)))))))
)
~~~

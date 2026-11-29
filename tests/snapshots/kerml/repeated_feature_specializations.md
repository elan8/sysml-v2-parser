# META
~~~sexpr
(snapshot (type provenance) (description "KerML feature specializations retain authored clause order and keyword or operator spelling. A comma after a reference or cross subsetting is diagnosed and later valid declarations survive.") (name-language kerml))
~~~
# SOURCE
~~~sysml
package FeatureSpecializationClauses {
    feature repeatedReferences references first references second;
    feature combinedReferences references first, second;
    feature repeatedCrosses crosses first crosses second;
    feature combinedCrosses crosses first, second;
    feature interleaved references r1 => c1 ::> r2 crosses c2;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "repeated_feature_specializations.md"
    (diagnostics
      (diagnostic (code "recovered_package_body_element") (severity error) (category parseerror) (span (offset 110) (line 3) (column 5) (len 52)) (message "unexpected token in package body"))
      (diagnostic (code "recovery_cascade_suppressed") (severity warning) (category parseerror) (span (offset 110) (line 3) (column 5) (len 52)) (message "suppressed 1 cascading recovered diagnostic after earlier recovery errors"))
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
    (reference r0 (scope relative) (span (offset 81) (line 2) (column 43) (len 5)) (segments (segment 0 (token "first") (name "first") (separator none) (span (offset 81) (line 2) (column 43) (len 5)))))
    (reference r1 (scope relative) (span (offset 98) (line 2) (column 60) (len 6)) (segments (segment 0 (token "second") (name "second") (separator none) (span (offset 98) (line 2) (column 60) (len 6)))))
    (reference r2 (scope relative) (span (offset 199) (line 4) (column 37) (len 5)) (segments (segment 0 (token "first") (name "first") (separator none) (span (offset 199) (line 4) (column 37) (len 5)))))
    (reference r3 (scope relative) (span (offset 213) (line 4) (column 51) (len 6)) (segments (segment 0 (token "second") (name "second") (separator none) (span (offset 213) (line 4) (column 51) (len 6)))))
    (reference r4 (scope relative) (span (offset 307) (line 6) (column 36) (len 2)) (segments (segment 0 (token "r1") (name "r1") (separator none) (span (offset 307) (line 6) (column 36) (len 2)))))
    (reference r5 (scope relative) (span (offset 313) (line 6) (column 42) (len 2)) (segments (segment 0 (token "c1") (name "c1") (separator none) (span (offset 313) (line 6) (column 42) (len 2)))))
    (reference r6 (scope relative) (span (offset 320) (line 6) (column 49) (len 2)) (segments (segment 0 (token "r2") (name "r2") (separator none) (span (offset 320) (line 6) (column 49) (len 2)))))
    (reference r7 (scope relative) (span (offset 331) (line 6) (column 60) (len 2)) (segments (segment 0 (token "c2") (name "c2") (separator none) (span (offset 331) (line 6) (column 60) (len 2)))))
  )
  (root (package (visibility none) (name "FeatureSpecializationClauses") (body brace (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "repeatedReferences") (specializations (reference-subsetting (relationship (kind references) (spelling keyword) (target (ref r0)))) (reference-subsetting (relationship (kind references) (spelling keyword) (target (ref r1))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (malformed (code "recovered_package_body_element") (found "feature combinedReferences references first, second;") (span (offset 110) (line 3) (column 5) (len 52))) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "repeatedCrosses") (specializations (cross-subsetting (relationship (kind crosses) (spelling keyword) (target (ref r2)))) (cross-subsetting (relationship (kind crosses) (spelling keyword) (target (ref r3))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (malformed (code "recovered_package_body_element") (found "feature combinedCrosses crosses first, second;") (span (offset 225) (line 5) (column 5) (len 46))) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "interleaved") (specializations (reference-subsetting (relationship (kind references) (spelling keyword) (target (ref r4)))) (cross-subsetting (relationship (kind crosses) (spelling operator) (target (ref r5)))) (reference-subsetting (relationship (kind references) (spelling operator) (target (ref r6)))) (cross-subsetting (relationship (kind crosses) (spelling keyword) (target (ref r7))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)))))
)
~~~

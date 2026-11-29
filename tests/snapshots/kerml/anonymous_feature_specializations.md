# META
~~~sexpr
(snapshot (type semantic) (description "KerML anonymous feature subsetting and redefinition retain each relationship in nested type bodies.") (name-language kerml))
~~~
# SOURCE
~~~sysml
package AnonymousFeatures {
    classifier C {
        feature subsets f {
            feature redefines g;
        }
        feature 'subsets' : Class;
    }
    behavior Paint {
        step painting : FeatureWritePerformance [1] {
            in redefines onOccurrence : Product = objectToPaint {
                redefines startingAt : Product {
                    redefines accessedFeature : Boolean [1] subsets isDry;
                }
            }
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "anonymous_feature_specializations.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package AnonymousFeatures {
    classifier C {
        feature subsets f {
            feature redefines g;
        }
        feature 'subsets' : Class;
    }
    behavior Paint {
        step painting : FeatureWritePerformance[1] {
            in redefines onOccurrence : Product = objectToPaint {
                redefines startingAt : Product {
                    redefines accessedFeature : Boolean subsets isDry[1];
                }
            }
        }
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language kerml)
  (references
    (reference r0 (scope relative) (span (offset 71) (line 3) (column 25) (len 1)) (segments (segment 0 (token "f") (name "f") (separator none) (span (offset 71) (line 3) (column 25) (len 1)))))
    (reference r1 (scope relative) (span (offset 105) (line 4) (column 31) (len 1)) (segments (segment 0 (token "g") (name "g") (separator none) (span (offset 105) (line 4) (column 31) (len 1)))))
    (reference r2 (scope relative) (span (offset 146) (line 6) (column 29) (len 5)) (segments (segment 0 (token "Class") (name "Class") (separator none) (span (offset 146) (line 6) (column 29) (len 5)))))
    (reference r3 (scope relative) (span (offset 204) (line 9) (column 25) (len 23)) (segments (segment 0 (token "FeatureWritePerformance") (name "FeatureWritePerformance") (separator none) (span (offset 204) (line 9) (column 25) (len 23)))))
    (reference r4 (scope relative) (span (offset 259) (line 10) (column 26) (len 12)) (segments (segment 0 (token "onOccurrence") (name "onOccurrence") (separator none) (span (offset 259) (line 10) (column 26) (len 12)))))
    (reference r5 (scope relative) (span (offset 274) (line 10) (column 41) (len 7)) (segments (segment 0 (token "Product") (name "Product") (separator none) (span (offset 274) (line 10) (column 41) (len 7)))))
    (reference r6 (scope relative) (span (offset 284) (line 10) (column 51) (len 13)) (segments (segment 0 (token "objectToPaint") (name "objectToPaint") (separator none) (span (offset 284) (line 10) (column 51) (len 13)))))
    (reference r7 (scope relative) (span (offset 326) (line 11) (column 27) (len 10)) (segments (segment 0 (token "startingAt") (name "startingAt") (separator none) (span (offset 326) (line 11) (column 27) (len 10)))))
    (reference r8 (scope relative) (span (offset 339) (line 11) (column 40) (len 7)) (segments (segment 0 (token "Product") (name "Product") (separator none) (span (offset 339) (line 11) (column 40) (len 7)))))
    (reference r9 (scope relative) (span (offset 379) (line 12) (column 31) (len 15)) (segments (segment 0 (token "accessedFeature") (name "accessedFeature") (separator none) (span (offset 379) (line 12) (column 31) (len 15)))))
    (reference r10 (scope relative) (span (offset 397) (line 12) (column 49) (len 7)) (segments (segment 0 (token "Boolean") (name "Boolean") (separator none) (span (offset 397) (line 12) (column 49) (len 7)))))
    (reference r11 (scope relative) (span (offset 417) (line 12) (column 69) (len 5)) (segments (segment 0 (token "isDry") (name "isDry") (separator none) (span (offset 417) (line 12) (column 69) (len 5)))))
  )
  (root (package (visibility none) (name "AnonymousFeatures") (body brace (kerml-classifier (keyword classifier) (abstract false) (name "C") (multiplicity none) (specializes none) (conjugates none) (body brace (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name none) (specializations (subsetting (relationship (kind subsets) (implied false) (targets (ref r0))) (value none))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body brace (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name none) (specializations (redefinition (relationship (kind redefines) (implied false) (targets (ref r1))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)))) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "subsets") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)))) (kerml-classifier (keyword behavior) (abstract false) (name "Paint") (multiplicity none) (specializes none) (conjugates none) (body brace (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind step) (member false) (all false) (name "painting") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3))))) (multiplicity (lower none) (upper (expression (span (offset 229) (line 9) (column 50) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body brace (kerml-feature (prefix (head basic) (direction in) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind none) (member false) (all false) (name none) (specializations (redefinition (relationship (kind redefines) (implied false) (targets (ref r4)))) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r5))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 284) (line 10) (column 51) (len 13)) (ref r6))))) (body brace (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind none) (member false) (all false) (name none) (specializations (redefinition (relationship (kind redefines) (implied false) (targets (ref r7)))) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r8))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body brace (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind none) (member false) (all false) (name none) (specializations (redefinition (relationship (kind redefines) (implied false) (targets (ref r9)))) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r10)))) (subsetting (relationship (kind subsets) (implied false) (targets (ref r11))) (value none))) (multiplicity (lower none) (upper (expression (span (offset 406) (line 12) (column 58) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)))))))))))))
)
~~~

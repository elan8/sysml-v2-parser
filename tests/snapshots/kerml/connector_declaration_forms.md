# META
~~~sexpr
(snapshot (type semantic) (description "KerML connector declarations retain the feature prefix, optional value, binary or parenthesized ends, and owning type-body grammar.") (name-language kerml))
~~~
# SOURCE
~~~sysml
package Connectors {
    behavior Pictures {
        succession flow exposure[1] of Exposure from step1.xrsl to step2.xsf;
        succession first startShot then operated;
    }
    classifier Holder {
        abstract connector c2 = c1;
        connector = c2 {
            end feature references a;
            end feature references b;
        }
        var connector drive from engine to transmission;
        member connector snapshots featured by Car_snapshots from engine to transmission;
        connector a to b;
        connector (a, b);
        binding typedLink : AS of a = b;
        succession {
            end feature references a;
            end feature references b;
        }
        private connector selection : ProductSelection ([1] cart ::> myCart, products, account references myAccount);
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "connector_declaration_forms.md"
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
    (reference r0 (scope relative) (span (offset 84) (line 3) (column 40) (len 8)) (segments (segment 0 (token "Exposure") (name "Exposure") (separator none) (span (offset 84) (line 3) (column 40) (len 8)))))
    (reference r1 (scope relative) (span (offset 98) (line 3) (column 54) (len 10)) (segments (segment 0 (token "step1") (name "step1") (separator none) (span (offset 98) (line 3) (column 54) (len 5))) (segment 1 (token "xrsl") (name "xrsl") (separator dot) (span (offset 104) (line 3) (column 60) (len 4)))))
    (reference r2 (scope relative) (span (offset 112) (line 3) (column 68) (len 9)) (segments (segment 0 (token "step2") (name "step2") (separator none) (span (offset 112) (line 3) (column 68) (len 5))) (segment 1 (token "xsf") (name "xsf") (separator dot) (span (offset 118) (line 3) (column 74) (len 3)))))
    (reference r3 (scope relative) (span (offset 148) (line 4) (column 26) (len 9)) (segments (segment 0 (token "startShot") (name "startShot") (separator none) (span (offset 148) (line 4) (column 26) (len 9)))))
    (reference r4 (scope relative) (span (offset 163) (line 4) (column 41) (len 8)) (segments (segment 0 (token "operated") (name "operated") (separator none) (span (offset 163) (line 4) (column 41) (len 8)))))
    (reference r5 (scope relative) (span (offset 235) (line 7) (column 33) (len 2)) (segments (segment 0 (token "c1") (name "c1") (separator none) (span (offset 235) (line 7) (column 33) (len 2)))))
    (reference r6 (scope relative) (span (offset 259) (line 8) (column 21) (len 2)) (segments (segment 0 (token "c2") (name "c2") (separator none) (span (offset 259) (line 8) (column 21) (len 2)))))
    (reference r7 (scope relative) (span (offset 299) (line 9) (column 36) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 299) (line 9) (column 36) (len 1)))))
    (reference r8 (scope relative) (span (offset 337) (line 10) (column 36) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 337) (line 10) (column 36) (len 1)))))
    (reference r9 (scope relative) (span (offset 383) (line 12) (column 34) (len 6)) (segments (segment 0 (token "engine") (name "engine") (separator none) (span (offset 383) (line 12) (column 34) (len 6)))))
    (reference r10 (scope relative) (span (offset 393) (line 12) (column 44) (len 12)) (segments (segment 0 (token "transmission") (name "transmission") (separator none) (span (offset 393) (line 12) (column 44) (len 12)))))
    (reference r11 (scope relative) (span (offset 454) (line 13) (column 48) (len 13)) (segments (segment 0 (token "Car_snapshots") (name "Car_snapshots") (separator none) (span (offset 454) (line 13) (column 48) (len 13)))))
    (reference r12 (scope relative) (span (offset 473) (line 13) (column 67) (len 6)) (segments (segment 0 (token "engine") (name "engine") (separator none) (span (offset 473) (line 13) (column 67) (len 6)))))
    (reference r13 (scope relative) (span (offset 483) (line 13) (column 77) (len 12)) (segments (segment 0 (token "transmission") (name "transmission") (separator none) (span (offset 483) (line 13) (column 77) (len 12)))))
    (reference r14 (scope relative) (span (offset 515) (line 14) (column 19) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 515) (line 14) (column 19) (len 1)))))
    (reference r15 (scope relative) (span (offset 520) (line 14) (column 24) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 520) (line 14) (column 24) (len 1)))))
    (reference r16 (scope relative) (span (offset 542) (line 15) (column 20) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 542) (line 15) (column 20) (len 1)))))
    (reference r17 (scope relative) (span (offset 545) (line 15) (column 23) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 545) (line 15) (column 23) (len 1)))))
    (reference r18 (scope relative) (span (offset 577) (line 16) (column 29) (len 2)) (segments (segment 0 (token "AS") (name "AS") (separator none) (span (offset 577) (line 16) (column 29) (len 2)))))
    (reference r19 (scope relative) (span (offset 583) (line 16) (column 35) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 583) (line 16) (column 35) (len 1)))))
    (reference r20 (scope relative) (span (offset 587) (line 16) (column 39) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 587) (line 16) (column 39) (len 1)))))
    (reference r21 (scope relative) (span (offset 646) (line 18) (column 36) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 646) (line 18) (column 36) (len 1)))))
    (reference r22 (scope relative) (span (offset 684) (line 19) (column 36) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 684) (line 19) (column 36) (len 1)))))
    (reference r23 (scope relative) (span (offset 735) (line 21) (column 39) (len 16)) (segments (segment 0 (token "ProductSelection") (name "ProductSelection") (separator none) (span (offset 735) (line 21) (column 39) (len 16)))))
    (reference r24 (scope relative) (span (offset 766) (line 21) (column 70) (len 6)) (segments (segment 0 (token "myCart") (name "myCart") (separator none) (span (offset 766) (line 21) (column 70) (len 6)))))
    (reference r25 (scope relative) (span (offset 774) (line 21) (column 78) (len 8)) (segments (segment 0 (token "products") (name "products") (separator none) (span (offset 774) (line 21) (column 78) (len 8)))))
    (reference r26 (scope relative) (span (offset 803) (line 21) (column 107) (len 9)) (segments (segment 0 (token "myAccount") (name "myAccount") (separator none) (span (offset 803) (line 21) (column 107) (len 9)))))
  )
  (root (package (visibility none) (name "Connectors") (body brace (kerml-classifier (keyword behavior) (abstract false) (name "Pictures") (multiplicity none) (specializes none) (conjugates none) (body brace (flow-usage (kind succession-flow) (visibility none) (declaration (declared (name "exposure") (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 78) (line 3) (column 34) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (value none) (payloads (payload (of (span (offset 81) (line 3) (column 37) (len 2))) (feature (name none) (type (ref r0)) (conjugated false) (multiplicity none)))) (endpoints (from (connector-end (multiplicity none) (target (ref r1)))) (to (connector-end (multiplicity none) (target (ref r2))))))) (body (body semicolon))) (kerml-succession (visibility none) (all false) (name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (inline-ends (pair (first-keyword true) (first (connector-end (multiplicity none) (target (ref r3)))) (then (connector-end (multiplicity none) (target (ref r4)))))) (body semicolon)))) (kerml-classifier (keyword classifier) (abstract false) (name "Holder") (multiplicity none) (specializes none) (conjugates none) (body brace (kerml-connector (visibility none) (member false) (all false) (prefix (head basic) (direction none) (derived false) (abstract true) (portion none) (variability none) (metadata)) (name "c2") (short-name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (feature (value (feature-value (kind bind) (default false) (expression (expression (span (offset 235) (line 7) (column 33) (len 2)) (ref r5)))))) (body semicolon)) (kerml-connector (visibility none) (member false) (all false) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name none) (short-name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (feature (value (feature-value (kind bind) (default false) (expression (expression (span (offset 259) (line 8) (column 21) (len 2)) (ref r6)))))) (body brace (kerml-feature (prefix (head end) (constant false) (cross none) (metadata)) (kind feature) (member false) (all false) (name none) (specializations (reference-subsetting (relationship (kind references) (spelling keyword) (target (ref r7))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (kerml-feature (prefix (head end) (constant false) (cross none) (metadata)) (kind feature) (member false) (all false) (name none) (specializations (reference-subsetting (relationship (kind references) (spelling keyword) (target (ref r8))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)))) (kerml-connector (visibility none) (member false) (all false) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability var) (metadata)) (name "drive") (short-name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (binary (from-keyword true) (from (connector-end (multiplicity none) (target (ref r9)))) (to (connector-end (multiplicity none) (target (ref r10))))) (body semicolon)) (kerml-connector (visibility none) (member true) (all false) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name "snapshots") (short-name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships (featured-by (ref r11))) (binary (from-keyword true) (from (connector-end (multiplicity none) (target (ref r12)))) (to (connector-end (multiplicity none) (target (ref r13))))) (body semicolon)) (kerml-connector (visibility none) (member false) (all false) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name none) (short-name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (binary (from-keyword false) (from (connector-end (multiplicity none) (target (ref r14)))) (to (connector-end (multiplicity none) (target (ref r15))))) (body semicolon)) (kerml-connector (visibility none) (member false) (all false) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name none) (short-name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (nary (connector-end (multiplicity none) (target (ref r16))) (connector-end (multiplicity none) (target (ref r17)))) (body semicolon)) (binding (all false) (name "typedLink") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r18))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (inline-ends (pair (of true) (left (connector-end (multiplicity none) (target (ref r19)))) (right (connector-end (multiplicity none) (target (ref r20)))))) (body semicolon)) (kerml-succession (visibility none) (all false) (name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (inline-ends none) (body brace (kerml-feature (prefix (head end) (constant false) (cross none) (metadata)) (kind feature) (member false) (all false) (name none) (specializations (reference-subsetting (relationship (kind references) (spelling keyword) (target (ref r21))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (kerml-feature (prefix (head end) (constant false) (cross none) (metadata)) (kind feature) (member false) (all false) (name none) (specializations (reference-subsetting (relationship (kind references) (spelling keyword) (target (ref r22))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)))) (kerml-connector (visibility private) (member false) (all false) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name "selection") (short-name none) (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r23))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (nary (connector-end (multiplicity (lower none) (upper (expression (span (offset 754) (line 21) (column 58) (len 1)) (integer 1)))) (declared-name "cart") (operator ::>) (target (ref r24))) (connector-end (multiplicity none) (target (ref r25))) (connector-end (multiplicity none) (declared-name "account") (operator references) (target (ref r26)))) (body semicolon)))))))
)
~~~

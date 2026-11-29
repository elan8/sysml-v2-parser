# META
~~~sexpr
(snapshot (type semantic) (description "KerML connector with 'all' keyword (stdlib patterns from OccurrenceFunctions/TransitionPerformances)") (name-language kerml))
~~~
# SOURCE
~~~sysml
package ConnectorAll {
    connector all during: HappensDuring from self to occ;
    connector all guardConstraint: TPCGuardConstraint[*] from transitionLink to guard;
    connector all x from a to b;
    connector all from a to b;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "connector_all.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package ConnectorAll {
    connector all during : HappensDuring from self to occ;
    connector all guardConstraint : TPCGuardConstraint[*] from transitionLink to guard;
    connector all x from a to b;
    connector all from a to b;
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language kerml)
  (references
    (reference r0 (scope relative) (span (offset 49) (line 2) (column 27) (len 13)) (segments (segment 0 (token "HappensDuring") (name "HappensDuring") (separator none) (span (offset 49) (line 2) (column 27) (len 13)))))
    (reference r1 (scope relative) (span (offset 68) (line 2) (column 46) (len 4)) (segments (segment 0 (token "self") (name "self") (separator none) (span (offset 68) (line 2) (column 46) (len 4)))))
    (reference r2 (scope relative) (span (offset 76) (line 2) (column 54) (len 3)) (segments (segment 0 (token "occ") (name "occ") (separator none) (span (offset 76) (line 2) (column 54) (len 3)))))
    (reference r3 (scope relative) (span (offset 116) (line 3) (column 36) (len 18)) (segments (segment 0 (token "TPCGuardConstraint") (name "TPCGuardConstraint") (separator none) (span (offset 116) (line 3) (column 36) (len 18)))))
    (reference r4 (scope relative) (span (offset 143) (line 3) (column 63) (len 14)) (segments (segment 0 (token "transitionLink") (name "transitionLink") (separator none) (span (offset 143) (line 3) (column 63) (len 14)))))
    (reference r5 (scope relative) (span (offset 161) (line 3) (column 81) (len 5)) (segments (segment 0 (token "guard") (name "guard") (separator none) (span (offset 161) (line 3) (column 81) (len 5)))))
    (reference r6 (scope relative) (span (offset 193) (line 4) (column 26) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 193) (line 4) (column 26) (len 1)))))
    (reference r7 (scope relative) (span (offset 198) (line 4) (column 31) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 198) (line 4) (column 31) (len 1)))))
    (reference r8 (scope relative) (span (offset 224) (line 5) (column 24) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 224) (line 5) (column 24) (len 1)))))
    (reference r9 (scope relative) (span (offset 229) (line 5) (column 29) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 229) (line 5) (column 29) (len 1)))))
  )
  (root (package (visibility none) (name "ConnectorAll") (body brace (kerml-connector (visibility none) (member false) (all true) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name "during") (short-name none) (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (binary (from-keyword true) (from (connector-end (multiplicity none) (target (ref r1)))) (to (connector-end (multiplicity none) (target (ref r2))))) (body semicolon)) (kerml-connector (visibility none) (member false) (all true) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name "guardConstraint") (short-name none) (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3))))) (multiplicity (lower none) (upper (expression (span (offset 135) (line 3) (column 55) (len 1)) (infinity)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (binary (from-keyword true) (from (connector-end (multiplicity none) (target (ref r4)))) (to (connector-end (multiplicity none) (target (ref r5))))) (body semicolon)) (kerml-connector (visibility none) (member false) (all true) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name "x") (short-name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (binary (from-keyword true) (from (connector-end (multiplicity none) (target (ref r6)))) (to (connector-end (multiplicity none) (target (ref r7))))) (body semicolon)) (kerml-connector (visibility none) (member false) (all true) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name none) (short-name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (binary (from-keyword true) (from (connector-end (multiplicity none) (target (ref r8)))) (to (connector-end (multiplicity none) (target (ref r9))))) (body semicolon)))))
)
~~~

# META
~~~sexpr
(snapshot (type semantic) (description "KerML infix classification test `@` and metaclassification test `@@` parse, project and round-trip in KerML documents. `part` is not a KerML keyword, so the unquoted `Pkg::part @@ M` operand and the operand-less `@Pkg::part` target are valid here (they are recovered in SysML), and `x == x @@ M` groups as an `==` binary-op whose right side is the meta-classification. DIAGNOSTICS must be empty.") (name-language kerml))
~~~
# SOURCE
~~~sysml
package KermlClassificationOperators {
    classifier A;
    metaclass M;
    package Pkg {
        classifier part;
    }
    feature x : A;
    classifier Probe {
        feature c = x @ A;
        feature m = x @@ M;
        feature r = Pkg::part @@ M;
        feature t = @Pkg::part;
        feature g = x == x @@ M;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "classification_and_metaclassification_operators.md"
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
    (reference r0 (scope relative) (span (offset 139) (line 7) (column 17) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 139) (line 7) (column 17) (len 1)))))
    (reference r1 (scope relative) (span (offset 185) (line 9) (column 21) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 185) (line 9) (column 21) (len 1)))))
    (reference r2 (scope relative) (span (offset 189) (line 9) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 189) (line 9) (column 25) (len 1)))))
    (reference r3 (scope relative) (span (offset 212) (line 10) (column 21) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 212) (line 10) (column 21) (len 1)))))
    (reference r4 (scope relative) (span (offset 217) (line 10) (column 26) (len 1)) (segments (segment 0 (token "M") (name "M") (separator none) (span (offset 217) (line 10) (column 26) (len 1)))))
    (reference r5 (scope relative) (span (offset 240) (line 11) (column 21) (len 9)) (segments (segment 0 (token "Pkg") (name "Pkg") (separator none) (span (offset 240) (line 11) (column 21) (len 3))) (segment 1 (token "part") (name "part") (separator colon-colon) (span (offset 245) (line 11) (column 26) (len 4)))))
    (reference r6 (scope relative) (span (offset 253) (line 11) (column 34) (len 1)) (segments (segment 0 (token "M") (name "M") (separator none) (span (offset 253) (line 11) (column 34) (len 1)))))
    (reference r7 (scope relative) (span (offset 277) (line 12) (column 22) (len 9)) (segments (segment 0 (token "Pkg") (name "Pkg") (separator none) (span (offset 277) (line 12) (column 22) (len 3))) (segment 1 (token "part") (name "part") (separator colon-colon) (span (offset 282) (line 12) (column 27) (len 4)))))
    (reference r8 (scope relative) (span (offset 308) (line 13) (column 21) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 308) (line 13) (column 21) (len 1)))))
    (reference r9 (scope relative) (span (offset 313) (line 13) (column 26) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 313) (line 13) (column 26) (len 1)))))
    (reference r10 (scope relative) (span (offset 318) (line 13) (column 31) (len 1)) (segments (segment 0 (token "M") (name "M") (separator none) (span (offset 318) (line 13) (column 31) (len 1)))))
  )
  (root (package (visibility none) (name "KermlClassificationOperators") (body brace (kerml-classifier (keyword classifier) (abstract false) (name "A") (multiplicity none) (specializes none) (conjugates none) (body semicolon)) (kerml-classifier (keyword metaclass) (abstract false) (name "M") (multiplicity none) (specializes none) (conjugates none) (body semicolon)) (package (visibility none) (name "Pkg") (body brace (kerml-classifier (keyword classifier) (abstract false) (name "part") (multiplicity none) (specializes none) (conjugates none) (body semicolon)))) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "x") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (kerml-classifier (keyword classifier) (abstract false) (name "Probe") (multiplicity none) (specializes none) (conjugates none) (body brace (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "c") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 185) (line 9) (column 21) (len 5)) (type-check (kind @) (operand (expression (span (offset 185) (line 9) (column 21) (len 1)) (ref r1))) (type (ref r2))))))) (body semicolon)) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "m") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 212) (line 10) (column 21) (len 6)) (meta-classification (operand (ref r3)) (metaclass (ref r4))))))) (body semicolon)) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "r") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 240) (line 11) (column 21) (len 14)) (meta-classification (operand (ref r5)) (metaclass (ref r6))))))) (body semicolon)) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "t") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 276) (line 12) (column 21) (len 10)) (type-check (kind @) (operand none) (type (ref r7))))))) (body semicolon)) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "g") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 308) (line 13) (column 21) (len 11)) (binary (operator "==") (left (expression (span (offset 308) (line 13) (column 21) (len 1)) (ref r8))) (right (expression (span (offset 313) (line 13) (column 26) (len 6)) (meta-classification (operand (ref r9)) (metaclass (ref r10)))))))))) (body semicolon)))))))
)
~~~

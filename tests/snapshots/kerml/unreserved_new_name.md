# META
~~~sexpr
(snapshot (type semantic) (description "The 2026-05 KerML RESERVED_KEYWORD production still omits `new`, although KerML ConstructorExpression uses it, so an unquoted KerML `new` declaration name stays valid and sits beside a constructor expression without diagnostics.") (name-language kerml))
~~~
# SOURCE
~~~sysml
package NewName {
    class A;
    feature new : A;
    feature a : A = new A();
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "unreserved_new_name.md"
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
    (reference r0 (scope relative) (span (offset 49) (line 3) (column 19) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 49) (line 3) (column 19) (len 1)))))
    (reference r1 (scope relative) (span (offset 68) (line 4) (column 17) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 68) (line 4) (column 17) (len 1)))))
    (reference r2 (scope relative) (span (offset 76) (line 4) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 76) (line 4) (column 25) (len 1)))))
  )
  (root (package (visibility none) (name "NewName") (body brace (kerml-classifier (keyword class) (abstract false) (name "A") (multiplicity none) (specializes none) (conjugates none) (body semicolon)) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "new") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "a") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r1))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 72) (line 4) (column 21) (len 7)) (constructor (type (ref r2)) (arguments)))))) (body semicolon)))))
)
~~~

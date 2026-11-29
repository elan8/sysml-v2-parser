# META
~~~sexpr
(snapshot (type recovery) (description "A malformed KerML n-ary connector stays in its type body and recovery resumes at the following prefixed connector.") (name-language kerml))
~~~
# SOURCE
~~~sysml
classifier Holder {
    connector malformed (a, , b);
    var connector drive from engine to transmission;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "connector_declaration_forms_recovery.md"
    (diagnostics
      (diagnostic (code "recovered_calc_body_element") (severity error) (category parseerror) (span (offset 24) (line 2) (column 5) (len 34)) (message "unexpected token in calc body"))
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
    (reference r0 (scope relative) (span (offset 83) (line 3) (column 30) (len 6)) (segments (segment 0 (token "engine") (name "engine") (separator none) (span (offset 83) (line 3) (column 30) (len 6)))))
    (reference r1 (scope relative) (span (offset 93) (line 3) (column 40) (len 12)) (segments (segment 0 (token "transmission") (name "transmission") (separator none) (span (offset 93) (line 3) (column 40) (len 12)))))
  )
  (root (kerml-classifier (keyword classifier) (abstract false) (name "Holder") (multiplicity none) (specializes none) (conjugates none) (body brace (malformed (code "recovered_calc_body_element") (found "connector malformed (a, , b);") (span (offset 24) (line 2) (column 5) (len 34))) (kerml-connector (visibility none) (member false) (all false) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability var) (metadata)) (name "drive") (short-name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (binary (from-keyword true) (from (connector-end (multiplicity none) (target (ref r0)))) (to (connector-end (multiplicity none) (target (ref r1))))) (body semicolon)))))
)
~~~

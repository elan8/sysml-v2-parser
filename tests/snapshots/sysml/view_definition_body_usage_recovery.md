# META
~~~sexpr
(snapshot (type recovery) (description "Malformed definition-body members in views recover before a visibility-prefixed item and an anonymous redefinition."))
~~~
# SOURCE
~~~sysml
package Documents {
    view def Broken {
        part missing : ;
        private item later;
    }
    view document : Broken {
        item missing : ;
        :>> heading = "Recovered";
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "view_definition_body_usage_recovery.md"
    (diagnostics
      (diagnostic (code "missing_type_reference") (severity error) (category parseerror) (span (offset 50) (line 3) (column 9) (len 25)) (message "expected part type after ':'"))
      (diagnostic (code "recovered_view_body_element") (severity error) (category parseerror) (span (offset 138) (line 7) (column 9) (len 25)) (message "unexpected token in view body"))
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
    (reference r0 (scope relative) (span (offset 121) (line 6) (column 21) (len 6)) (segments (segment 0 (token "Broken") (name "Broken") (separator none) (span (offset 121) (line 6) (column 21) (len 6)))))
    (reference r1 (scope relative) (span (offset 167) (line 8) (column 13) (len 7)) (segments (segment 0 (token "heading") (name "heading") (separator none) (span (offset 167) (line 8) (column 13) (len 7)))))
  )
  (root (package (visibility none) (name "Documents") (body brace (view-def (name "Broken") (short-name none) (modifiers) (specializes none) (body brace (malformed (code "missing_type_reference") (found "part missing : ;") (span (offset 50) (line 3) (column 9) (len 25))) (item-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration "later") (short-name none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body semicolon)))) (view (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "document") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (references none) (crosses none) (redefines none) (value none) (body brace (malformed (code "recovered_view_body_element") (found "item missing : ;") (span (offset 138) (line 7) (column 9) (len 25))) (default-reference-usage (prefix (direction none) (derived false) (variance none) (constant false)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r1)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 177) (line 8) (column 23) (len 11)) (string "Recovered"))))) (body semicolon)))))))
)
~~~

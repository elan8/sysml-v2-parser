# META
~~~sexpr
(snapshot (type recovery) (description "ActionBody is mandatory after the UsageDeclaration, so a decide declaration that runs into the next line without a semicolon or braces reports a missing semicolon, and the merge on the next line keeps its typed shape."))
~~~
# SOURCE
~~~sysml
package ControlNodeMissingBody {
    action def B {
        decide <'d1'> d1
        merge m2;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_recovery_missing_body.md"
    (diagnostics
      (diagnostic (code "missing_semicolon") (severity error) (category parseerror) (span (offset 60) (line 3) (column 9) (len 25)) (message "missing semicolon before next declaration"))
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
  )
  (root (package (visibility none) (name "ControlNodeMissingBody") (body brace (action-def (name "B") (modifiers) (specializes none) (body brace (malformed (code "missing_semicolon") (found "decide <'d1'> d1") (span (offset 60) (line 3) (column 9) (len 25))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m2") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 93) (line 4) (column 17) (len 1))))))))))
)
~~~

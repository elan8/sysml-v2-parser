# META
~~~sexpr
(snapshot (type recovery) (description "An unnamed package in an action body remains a malformed member before a visibility-prefixed library package and a later action."))
~~~
# SOURCE
~~~sysml
action def Broken {
    private package ;
    protected library package Details;
    action later;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "nested_package_members_recovery.md"
    (diagnostics
      (diagnostic (code "recovered_action_body_element") (severity error) (category parseerror) (span (offset 24) (line 2) (column 5) (len 22)) (message "unexpected token in action body"))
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
  (root (action-def (name "Broken") (modifiers) (specializes none) (body brace (malformed (code "recovered_action_body_element") (found "private package ;") (span (offset 24) (line 2) (column 5) (len 22))) (library-package (visibility protected) (name "Details") (standard false) (body semicolon)) (action-usage (keyword action) (name "later") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)))))
)
~~~

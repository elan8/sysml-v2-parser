# META
~~~sexpr
(snapshot (type recovery) (description "A missing connector end preserves the malformed member and the valid connector after it."))
~~~
# SOURCE
~~~sysml
package BrokenConnections {
    connect (input, , output);
    connect (input, output);
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "standalone_nary_connectors_recovery.md"
    (diagnostics
      (diagnostic (code "recovered_package_body_element") (severity error) (category parseerror) (span (offset 32) (line 2) (column 5) (len 26)) (message "unexpected token in package body"))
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
    (reference r0 (scope relative) (span (offset 72) (line 3) (column 14) (len 5)) (segments (segment 0 (token "input") (name "input") (separator none) (span (offset 72) (line 3) (column 14) (len 5)))))
    (reference r1 (scope relative) (span (offset 79) (line 3) (column 21) (len 6)) (segments (segment 0 (token "output") (name "output") (separator none) (span (offset 79) (line 3) (column 21) (len 6)))))
  )
  (root (package (visibility none) (name "BrokenConnections") (body brace (malformed (code "recovered_package_body_element") (found "connect (input, , output);") (span (offset 32) (line 2) (column 5) (len 26))) (connect (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (visibility none) (nary (end (expression (span (offset 72) (line 3) (column 14) (len 5)) (ref r0))) (end (expression (span (offset 79) (line 3) (column 21) (len 6)) (ref r1)))) (body semicolon) (subsets none) (redefines none)))))
)
~~~

# META
~~~sexpr
(snapshot (type recovery) (description "Comma-separated targets are invalid for reference and cross subsetting, and recovery retains the following valid member."))
~~~
# SOURCE
~~~sysml
package Subsettings {
    part invalidReference references first, second;
    part invalidCross => first, second;
    protected part later ::> Root::primary references Root::fallback;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "single_target_subsetting_recovery.md"
    (diagnostics
      (diagnostic (code "recovered_package_body_element") (severity error) (category parseerror) (span (offset 26) (line 2) (column 5) (len 47)) (message "unexpected token in package body"))
      (diagnostic (code "recovery_cascade_suppressed") (severity warning) (category parseerror) (span (offset 26) (line 2) (column 5) (len 47)) (message "suppressed 1 cascading recovered diagnostic after earlier recovery errors"))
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
    (reference r0 (scope relative) (span (offset 143) (line 4) (column 30) (len 13)) (segments (segment 0 (token "Root") (name "Root") (separator none) (span (offset 143) (line 4) (column 30) (len 4))) (segment 1 (token "primary") (name "primary") (separator colon-colon) (span (offset 149) (line 4) (column 36) (len 7)))))
    (reference r1 (scope relative) (span (offset 168) (line 4) (column 55) (len 14)) (segments (segment 0 (token "Root") (name "Root") (separator none) (span (offset 168) (line 4) (column 55) (len 4))) (segment 1 (token "fallback") (name "fallback") (separator colon-colon) (span (offset 174) (line 4) (column 61) (len 8)))))
  )
  (root (package (visibility none) (name "Subsettings") (body brace (malformed (code "recovered_package_body_element") (found "part invalidReference references first, second;") (span (offset 26) (line 2) (column 5) (len 47))) (malformed (code "recovered_package_body_element") (found "part invalidCross => first, second;") (span (offset 78) (line 3) (column 5) (len 35))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "later") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references (relationship (kind references) (spelling operator) (target (ref r0))) (relationship (kind references) (spelling keyword) (target (ref r1)))) (crosses none) (intersects none) (value none) (body semicolon)))))
)
~~~

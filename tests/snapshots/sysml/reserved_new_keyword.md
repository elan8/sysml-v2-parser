# META
~~~sexpr
(snapshot (type malformed) (description "The 2026-05 SysML RESERVED_KEYWORD production adds `new`, the keyword of the inherited KerML ConstructorExpression. An unquoted `new` declaration or short name reports the reserved-name diagnostic and keeps the exact token, while quoted `'new'` names, constructor expressions and later siblings stay valid.") (name-language sysml))
~~~
# SOURCE
~~~sysml
package NewKeyword {
    part def A;
    part new : A;
    part def B {
        attribute new;
        attribute kept;
    }
    part <new> shortNamed : A;
    part 'new' : A;
    part <'new'> quotedShort : A;
    part a : A = new A();
    item b = new A(1, 2);
    part retained : A;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "reserved_new_keyword.md"
    (diagnostics
      (diagnostic (code "reserved_declaration_name") (severity error) (category parseerror) (span (offset 46) (line 3) (column 10) (len 3)) (message "a reserved keyword cannot be an unquoted declaration name"))
      (diagnostic (code "reserved_declaration_name") (severity error) (category parseerror) (span (offset 90) (line 5) (column 19) (len 3)) (message "a reserved keyword cannot be an unquoted declaration name"))
      (diagnostic (code "reserved_declaration_name") (severity error) (category parseerror) (span (offset 135) (line 8) (column 11) (len 3)) (message "a reserved keyword cannot be an unquoted declaration name"))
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
    (reference r0 (scope relative) (span (offset 52) (line 3) (column 16) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 52) (line 3) (column 16) (len 1)))))
    (reference r1 (scope relative) (span (offset 153) (line 8) (column 29) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 153) (line 8) (column 29) (len 1)))))
    (reference r2 (scope relative) (span (offset 173) (line 9) (column 18) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 173) (line 9) (column 18) (len 1)))))
    (reference r3 (scope relative) (span (offset 207) (line 10) (column 32) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 207) (line 10) (column 32) (len 1)))))
    (reference r4 (scope relative) (span (offset 223) (line 11) (column 14) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 223) (line 11) (column 14) (len 1)))))
    (reference r5 (scope relative) (span (offset 231) (line 11) (column 22) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 231) (line 11) (column 22) (len 1)))))
    (reference r6 (scope relative) (span (offset 253) (line 12) (column 18) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 253) (line 12) (column 18) (len 1)))))
    (reference r7 (scope relative) (span (offset 282) (line 13) (column 21) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 282) (line 13) (column 21) (len 1)))))
  )
  (root (package (visibility none) (name "NewKeyword") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name (invalid-name (reason reserved-keyword) (token "new") (span (offset 46) (line 3) (column 10) (len 3)))) (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-def (name "B") (modifiers) (body brace (attribute-usage (declaration-name (invalid-name (reason reserved-keyword) (token "new") (span (offset 90) (line 5) (column 19) (len 3)))) (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (attribute-usage (declaration-name "kept") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "shortNamed") (short-name (invalid-name (reason reserved-keyword) (token "new") (span (offset 135) (line 8) (column 11) (len 3)))) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r1)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "new") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "quotedShort") (short-name "new") (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "a") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 227) (line 11) (column 18) (len 7)) (constructor (type (ref r5)) (arguments)))))) (body semicolon)) (item-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration "b") (short-name none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 249) (line 12) (column 14) (len 11)) (constructor (type (ref r6)) (arguments (argument (parameter none) (value (expression (span (offset 255) (line 12) (column 20) (len 1)) (integer 1)))) (argument (parameter none) (value (expression (span (offset 258) (line 12) (column 23) (len 1)) (integer 2)))))))))) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "retained") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r7)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))
)
~~~

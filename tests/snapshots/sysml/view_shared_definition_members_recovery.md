# META
~~~sexpr
(snapshot (type recovery) (description "Malformed nested usage preserves the following prefixed shared view member and a view-specific member."))
~~~
# SOURCE
~~~sysml
package Documents {
    view def DetailedDocument {
        port missing : ;
        protected package Following;
        actor outsideScope;
        render Renderings::plain;
    }
    view document : DetailedDocument {
        connection malformed connect (source, , target);
        private import Model::*;
        then package WrongTarget;
        expose Model::items::*;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "view_shared_definition_members_recovery.md"
    (diagnostics
      (diagnostic (code "missing_type_reference") (severity error) (category parseerror) (span (offset 60) (line 3) (column 9) (len 25)) (message "expected port type after ':'"))
      (diagnostic (code "unexpected_keyword_in_scope") (severity error) (category parseerror) (span (offset 122) (line 5) (column 9) (len 28)) (message "unexpected keyword `actor` in view definition body"))
      (diagnostic (code "recovered_view_body_element") (severity error) (category parseerror) (span (offset 229) (line 9) (column 9) (len 57)) (message "unexpected token in view body"))
      (diagnostic (code "recovery_cascade_suppressed") (severity warning) (category parseerror) (span (offset 229) (line 9) (column 9) (len 57)) (message "suppressed 1 cascading recovered diagnostic after earlier recovery errors"))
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
    (reference r0 (scope relative) (span (offset 157) (line 6) (column 16) (len 17)) (segments (segment 0 (token "Renderings") (name "Renderings") (separator none) (span (offset 157) (line 6) (column 16) (len 10))) (segment 1 (token "plain") (name "plain") (separator colon-colon) (span (offset 169) (line 6) (column 28) (len 5)))))
    (reference r1 (scope relative) (span (offset 202) (line 8) (column 21) (len 16)) (segments (segment 0 (token "DetailedDocument") (name "DetailedDocument") (separator none) (span (offset 202) (line 8) (column 21) (len 16)))))
    (reference r2 (scope relative) (span (offset 301) (line 10) (column 24) (len 5)) (segments (segment 0 (token "Model") (name "Model") (separator none) (span (offset 301) (line 10) (column 24) (len 5)))))
    (reference r3 (scope relative) (span (offset 360) (line 12) (column 16) (len 12)) (segments (segment 0 (token "Model") (name "Model") (separator none) (span (offset 360) (line 12) (column 16) (len 5))) (segment 1 (token "items") (name "items") (separator colon-colon) (span (offset 367) (line 12) (column 23) (len 5)))))
  )
  (root (package (visibility none) (name "Documents") (body brace (view-def (name "DetailedDocument") (short-name none) (modifiers) (specializes none) (body brace (malformed (code "missing_type_reference") (found "port missing : ;") (span (offset 60) (line 3) (column 9) (len 25))) (package (visibility protected) (name "Following") (body semicolon)) (malformed (code "unexpected_keyword_in_scope") (found "actor outsideScope;") (span (offset 122) (line 5) (column 9) (len 28))) (view-rendering (form reference (ref r0)) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)))) (view (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "document") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r1)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (references none) (crosses none) (redefines none) (value none) (body brace (malformed (code "recovered_view_body_element") (found "connection malformed connect (source, , target);") (span (offset 229) (line 9) (column 9) (len 57))) (import (visibility private) (target (span (span (offset 301) (line 10) (column 24) (len 8))) (all none) (ref r2) (shape (namespace (wildcard-suffix (span (span (offset 306) (line 10) (column 29) (len 3))) (separator (span (offset 306) (line 10) (column 29) (len 2))) (marker (span (offset 308) (line 10) (column 31) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (malformed (code "recovered_view_body_element") (found "then package WrongTarget;") (span (offset 319) (line 11) (column 9) (len 34))) (expose (target (span (span (offset 360) (line 12) (column 16) (len 15))) (all none) (ref r3) (shape (namespace (wildcard-suffix (span (span (offset 372) (line 12) (column 28) (len 3))) (separator (span (offset 372) (line 12) (column 28) (len 2))) (marker (span (offset 374) (line 12) (column 30) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)))))))
)
~~~

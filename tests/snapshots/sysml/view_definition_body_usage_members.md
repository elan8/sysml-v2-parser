# META
~~~sexpr
(snapshot (type semantic) (description "View definitions and usages admit typed part, item, and default reference members through DefinitionBodyItem while retaining view-specific render and expose members."))
~~~
# SOURCE
~~~sysml
package Documents {
    view def Document {
        attribute heading : ScalarValues::String;
        protected part content;
        #report item details;
        :>> heading = "Template";
        render Renderings::plain;
    }
    view document : Document {
        private item sectionItem : DocumentItem;
        #report part appendix : Appendix;
        :>> heading = "Needs";
        expose System::items::*;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "view_definition_body_usage_members.md"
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
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 72) (line 3) (column 29) (len 20)) (segments (segment 0 (token "ScalarValues") (name "ScalarValues") (separator none) (span (offset 72) (line 3) (column 29) (len 12))) (segment 1 (token "String") (name "String") (separator colon-colon) (span (offset 86) (line 3) (column 43) (len 6)))))
    (reference r1 (scope relative) (span (offset 135) (line 5) (column 10) (len 6)) (segments (segment 0 (token "report") (name "report") (separator none) (span (offset 135) (line 5) (column 10) (len 6)))))
    (reference r2 (scope relative) (span (offset 168) (line 6) (column 13) (len 7)) (segments (segment 0 (token "heading") (name "heading") (separator none) (span (offset 168) (line 6) (column 13) (len 7)))))
    (reference r3 (scope relative) (span (offset 205) (line 7) (column 16) (len 17)) (segments (segment 0 (token "Renderings") (name "Renderings") (separator none) (span (offset 205) (line 7) (column 16) (len 10))) (segment 1 (token "plain") (name "plain") (separator colon-colon) (span (offset 217) (line 7) (column 28) (len 5)))))
    (reference r4 (scope relative) (span (offset 250) (line 9) (column 21) (len 8)) (segments (segment 0 (token "Document") (name "Document") (separator none) (span (offset 250) (line 9) (column 21) (len 8)))))
    (reference r5 (scope relative) (span (offset 296) (line 10) (column 36) (len 12)) (segments (segment 0 (token "DocumentItem") (name "DocumentItem") (separator none) (span (offset 296) (line 10) (column 36) (len 12)))))
    (reference r6 (scope relative) (span (offset 319) (line 11) (column 10) (len 6)) (segments (segment 0 (token "report") (name "report") (separator none) (span (offset 319) (line 11) (column 10) (len 6)))))
    (reference r7 (scope relative) (span (offset 342) (line 11) (column 33) (len 8)) (segments (segment 0 (token "Appendix") (name "Appendix") (separator none) (span (offset 342) (line 11) (column 33) (len 8)))))
    (reference r8 (scope relative) (span (offset 364) (line 12) (column 13) (len 7)) (segments (segment 0 (token "heading") (name "heading") (separator none) (span (offset 364) (line 12) (column 13) (len 7)))))
    (reference r9 (scope relative) (span (offset 398) (line 13) (column 16) (len 13)) (segments (segment 0 (token "System") (name "System") (separator none) (span (offset 398) (line 13) (column 16) (len 6))) (segment 1 (token "items") (name "items") (separator colon-colon) (span (offset 406) (line 13) (column 24) (len 5)))))
  )
  (root (package (visibility none) (name "Documents") (body brace (view-def (name "Document") (short-name none) (modifiers) (specializes none) (body brace (attribute-usage (declaration-name "heading") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "content") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (item-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions (ref r1))) (declaration "details") (short-name none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body semicolon)) (default-reference-usage (prefix (direction none) (derived false) (variance none) (constant false)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r2)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 178) (line 6) (column 23) (len 10)) (string "Template"))))) (body semicolon)) (view-rendering (form reference (ref r3)) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)))) (view (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "document") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (references none) (crosses none) (redefines none) (value none) (body brace (item-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration "sectionItem") (short-name none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r5)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions (ref r6))) (declaration-name "appendix") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r7)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (default-reference-usage (prefix (direction none) (derived false) (variance none) (constant false)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r8)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 374) (line 12) (column 23) (len 7)) (string "Needs"))))) (body semicolon)) (expose (target (span (span (offset 398) (line 13) (column 16) (len 16))) (all none) (ref r9) (shape (namespace (wildcard-suffix (span (span (offset 411) (line 13) (column 29) (len 3))) (separator (span (offset 411) (line 13) (column 29) (len 2))) (marker (span (offset 413) (line 13) (column 31) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)))))))
)
~~~

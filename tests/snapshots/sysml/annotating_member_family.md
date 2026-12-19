# META
~~~sexpr
(snapshot (type semantic) (description "AnnotatingElement = Comment | Documentation | TextualRepresentation | MetadataFeature is one production, so a scope that owns annotating members owns all of it. Every scope here parses the same family through the same parser and emits it through the same emitter: before the family, three emitter copies disagreed, and a rep member emitted from an import body while failing as unsupported from a dependency, alias or connect body -- whether a document could be formatted depended on which construct owned the body."))
~~~
# SOURCE
~~~sysml
package AnnotatingMemberFamily {
    part def A;
    dependency d from a to b {
        doc /* why */
        comment /* aside */
        rep inline language "text" /* hello */
    }
    alias B for A {
        rep inline language "text" /* hello */
    }
    private import ISQ::* {
        rep inline language "text" /* hello */
    }
    connection def C {
        port a;
        port b;
        connect a to b {
            rep inline language "text" /* hello */
        }
        ref b {
            doc /* the ref body owns the same production */
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "annotating_member_family.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package AnnotatingMemberFamily {
    part def A;
    dependency d from a to b {
        doc
        /* why */
        comment
        /* aside */
        rep inline language "text"
        /* hello */
    }
    alias B for A {
        rep inline language "text"
        /* hello */
    }
    private import ISQ::* {
        rep inline language "text"
        /* hello */
    }
    connection def C {
        port a;
        port b;
        connect a to b {
            rep inline language "text"
            /* hello */
        }
        ref b {
            doc
            /* the ref body owns the same production */
        }
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 71) (line 3) (column 23) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 71) (line 3) (column 23) (len 1)))))
    (reference r1 (scope relative) (span (offset 76) (line 3) (column 28) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 76) (line 3) (column 28) (len 1)))))
    (reference r2 (scope relative) (span (offset 199) (line 8) (column 17) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 199) (line 8) (column 17) (len 1)))))
    (reference r3 (scope relative) (span (offset 275) (line 11) (column 20) (len 3)) (segments (segment 0 (token "ISQ") (name "ISQ") (separator none) (span (offset 275) (line 11) (column 20) (len 3)))))
    (reference r4 (scope relative) (span (offset 408) (line 17) (column 17) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 408) (line 17) (column 17) (len 1)))))
    (reference r5 (scope relative) (span (offset 413) (line 17) (column 22) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 413) (line 17) (column 22) (len 1)))))
  )
  (root (package (visibility none) (name "AnnotatingMemberFamily") (body brace (part-def (name "A") (modifiers) (body semicolon)) (dependency (identification (short-name none) (name "d")) (clients (ref r0)) (suppliers (ref r1)) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 94) (line 4) (column 15) (len 5)) (normalized "why "))) (comment (keyword (span (offset 110) (line 5) (column 9) (len 7))) (name none) (about) (locale none) (body (span (offset 120) (line 5) (column 19) (len 7)) (normalized "aside "))) (textual-rep (name "inline") (language "text") (body (span (offset 167) (line 6) (column 38) (len 7)) (normalized "hello "))))) (alias (name "B") (target (ref r2)) (body brace (textual-rep (name "inline") (language "text") (body (span (offset 240) (line 9) (column 38) (len 7)) (normalized "hello "))))) (import (visibility private) (target (span (span (offset 275) (line 11) (column 20) (len 6))) (all none) (ref r3) (shape (namespace (wildcard-suffix (span (span (offset 278) (line 11) (column 23) (len 3))) (separator (span (offset 278) (line 11) (column 23) (len 2))) (marker (span (offset 280) (line 11) (column 25) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body brace (textual-rep (name "inline") (language "text") (body (span (offset 321) (line 12) (column 38) (len 7)) (normalized "hello "))))) (connection-def (name "C") (modifiers) (extensions) (specializes none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "a") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "b") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (connect (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (visibility none) (binary (from (expression (span (offset 408) (line 17) (column 17) (len 1)) (ref r4))) (to (expression (span (offset 413) (line 17) (column 22) (len 1)) (ref r5)))) (body brace (textual-rep (name "inline") (language "text") (body (span (offset 458) (line 18) (column 42) (len 7)) (normalized "hello "))))) (ref (name "b") (short-name none) (prefix (direction none) (derived false) (usage-prefix none) (constant false)) (extensions) (kind none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (value none) (redefines none) (subsets none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 512) (line 21) (column 19) (len 39)) (normalized "the ref body owns the same production "))))))))))
)
~~~

# META
~~~sexpr
(snapshot (type malformed) (description "The 2026-05 SysML RESERVED_KEYWORD production adds `new`. A `#` metadata head names its metadata with a qualified name whose segments must not be reserved, so an unquoted `new` segment, single (`#new`) or qualified (`#Q::new`), no longer forms a metadata prefix and is rejected by strict parsing; each unquoted line must be one recovery node with one diagnostic covering the whole member. Known gap: that diagnostic is currently the misclassified warning-level `unsupported_annotation_syntax`, as for every reserved metadata segment, instead of an error at `new`. The quoted `#'new'` and `#Q::'new'` spellings stay valid metadata prefixes and the siblings `middle` and `retained` that follow each recovered line stay typed."))
~~~
# SOURCE
~~~sysml
package MetadataNewSegment {
    package Q {
        metadata def 'new';
    }
    metadata def 'new';
    part def A;
    part before : A;
    #'new' part quotedSingle : A;
    #new part unquotedSingle : A;
    part middle : A;
    #Q::'new' part quoted : A;
    #Q::new part unquoted : A;
    part retained : A;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "reserved_new_metadata_segment.md"
    (diagnostics
      (diagnostic (code "unsupported_annotation_syntax") (severity warning) (category unsupportedgrammarform) (span (offset 178) (line 9) (column 5) (len 29)) (message "incomplete parser support for metadata syntax in package body"))
      (diagnostic (code "unsupported_annotation_syntax") (severity warning) (category unsupportedgrammarform) (span (offset 264) (line 12) (column 5) (len 26)) (message "incomplete parser support for metadata syntax in package body"))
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
    (reference r0 (scope relative) (span (offset 137) (line 7) (column 19) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 137) (line 7) (column 19) (len 1)))))
    (reference r1 (scope relative) (span (offset 145) (line 8) (column 6) (len 5)) (segments (segment 0 (token "'new'") (name "new") (separator none) (span (offset 145) (line 8) (column 6) (len 5)))))
    (reference r2 (scope relative) (span (offset 171) (line 8) (column 32) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 171) (line 8) (column 32) (len 1)))))
    (reference r3 (scope relative) (span (offset 226) (line 10) (column 19) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 226) (line 10) (column 19) (len 1)))))
    (reference r4 (scope relative) (span (offset 234) (line 11) (column 6) (len 8)) (segments (segment 0 (token "Q") (name "Q") (separator none) (span (offset 234) (line 11) (column 6) (len 1))) (segment 1 (token "'new'") (name "new") (separator colon-colon) (span (offset 237) (line 11) (column 9) (len 5)))))
    (reference r5 (scope relative) (span (offset 257) (line 11) (column 29) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 257) (line 11) (column 29) (len 1)))))
    (reference r6 (scope relative) (span (offset 311) (line 13) (column 21) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 311) (line 13) (column 21) (len 1)))))
  )
  (root (package (visibility none) (name "MetadataNewSegment") (body brace (package (visibility none) (name "Q") (body brace (metadata-def (name "new") (abstract false) (specializes none) (body semicolon)))) (metadata-def (name "new") (abstract false) (specializes none) (body semicolon)) (part-def (name "A") (modifiers) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "before") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions (ref r1))) (declaration-name "quotedSingle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (malformed (code "unsupported_annotation_syntax") (found "#new part unquotedSingle : A;") (span (offset 178) (line 9) (column 5) (len 29))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "middle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions (ref r4))) (declaration-name "quoted") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r5)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (malformed (code "unsupported_annotation_syntax") (found "#Q::new part unquoted : A;") (span (offset 264) (line 12) (column 5) (len 26))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "retained") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r6)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))
)
~~~

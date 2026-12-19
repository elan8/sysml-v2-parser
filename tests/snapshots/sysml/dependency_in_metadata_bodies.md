# META
~~~sexpr
(snapshot (type semantic) (description "Metadata bodies (`metadata def`, `metadata m :`) accept named and unnamed dependency members as typed Dependency elements with client and supplier references, and #Tag-prefixed ones where the body supports prefix metadata members; the #Tag prefix is currently projected as a sibling prefix metadata member, not as metadata owned by the dependency."))
~~~
# SOURCE
~~~sysml
package MetadataDependencies {
    part def A;
    part def B;
    metadata def Tag;
    metadata def M {
        dependency d1 from A to B;
        dependency from A to B;
    }
    metadata m : Tag {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_in_metadata_bodies.md"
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
    (reference r0 (scope relative) (span (offset 133) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 133) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 138) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 138) (line 6) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 165) (line 7) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 165) (line 7) (column 25) (len 1)))))
    (reference r3 (scope relative) (span (offset 170) (line 7) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 170) (line 7) (column 30) (len 1)))))
    (reference r4 (scope relative) (span (offset 196) (line 9) (column 18) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 196) (line 9) (column 18) (len 3)))))
    (reference r5 (scope relative) (span (offset 229) (line 10) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 229) (line 10) (column 28) (len 1)))))
    (reference r6 (scope relative) (span (offset 234) (line 10) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 234) (line 10) (column 33) (len 1)))))
    (reference r7 (scope relative) (span (offset 261) (line 11) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 261) (line 11) (column 25) (len 1)))))
    (reference r8 (scope relative) (span (offset 266) (line 11) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 266) (line 11) (column 30) (len 1)))))
    (reference r9 (scope relative) (span (offset 278) (line 12) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 278) (line 12) (column 10) (len 3)))))
    (reference r10 (scope relative) (span (offset 309) (line 13) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 309) (line 13) (column 28) (len 1)))))
    (reference r11 (scope relative) (span (offset 314) (line 13) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 314) (line 13) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "MetadataDependencies") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (metadata-def (name "M") (abstract false) (specializes none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)))) (metadata-usage (declaration-name "m") (short-name none) (type (ref r4)) (about) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r5)) (suppliers (ref r6)) (body semicolon)) (dependency (identification none) (clients (ref r7)) (suppliers (ref r8)) (body semicolon)) (metadata-keyword-usage (type (ref r9)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r10)) (suppliers (ref r11)) (body semicolon)))))))
)
~~~

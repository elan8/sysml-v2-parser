# META
~~~sexpr
(snapshot (type semantic) (description "The pinned release allocation, enumeration, and variability reproductions retain typed n-ary ends, the implicitly typed enum value, and use-case variants."))
~~~
# SOURCE
~~~sysml
package ReleaseUsageForms {
    allocation allocation2 : Logical_to_Physical allocate (logical ::> l, physical ::> p);
    enum color1 = ColorKind::blue;
    variation use case uc1 {
        variant use case uc11;
        variant use case uc12;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "typed_release_usage_forms.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package ReleaseUsageForms {
    allocation allocation2 : Logical_to_Physical allocate (logical references l, physical references p);
    enum color1 = ColorKind::blue;
    variation use case uc1 {
        variant use case uc11;
        variant use case uc12;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 57) (line 2) (column 30) (len 19)) (segments (segment 0 (token "Logical_to_Physical") (name "Logical_to_Physical") (separator none) (span (offset 57) (line 2) (column 30) (len 19)))))
    (reference r1 (scope relative) (span (offset 87) (line 2) (column 60) (len 7)) (segments (segment 0 (token "logical") (name "logical") (separator none) (span (offset 87) (line 2) (column 60) (len 7)))))
    (reference r2 (scope relative) (span (offset 99) (line 2) (column 72) (len 1)) (segments (segment 0 (token "l") (name "l") (separator none) (span (offset 99) (line 2) (column 72) (len 1)))))
    (reference r3 (scope relative) (span (offset 102) (line 2) (column 75) (len 8)) (segments (segment 0 (token "physical") (name "physical") (separator none) (span (offset 102) (line 2) (column 75) (len 8)))))
    (reference r4 (scope relative) (span (offset 115) (line 2) (column 88) (len 1)) (segments (segment 0 (token "p") (name "p") (separator none) (span (offset 115) (line 2) (column 88) (len 1)))))
  )
  (root (package (visibility none) (name "ReleaseUsageForms") (body brace (allocation-usage (name "allocation2") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (ends (connector-end (multiplicity none) (target (ref r1)) (references (ref r2))) (connector-end (multiplicity none) (target (ref r3)) (references (ref r4)))) (body semicolon)) (enumeration-usage (name "color1") (short-name none) (typing none) (body semicolon)) (use-case-usage (declaration (name "uc1") (short-name none) (abstract false) (type none) (subsets none)) (variation true) (body brace (variant-usage (target none) (usage (use-case-usage (declaration (name "uc11") (short-name none) (abstract false) (type none) (subsets none)) (variation false) (body semicolon))) (body absent)) (variant-usage (target none) (usage (use-case-usage (declaration (name "uc12") (short-name none) (abstract false) (type none) (subsets none)) (variation false) (body semicolon))) (body absent)))))))
)
~~~

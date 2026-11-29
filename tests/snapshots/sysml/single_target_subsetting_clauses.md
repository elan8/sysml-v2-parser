# META
~~~sexpr
(snapshot (type semantic) (description "Reference and cross subsetting clauses retain their own source-backed targets and operator spellings even when they repeat."))
~~~
# SOURCE
~~~sysml
package Subsettings {
    part component ::> Base::element references $::Other.element subsets left, right => Base.crossTarget crosses 'other cross';
    connection def Link {
        end endpoint ::> Role::primary references Role::fallback => One.crossTarget crosses Two::candidate;
    }
    view def Report {
        :>> heading ::> Topics::current references Topics::fallback = "Needs";
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "single_target_subsetting_clauses.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package Subsettings {
    part component subsets left, right ::> Base::element references $::Other.element => Base.crossTarget crosses 'other cross';
    connection def Link {
        end endpoint ::> Role::primary references Role::fallback => One.crossTarget crosses Two::candidate;
    }
    view def Report {
        :>> heading ::> Topics::current references Topics::fallback = "Needs";
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 95) (line 2) (column 74) (len 4)) (segments (segment 0 (token "left") (name "left") (separator none) (span (offset 95) (line 2) (column 74) (len 4)))))
    (reference r1 (scope relative) (span (offset 101) (line 2) (column 80) (len 5)) (segments (segment 0 (token "right") (name "right") (separator none) (span (offset 101) (line 2) (column 80) (len 5)))))
    (reference r2 (scope relative) (span (offset 45) (line 2) (column 24) (len 13)) (segments (segment 0 (token "Base") (name "Base") (separator none) (span (offset 45) (line 2) (column 24) (len 4))) (segment 1 (token "element") (name "element") (separator colon-colon) (span (offset 51) (line 2) (column 30) (len 7)))))
    (reference r3 (scope absolute) (span (offset 70) (line 2) (column 49) (len 16)) (segments (segment 0 (token "Other") (name "Other") (separator none) (span (offset 73) (line 2) (column 52) (len 5))) (segment 1 (token "element") (name "element") (separator dot) (span (offset 79) (line 2) (column 58) (len 7)))))
    (reference r4 (scope relative) (span (offset 110) (line 2) (column 89) (len 16)) (segments (segment 0 (token "Base") (name "Base") (separator none) (span (offset 110) (line 2) (column 89) (len 4))) (segment 1 (token "crossTarget") (name "crossTarget") (separator dot) (span (offset 115) (line 2) (column 94) (len 11)))))
    (reference r5 (scope relative) (span (offset 135) (line 2) (column 114) (len 13)) (segments (segment 0 (token "'other cross'") (name "other cross") (separator none) (span (offset 135) (line 2) (column 114) (len 13)))))
    (reference r6 (scope relative) (span (offset 201) (line 4) (column 26) (len 13)) (segments (segment 0 (token "Role") (name "Role") (separator none) (span (offset 201) (line 4) (column 26) (len 4))) (segment 1 (token "primary") (name "primary") (separator colon-colon) (span (offset 207) (line 4) (column 32) (len 7)))))
    (reference r7 (scope relative) (span (offset 226) (line 4) (column 51) (len 14)) (segments (segment 0 (token "Role") (name "Role") (separator none) (span (offset 226) (line 4) (column 51) (len 4))) (segment 1 (token "fallback") (name "fallback") (separator colon-colon) (span (offset 232) (line 4) (column 57) (len 8)))))
    (reference r8 (scope relative) (span (offset 244) (line 4) (column 69) (len 15)) (segments (segment 0 (token "One") (name "One") (separator none) (span (offset 244) (line 4) (column 69) (len 3))) (segment 1 (token "crossTarget") (name "crossTarget") (separator dot) (span (offset 248) (line 4) (column 73) (len 11)))))
    (reference r9 (scope relative) (span (offset 268) (line 4) (column 93) (len 14)) (segments (segment 0 (token "Two") (name "Two") (separator none) (span (offset 268) (line 4) (column 93) (len 3))) (segment 1 (token "candidate") (name "candidate") (separator colon-colon) (span (offset 273) (line 4) (column 98) (len 9)))))
    (reference r10 (scope relative) (span (offset 324) (line 7) (column 13) (len 7)) (segments (segment 0 (token "heading") (name "heading") (separator none) (span (offset 324) (line 7) (column 13) (len 7)))))
    (reference r11 (scope relative) (span (offset 336) (line 7) (column 25) (len 15)) (segments (segment 0 (token "Topics") (name "Topics") (separator none) (span (offset 336) (line 7) (column 25) (len 6))) (segment 1 (token "current") (name "current") (separator colon-colon) (span (offset 344) (line 7) (column 33) (len 7)))))
    (reference r12 (scope relative) (span (offset 363) (line 7) (column 52) (len 16)) (segments (segment 0 (token "Topics") (name "Topics") (separator none) (span (offset 363) (line 7) (column 52) (len 6))) (segment 1 (token "fallback") (name "fallback") (separator colon-colon) (span (offset 371) (line 7) (column 60) (len 8)))))
  )
  (root (package (visibility none) (name "Subsettings") (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "component") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (clause (relationship (kind subsets) (implied false) (targets (ref r0) (ref r1))) (value none))) (redefines none) (references (relationship (kind references) (spelling operator) (target (ref r2))) (relationship (kind references) (spelling keyword) (target (ref r3)))) (crosses (relationship (kind crosses) (spelling operator) (target (ref r4))) (relationship (kind crosses) (spelling keyword) (target (ref r5)))) (intersects none) (value none) (body semicolon)) (connection-def (name "Link") (modifiers) (extensions) (specializes none) (body brace (end (prefix (direction none) (derived false) (constant false) (variance none)) (introducer bare) (extensions) (short-name none) (identity (declaration (name "endpoint") (span (offset 188) (line 4) (column 13) (len 8)))) (typing none) (references (relationship (kind references) (spelling operator) (target (ref r6))) (relationship (kind references) (spelling keyword) (target (ref r7)))) (multiplicity none) (redefines none) (crosses (relationship (kind crosses) (spelling operator) (target (ref r8))) (relationship (kind crosses) (spelling keyword) (target (ref r9))))))) (view-def (name "Report") (short-name none) (modifiers) (specializes none) (body brace (default-reference-usage (prefix (direction none) (derived false) (variance none) (constant false)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r10)))) (references (relationship (kind references) (spelling operator) (target (ref r11))) (relationship (kind references) (spelling keyword) (target (ref r12)))) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 382) (line 7) (column 71) (len 7)) (string "Needs"))))) (body semicolon)))))))
)
~~~

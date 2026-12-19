# META
~~~sexpr
(snapshot (type semantic) (description "A control node UsageDeclaration is made of ordinary tokens, so the layout around it is free: no gap between the keyword and a short name, a quoted name or a specialization operator, gaps inside the angle brackets, line breaks before the name or the body, and a note between the keyword and the body all parse to the same declaration. The defined by typing spelling is two keyword tokens: a note or line break may separate defined from by, and no gap is needed between by and a quoted target. Formatting normalizes the gaps around the specialization part and the body, streams the authored Identification as written, like every other UsageDeclaration owner, and reparses to the same tree."))
~~~
# SOURCE
~~~sysml
package ControlNodeDeclarationLayout {
    action def T;
    action def Act {
        action x;
        decide<'d1'>d1;
        fork < 'f1' >  f1;
        merge  <'m1'>;
        join <'j1'>
            j1 ;
        decide:T;
        merge:>x;
        fork
            f2   :   T
        { }
        decide'q';
        merge // a note before the body
            ;
        decide d3 defined by'T';
        merge m2 defined // a note between the keywords
            by T;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration_layout.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package ControlNodeDeclarationLayout {
    action def T;
    action def Act {
        action x;
        decide <'d1'>d1;
        fork < 'f1' >  f1;
        merge <'m1'>;
        join <'j1'>
            j1;
        decide : T;
        merge :> x;
        fork f2 : T {
        }
        decide 'q';
        merge;
        decide d3 defined by 'T';
        merge m2 defined by T;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 222) (line 10) (column 16) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 222) (line 10) (column 16) (len 1)))))
    (reference r1 (scope relative) (span (offset 240) (line 11) (column 16) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 240) (line 11) (column 16) (len 1)))))
    (reference r2 (scope relative) (span (offset 277) (line 13) (column 22) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 277) (line 13) (column 22) (len 1)))))
    (reference r3 (scope relative) (span (offset 392) (line 18) (column 29) (len 3)) (segments (segment 0 (token "'T'") (name "T") (separator none) (span (offset 392) (line 18) (column 29) (len 3)))))
    (reference r4 (scope relative) (span (offset 468) (line 20) (column 16) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 468) (line 20) (column 16) (len 1)))))
  )
  (root (package (visibility none) (name "ControlNodeDeclarationLayout") (body brace (action-def (name "T") (modifiers) (specializes none) (body semicolon)) (action-def (name "Act") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "x") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d1") (short-name "d1") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 118) (line 5) (column 23) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f1") (short-name "f1") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 145) (line 6) (column 26) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name none) (short-name "m1") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 168) (line 7) (column 22) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j1") (short-name "j1") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 205) (line 9) (column 16) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name none) (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 223) (line 10) (column 17) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (relationship (kind subsets) (implied false) (targets (ref r1))) (value none)) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 241) (line 11) (column 17) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f2") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body brace (open-brace (span (offset 287) (line 14) (column 9) (len 1))) (members) (close-brace (span (offset 289) (line 14) (column 11) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "q") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 308) (line 15) (column 18) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration none) (body semicolon (span (span (offset 362) (line 17) (column 13) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d3") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 395) (line 18) (column 32) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m2") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 469) (line 20) (column 17) (len 1))))))))))
)
~~~

# META
~~~sexpr
(snapshot (type semantic) (description "Each SysML control node is ControlNodePrefix, one of merge, decide, join or fork, then UsageDeclaration and ActionBody. UsageDeclaration is Identification followed by an optional FeatureSpecializationPart, so across the four keywords a control node takes a short name, a name, both or neither, a typing or typing list, every subsetting, reference, cross and redefinition spelling, a multiplicity with or without ordered and nonunique, a full ControlNodePrefix, and a semicolon or a braced body, in action definition and action usage bodies and after then. A bare specialization or multiplicity keyword after the control keyword starts the specialization part instead of naming the node, while a quoted keyword is a name; a control node without a declaration has none. A Subsettings or Redefinitions clause takes a comma list of qualified, absolute or dotted feature chain targets, an unquoted short name and a conjugated first typing target are read, and each multiplicity bound is a single literal or feature reference token, so a quoted name containing .. or ] is one bound and a note inside the brackets cannot supply a range: [1 // ..2 then a newline and ] has upper bound 1 and no lower bound."))
~~~
# SOURCE
~~~sysml
package ControlNodeDeclarations {
    metadata def Note {
        attribute text : String;
    }
    metadata def Tag;
    action def T;
    action def U;
    action def Act {
        action x;
        decide;
        merge m;
        decide <'d1'>;
        decide d2;
        decide <'d3'> d3;
        decide d4 : T;
        decide d5 :> x;
        decide d6 [1];
        decide d7 redefines x;
        decide <'d8'> d8 : T [0..1] {
            doc /* x */
        }
        decide d10 ordered;
        decide d11 => x;
        decide d12 :> x : T;
        decide redefines x;
        merge <'m1'>;
        merge m2 : T;
        merge <'m3'> m3 :> x {
            @Note {
                text = "x";
            }
        }
        merge m4 [1];
        merge m6 :>> x;
        merge m7 crosses x;
        merge <'m8'> subsets x;
        join;
        join <'j1'>;
        join j2;
        join <'j3'> j3 : T;
        join j4 :> x;
        join j5 [1] { }
        join j6 [1] nonunique;
        join j7 ::> x;
        join 'redefines';
        fork;
        fork <'f1'>;
        fork f2;
        fork <'f3'> f3 :> x;
        fork f4 : T;
        fork f5 [1] { }
        fork f6 references x;
        fork f7 : T, U;
        fork f8 redefines x;
        fork ordered nonunique;
        decide typed;
        decide d14 defined by T;
        merge m9 [1] ordered :> x : T;
        join j9 [1] ordered : T;
        fork f10 :> 'fork';
        private individual #Tag decide <'d13'> d13 : T;
        then merge <'m5'> m5 : T;
        then decide d9;
        then join j8;
        then fork f9;
        action c {
            action b;
        }
        attribute lo = 0;
        attribute hi = 2;
        attribute 'a..b' = 1;
        attribute 'a]b' = 1;
        merge m10 :> c.b, $::ControlNodeDeclarations::Act::x;
        join j14 [0..*];
        fork f12 [*];
        merge m11 [lo..hi];
        fork f11 redefines x, c.b;
        decide d15 :> c.b;
        fork <f> nodeName : ~P, T;
        join j10 ['a..b'];
        join j11 ['lo'..'hi'];
        join j13 ['a]b'];
        join j12 [1 // ..2
        ];
    }
    action a {
        action y;
        decide;
        merge m;
        decide <'d1'> d1 : T;
        merge m2 :> y;
        join <'j1'> j1 [1];
        fork f1 {
            doc /* x */
        }
    }
    port def P;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_usage_declaration.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package ControlNodeDeclarations {
    metadata def Note {
        attribute text : String;
    }
    metadata def Tag;
    action def T;
    action def U;
    action def Act {
        action x;
        decide;
        merge m;
        decide <'d1'>;
        decide d2;
        decide <'d3'> d3;
        decide d4 : T;
        decide d5 :> x;
        decide d6[1];
        decide d7 redefines x;
        decide <'d8'> d8 : T[0..1] {
            doc
            /* x */
        }
        decide d10 ordered;
        decide d11 => x;
        decide d12 : T :> x;
        decide redefines x;
        merge <'m1'>;
        merge m2 : T;
        merge <'m3'> m3 :> x {
            @Note {
                text = "x";
            }
        }
        merge m4[1];
        merge m6 :>> x;
        merge m7 crosses x;
        merge <'m8'> subsets x;
        join;
        join <'j1'>;
        join j2;
        join <'j3'> j3 : T;
        join j4 :> x;
        join j5[1] {
        }
        join j6[1] nonunique;
        join j7 ::> x;
        join 'redefines';
        fork;
        fork <'f1'>;
        fork f2;
        fork <'f3'> f3 :> x;
        fork f4 : T;
        fork f5[1] {
        }
        fork f6 references x;
        fork f7 : T, U;
        fork f8 redefines x;
        fork ordered nonunique;
        decide typed;
        decide d14 defined by T;
        merge m9 : T[1] ordered :> x;
        join j9 : T[1] ordered;
        fork f10 :> 'fork';
        private individual #Tag decide <'d13'> d13 : T;
        then merge <'m5'> m5 : T;
        then decide d9;
        then join j8;
        then fork f9;
        action c {
            action b;
        }
        attribute lo = 0;
        attribute hi = 2;
        attribute 'a..b' = 1;
        attribute 'a]b' = 1;
        merge m10 :> c.b, $::ControlNodeDeclarations::Act::x;
        join j14[0..*];
        fork f12[*];
        merge m11[lo..hi];
        fork f11 redefines x, c.b;
        decide d15 :> c.b;
        fork <f> nodeName : ~P, T;
        join j10['a..b'];
        join j11['lo'..'hi'];
        join j13['a]b'];
        join j12[1];
    }
    action a {
        action y;
        decide;
        merge m;
        decide <'d1'> d1 : T;
        merge m2 :> y;
        join <'j1'> j1[1];
        fork f1 {
            doc
            /* x */
        }
    }
    port def P;
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 83) (line 3) (column 26) (len 6)) (segments (segment 0 (token "String") (name "String") (separator none) (span (offset 83) (line 3) (column 26) (len 6)))))
    (reference r1 (scope relative) (span (offset 315) (line 15) (column 21) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 315) (line 15) (column 21) (len 1)))))
    (reference r2 (scope relative) (span (offset 339) (line 16) (column 22) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 339) (line 16) (column 22) (len 1)))))
    (reference r3 (scope relative) (span (offset 393) (line 18) (column 29) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 393) (line 18) (column 29) (len 1)))))
    (reference r4 (scope relative) (span (offset 423) (line 19) (column 28) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 423) (line 19) (column 28) (len 1)))))
    (reference r5 (scope relative) (span (offset 518) (line 23) (column 23) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 518) (line 23) (column 23) (len 1)))))
    (reference r6 (scope relative) (span (offset 547) (line 24) (column 27) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 547) (line 24) (column 27) (len 1)))))
    (reference r7 (scope relative) (span (offset 543) (line 24) (column 23) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 543) (line 24) (column 23) (len 1)))))
    (reference r8 (scope relative) (span (offset 575) (line 25) (column 26) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 575) (line 25) (column 26) (len 1)))))
    (reference r9 (scope relative) (span (offset 619) (line 27) (column 20) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 619) (line 27) (column 20) (len 1)))))
    (reference r10 (scope relative) (span (offset 649) (line 28) (column 28) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 649) (line 28) (column 28) (len 1)))))
    (reference r11 (scope relative) (span (offset 666) (line 29) (column 14) (len 4)) (segments (segment 0 (token "Note") (name "Note") (separator none) (span (offset 666) (line 29) (column 14) (len 4)))))
    (reference r12 (scope relative) (span (offset 689) (line 30) (column 17) (len 4)) (segments (segment 0 (token "text") (name "text") (separator none) (span (offset 689) (line 30) (column 17) (len 4)))))
    (reference r13 (scope relative) (span (offset 768) (line 34) (column 22) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 768) (line 34) (column 22) (len 1)))))
    (reference r14 (scope relative) (span (offset 796) (line 35) (column 26) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 796) (line 35) (column 26) (len 1)))))
    (reference r15 (scope relative) (span (offset 828) (line 36) (column 30) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 828) (line 36) (column 30) (len 1)))))
    (reference r16 (scope relative) (span (offset 908) (line 40) (column 26) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 908) (line 40) (column 26) (len 1)))))
    (reference r17 (scope relative) (span (offset 930) (line 41) (column 20) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 930) (line 41) (column 20) (len 1)))))
    (reference r18 (scope relative) (span (offset 1008) (line 44) (column 21) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 1008) (line 44) (column 21) (len 1)))))
    (reference r19 (scope relative) (span (offset 1115) (line 49) (column 27) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 1115) (line 49) (column 27) (len 1)))))
    (reference r20 (scope relative) (span (offset 1136) (line 50) (column 19) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 1136) (line 50) (column 19) (len 1)))))
    (reference r21 (scope relative) (span (offset 1190) (line 52) (column 28) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 1190) (line 52) (column 28) (len 1)))))
    (reference r22 (scope relative) (span (offset 1211) (line 53) (column 19) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 1211) (line 53) (column 19) (len 1)))))
    (reference r23 (scope relative) (span (offset 1214) (line 53) (column 22) (len 1)) (segments (segment 0 (token "U") (name "U") (separator none) (span (offset 1214) (line 53) (column 22) (len 1)))))
    (reference r24 (scope relative) (span (offset 1243) (line 54) (column 27) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 1243) (line 54) (column 27) (len 1)))))
    (reference r25 (scope relative) (span (offset 1330) (line 57) (column 31) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 1330) (line 57) (column 31) (len 1)))))
    (reference r26 (scope relative) (span (offset 1369) (line 58) (column 37) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 1369) (line 58) (column 37) (len 1)))))
    (reference r27 (scope relative) (span (offset 1365) (line 58) (column 33) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 1365) (line 58) (column 33) (len 1)))))
    (reference r28 (scope relative) (span (offset 1402) (line 59) (column 31) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 1402) (line 59) (column 31) (len 1)))))
    (reference r29 (scope relative) (span (offset 1425) (line 60) (column 21) (len 6)) (segments (segment 0 (token "'fork'") (name "fork") (separator none) (span (offset 1425) (line 60) (column 21) (len 6)))))
    (reference r30 (scope relative) (span (offset 1461) (line 61) (column 29) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1461) (line 61) (column 29) (len 3)))))
    (reference r31 (scope relative) (span (offset 1486) (line 61) (column 54) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 1486) (line 61) (column 54) (len 1)))))
    (reference r32 (scope relative) (span (offset 1520) (line 62) (column 32) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 1520) (line 62) (column 32) (len 1)))))
    (reference r33 (scope relative) (span (offset 1774) (line 73) (column 22) (len 3)) (segments (segment 0 (token "c") (name "c") (separator none) (span (offset 1774) (line 73) (column 22) (len 1))) (segment 1 (token "b") (name "b") (separator dot) (span (offset 1776) (line 73) (column 24) (len 1)))))
    (reference r34 (scope absolute) (span (offset 1779) (line 73) (column 27) (len 34)) (segments (segment 0 (token "ControlNodeDeclarations") (name "ControlNodeDeclarations") (separator none) (span (offset 1782) (line 73) (column 30) (len 23))) (segment 1 (token "Act") (name "Act") (separator colon-colon) (span (offset 1807) (line 73) (column 55) (len 3))) (segment 2 (token "x") (name "x") (separator colon-colon) (span (offset 1812) (line 73) (column 60) (len 1)))))
    (reference r35 (scope relative) (span (offset 1881) (line 76) (column 20) (len 2)) (segments (segment 0 (token "lo") (name "lo") (separator none) (span (offset 1881) (line 76) (column 20) (len 2)))))
    (reference r36 (scope relative) (span (offset 1885) (line 76) (column 24) (len 2)) (segments (segment 0 (token "hi") (name "hi") (separator none) (span (offset 1885) (line 76) (column 24) (len 2)))))
    (reference r37 (scope relative) (span (offset 1917) (line 77) (column 28) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 1917) (line 77) (column 28) (len 1)))))
    (reference r38 (scope relative) (span (offset 1920) (line 77) (column 31) (len 3)) (segments (segment 0 (token "c") (name "c") (separator none) (span (offset 1920) (line 77) (column 31) (len 1))) (segment 1 (token "b") (name "b") (separator dot) (span (offset 1922) (line 77) (column 33) (len 1)))))
    (reference r39 (scope relative) (span (offset 1947) (line 78) (column 23) (len 3)) (segments (segment 0 (token "c") (name "c") (separator none) (span (offset 1947) (line 78) (column 23) (len 1))) (segment 1 (token "b") (name "b") (separator dot) (span (offset 1949) (line 78) (column 25) (len 1)))))
    (reference r40 (scope relative) (span (offset 1981) (line 79) (column 30) (len 1)) (segments (segment 0 (token "P") (name "P") (separator none) (span (offset 1981) (line 79) (column 30) (len 1)))))
    (reference r41 (scope relative) (span (offset 1984) (line 79) (column 33) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 1984) (line 79) (column 33) (len 1)))))
    (reference r42 (scope relative) (span (offset 2005) (line 80) (column 19) (len 6)) (segments (segment 0 (token "'a..b'") (name "a..b") (separator none) (span (offset 2005) (line 80) (column 19) (len 6)))))
    (reference r43 (scope relative) (span (offset 2032) (line 81) (column 19) (len 4)) (segments (segment 0 (token "'lo'") (name "lo") (separator none) (span (offset 2032) (line 81) (column 19) (len 4)))))
    (reference r44 (scope relative) (span (offset 2038) (line 81) (column 25) (len 4)) (segments (segment 0 (token "'hi'") (name "hi") (separator none) (span (offset 2038) (line 81) (column 25) (len 4)))))
    (reference r45 (scope relative) (span (offset 2063) (line 82) (column 19) (len 5)) (segments (segment 0 (token "'a]b'") (name "a]b") (separator none) (span (offset 2063) (line 82) (column 19) (len 5)))))
    (reference r46 (scope relative) (span (offset 2208) (line 90) (column 28) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 2208) (line 90) (column 28) (len 1)))))
    (reference r47 (scope relative) (span (offset 2231) (line 91) (column 21) (len 1)) (segments (segment 0 (token "y") (name "y") (separator none) (span (offset 2231) (line 91) (column 21) (len 1)))))
  )
  (root (package (visibility none) (name "ControlNodeDeclarations") (body brace (metadata-def (name "Note") (abstract false) (specializes none) (body brace (attribute-usage (declaration-name "text") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (action-def (name "T") (modifiers) (specializes none) (body semicolon)) (action-def (name "U") (modifiers) (specializes none) (body semicolon)) (action-def (name "Act") (modifiers) (specializes none) (body brace (action-usage (keyword action) (name "x") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration none) (body semicolon (span (span (offset 208) (line 10) (column 15) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 225) (line 11) (column 16) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name none) (short-name "d1") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 248) (line 12) (column 22) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d2") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 267) (line 13) (column 18) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d3") (short-name "d3") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 293) (line 14) (column 25) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d4") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r1)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 316) (line 15) (column 22) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d5") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (relationship (kind subsets) (implied false) (targets (ref r2))) (value none)) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 340) (line 16) (column 23) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d6") (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 361) (line 17) (column 20) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 363) (line 17) (column 22) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d7") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r3)))) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 394) (line 18) (column 30) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d8") (short-name "d8") (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (multiplicity (lower (expression (span (offset 426) (line 19) (column 31) (len 1)) (integer 0))) (upper (expression (span (offset 429) (line 19) (column 34) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body brace (open-brace (span (offset 432) (line 19) (column 37) (len 1))) (members (doc (name none) (short-name none) (locale none) (body (span (offset 452) (line 20) (column 19) (len 3)) (normalized "x ")))) (close-brace (span (offset 466) (line 21) (column 9) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d10") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering ordered) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 494) (line 22) (column 27) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d11") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses (relationship (kind crosses) (spelling operator) (target (ref r5)))) (intersects none)) (body semicolon (span (span (offset 519) (line 23) (column 24) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d12") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r6)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (relationship (kind subsets) (implied false) (targets (ref r7))) (value none)) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 548) (line 24) (column 28) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r8)))) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 576) (line 25) (column 27) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name none) (short-name "m1") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 598) (line 26) (column 21) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m2") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r9)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 620) (line 27) (column 21) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m3") (short-name "m3") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (relationship (kind subsets) (implied false) (targets (ref r10))) (value none)) (redefines none) (references none) (crosses none) (intersects none)) (body brace (open-brace (span (offset 651) (line 28) (column 30) (len 1))) (members (metadata-annotation (prefixes) (introducer at) (declared-name none) (type (ref r11)) (about) (body brace (metadata-body-usage (reference false) (redefinition-operator implicit) (target (ref r12)) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 696) (line 30) (column 24) (len 3)) (string "x"))))) (body semicolon))))) (close-brace (span (offset 723) (line 32) (column 9) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m4") (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 743) (line 33) (column 19) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 745) (line 33) (column 21) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m6") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r13)))) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 769) (line 34) (column 23) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m7") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses (relationship (kind crosses) (spelling keyword) (target (ref r14)))) (intersects none)) (body semicolon (span (span (offset 797) (line 35) (column 27) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name none) (short-name "m8") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (relationship (kind subsets) (implied false) (targets (ref r15))) (value none)) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 829) (line 36) (column 31) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration none) (body semicolon (span (span (offset 843) (line 37) (column 13) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name none) (short-name "j1") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 864) (line 38) (column 20) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j2") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 881) (line 39) (column 16) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j3") (short-name "j3") (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r16)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 909) (line 40) (column 27) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j4") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (relationship (kind subsets) (implied false) (targets (ref r17))) (value none)) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 931) (line 41) (column 21) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j5") (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 950) (line 42) (column 18) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body brace (open-brace (span (offset 953) (line 42) (column 21) (len 1))) (members) (close-brace (span (offset 955) (line 42) (column 23) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j6") (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 974) (line 43) (column 18) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness nonunique)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 986) (line 43) (column 30) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j7") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references (relationship (kind references) (spelling operator) (target (ref r18)))) (crosses none) (intersects none)) (body semicolon (span (span (offset 1009) (line 44) (column 22) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "redefines") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1035) (line 45) (column 25) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration none) (body semicolon (span (span (offset 1049) (line 46) (column 13) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name none) (short-name "f1") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1070) (line 47) (column 20) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f2") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1087) (line 48) (column 16) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f3") (short-name "f3") (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (relationship (kind subsets) (implied false) (targets (ref r19))) (value none)) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1116) (line 49) (column 28) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f4") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r20)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1137) (line 50) (column 20) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f5") (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 1156) (line 51) (column 18) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body brace (open-brace (span (offset 1159) (line 51) (column 21) (len 1))) (members) (close-brace (span (offset 1161) (line 51) (column 23) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f6") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references (relationship (kind references) (spelling keyword) (target (ref r21)))) (crosses none) (intersects none)) (body semicolon (span (span (offset 1191) (line 52) (column 29) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f7") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r22) (ref r23)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1215) (line 53) (column 23) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f8") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r24)))) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1244) (line 54) (column 28) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering ordered) (uniqueness nonunique)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1276) (line 55) (column 31) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "typed") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1298) (line 56) (column 21) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d14") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r25)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1331) (line 57) (column 32) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m9") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r26)))) (multiplicity (lower none) (upper (expression (span (offset 1351) (line 58) (column 19) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering ordered) (uniqueness none)) (subsets (relationship (kind subsets) (implied false) (targets (ref r27))) (value none)) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1370) (line 58) (column 38) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j9") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r28)))) (multiplicity (lower none) (upper (expression (span (offset 1389) (line 59) (column 18) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering ordered) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1403) (line 59) (column 32) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f10") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (relationship (kind subsets) (implied false) (targets (ref r29))) (value none)) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1431) (line 60) (column 27) (len 1))))) (decide (visibility private (span (offset 1441) (line 61) (column 9) (len 8))) (prefix (direction none) (derived false) (variance none) (constant false) (individual true) (portion none) (extensions (ref r30))) (declaration (name "d13") (short-name "d13") (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r31)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1487) (line 61) (column 55) (len 1))))) (then-control (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m5") (short-name "m5") (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r32)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1521) (line 62) (column 33) (len 1)))))) (then-control (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d9") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1545) (line 63) (column 23) (len 1)))))) (then-control (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j8") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1567) (line 64) (column 21) (len 1)))))) (then-control (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f9") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1589) (line 65) (column 21) (len 1)))))) (action-usage (keyword action) (name "c") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (action-usage (keyword action) (name "b") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)))) (attribute-usage) (attribute-usage) (attribute-usage) (attribute-usage) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m10") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (relationship (kind subsets) (implied false) (targets (ref r33) (ref r34))) (value none)) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1813) (line 73) (column 61) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j14") (short-name none) (typing none) (multiplicity (lower (expression (span (offset 1833) (line 74) (column 19) (len 1)) (integer 0))) (upper (expression (span (offset 1836) (line 74) (column 22) (len 1)) (infinity)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1838) (line 74) (column 24) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f12") (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 1858) (line 75) (column 19) (len 1)) (infinity)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1860) (line 75) (column 21) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m11") (short-name none) (typing none) (multiplicity (lower (expression (span (offset 1881) (line 76) (column 20) (len 2)) (ref r35))) (upper (expression (span (offset 1885) (line 76) (column 24) (len 2)) (ref r36)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1888) (line 76) (column 27) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f11") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r37) (ref r38)))) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1923) (line 77) (column 34) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d15") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (relationship (kind subsets) (implied false) (targets (ref r39))) (value none)) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1950) (line 78) (column 26) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "nodeName") (short-name "f") (typing (typing (kind typing) (conjugated true) (implied false) (targets (ref r40) (ref r41)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 1985) (line 79) (column 34) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j10") (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 2005) (line 80) (column 19) (len 6)) (ref r42)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 2012) (line 80) (column 26) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j11") (short-name none) (typing none) (multiplicity (lower (expression (span (offset 2032) (line 81) (column 19) (len 4)) (ref r43))) (upper (expression (span (offset 2038) (line 81) (column 25) (len 4)) (ref r44)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 2043) (line 81) (column 30) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j13") (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 2063) (line 82) (column 19) (len 5)) (ref r45)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 2069) (line 82) (column 25) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j12") (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 2089) (line 83) (column 19) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 2107) (line 84) (column 10) (len 1))))))) (action-usage (keyword action) (name "a") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (action-usage (keyword action) (name "y") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration none) (body semicolon (span (span (offset 2162) (line 88) (column 15) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 2179) (line 89) (column 16) (len 1))))) (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d1") (short-name "d1") (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r46)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 2209) (line 90) (column 29) (len 1))))) (merge (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "m2") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (relationship (kind subsets) (implied false) (targets (ref r47))) (value none)) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 2232) (line 91) (column 22) (len 1))))) (join (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j1") (short-name "j1") (typing none) (multiplicity (lower none) (upper (expression (span (offset 2258) (line 92) (column 25) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 2260) (line 92) (column 27) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f1") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body brace (open-brace (span (offset 2278) (line 93) (column 17) (len 1))) (members (doc (name none) (short-name none) (locale none) (body (span (offset 2298) (line 94) (column 19) (len 3)) (normalized "x ")))) (close-brace (span (offset 2312) (line 95) (column 9) (len 1))))))) (port-def (name "P") (modifiers) (specializes none) (body semicolon)))))
)
~~~

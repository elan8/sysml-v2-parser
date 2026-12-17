# META
~~~sexpr
(snapshot (type semantic) (description "Infix classification test operator `@` (ClassificationTestOperator) and metaclassification test operator `@@` (MetaclassificationTestOperator) parse, project and round-trip inside part, constraint, calc and select bodies alongside `istype`, `hastype`, `as`, `meta` and operand-less `@M` filter expressions. `@` takes any tighter-binding operand (`x.y`, `(x)`, `x.metadata`, `not x`); `@@` takes a bare QualifiedName including `$::x` and quoted `Pkg::'part'`. Grouping follows Table 6: the AST must show `n1 + n2 @ A` and `n1 < n2 @ A` as a type-check whose operand is the whole binary-op, `n1 == x @@ Tag` and `x @ A == true` as an `==` binary-op with the test as one side, `not x @ A` as a type-check of `(unary not x)`, and `x @ A and y @@ Tag` as an `and` of two tests. Operand-less controls `(@A).b` (member access on a sequence), `@A or @B` and `@Pkg::'part'` stay typed. DIAGNOSTICS must be empty."))
~~~
# SOURCE
~~~sysml
package ClassificationOperators {
    package Pkg {
        part def T;
        part def 'My Type';
        part def 'part';
        metadata def M;
    }
    part def A;
    part def B;
    metadata def Tag;
    private import Pkg[@M];
    part def Probe {
        part x : A;
        part y : B;
        part xs : A[0..*];
        attribute c1 = x @ A;
        attribute c2 = x @ Pkg::T;
        attribute c3 = x @ 'My Type';
        attribute c4 = x @ //* c */ A;
        attribute m1 = x @@ Tag;
        attribute m2 = x @@ Pkg::M;
        attribute m3 = x @@ $::Pkg::M;
        attribute s1 = xs->select { in e; e @@ Tag };
        attribute k1 = x istype A;
        attribute k2 = x hastype A;
        attribute k3 = x as A;
        attribute k4 = x meta Tag;
        attribute n1 = 1;
        attribute n2 = 2;
        attribute o1 = x.y @ A;
        attribute o2 = (x) @ A;
        attribute o3 = x.metadata @ Tag;
        attribute o4 = $::x @@ Tag;
        attribute o5 = x @ A and y @@ Tag;
        attribute o6 = Pkg::'part' @@ Tag;
        attribute g1 = n1 + n2 @ A;
        attribute g2 = n1 < n2 @ A;
        attribute g3 = n1 == x @@ Tag;
        attribute g4 = not x @ A;
        attribute g5 = x @ A == true;
        attribute p1 = (@A).b;
        attribute p2 = @A or @B;
        attribute p3 = @Pkg::'part';
    }
    constraint k {
        in p : A;
        p @ A
    }
    calc c {
        in x : A;
        x @@ Tag
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "classification_and_metaclassification_operators.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package ClassificationOperators {
    package Pkg {
        part def T;
        part def 'My Type';
        part def 'part';
        metadata def M;
    }
    part def A;
    part def B;
    metadata def Tag;
    private import Pkg [@M];
    part def Probe {
        part x : A;
        part y : B;
        part xs : A[0..*];
        attribute c1 = x @ A;
        attribute c2 = x @ Pkg::T;
        attribute c3 = x @ 'My Type';
        attribute c4 = x @ A;
        attribute m1 = x @@ Tag;
        attribute m2 = x @@ Pkg::M;
        attribute m3 = x @@ $::Pkg::M;
        attribute s1 = xs->select { in e; e @@ Tag };
        attribute k1 = x istype A;
        attribute k2 = x hastype A;
        attribute k3 = x as A;
        attribute k4 = x meta Tag;
        attribute n1 = 1;
        attribute n2 = 2;
        attribute o1 = x.y @ A;
        attribute o2 = (x) @ A;
        attribute o3 = x.metadata @ Tag;
        attribute o4 = $::x @@ Tag;
        attribute o5 = x @ A && y @@ Tag;
        attribute o6 = Pkg::'part' @@ Tag;
        attribute g1 = n1 + n2 @ A;
        attribute g2 = n1 < n2 @ A;
        attribute g3 = n1 == x @@ Tag;
        attribute g4 = not x @ A;
        attribute g5 = x @ A == true;
        attribute p1 = (@A).b;
        attribute p2 = @A || @B;
        attribute p3 = @Pkg::'part';
    }
    constraint k {
        in p : A;
        p @ A
    }
    calc c {
        in x : A;
        x @@ Tag
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 228) (line 11) (column 20) (len 3)) (segments (segment 0 (token "Pkg") (name "Pkg") (separator none) (span (offset 228) (line 11) (column 20) (len 3)))))
    (reference r1 (scope relative) (span (offset 233) (line 11) (column 25) (len 1)) (segments (segment 0 (token "M") (name "M") (separator none) (span (offset 233) (line 11) (column 25) (len 1)))))
    (reference r2 (scope relative) (span (offset 275) (line 13) (column 18) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 275) (line 13) (column 18) (len 1)))))
    (reference r3 (scope relative) (span (offset 295) (line 14) (column 18) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 295) (line 14) (column 18) (len 1)))))
    (reference r4 (scope relative) (span (offset 316) (line 15) (column 19) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 316) (line 15) (column 19) (len 1)))))
    (reference r5 (scope relative) (span (offset 348) (line 16) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 348) (line 16) (column 24) (len 1)))))
    (reference r6 (scope relative) (span (offset 352) (line 16) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 352) (line 16) (column 28) (len 1)))))
    (reference r7 (scope relative) (span (offset 378) (line 17) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 378) (line 17) (column 24) (len 1)))))
    (reference r8 (scope relative) (span (offset 382) (line 17) (column 28) (len 6)) (segments (segment 0 (token "Pkg") (name "Pkg") (separator none) (span (offset 382) (line 17) (column 28) (len 3))) (segment 1 (token "T") (name "T") (separator colon-colon) (span (offset 387) (line 17) (column 33) (len 1)))))
    (reference r9 (scope relative) (span (offset 413) (line 18) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 413) (line 18) (column 24) (len 1)))))
    (reference r10 (scope relative) (span (offset 417) (line 18) (column 28) (len 9)) (segments (segment 0 (token "'My Type'") (name "My Type") (separator none) (span (offset 417) (line 18) (column 28) (len 9)))))
    (reference r11 (scope relative) (span (offset 451) (line 19) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 451) (line 19) (column 24) (len 1)))))
    (reference r12 (scope relative) (span (offset 464) (line 19) (column 37) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 464) (line 19) (column 37) (len 1)))))
    (reference r13 (scope relative) (span (offset 490) (line 20) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 490) (line 20) (column 24) (len 1)))))
    (reference r14 (scope relative) (span (offset 495) (line 20) (column 29) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 495) (line 20) (column 29) (len 3)))))
    (reference r15 (scope relative) (span (offset 523) (line 21) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 523) (line 21) (column 24) (len 1)))))
    (reference r16 (scope relative) (span (offset 528) (line 21) (column 29) (len 6)) (segments (segment 0 (token "Pkg") (name "Pkg") (separator none) (span (offset 528) (line 21) (column 29) (len 3))) (segment 1 (token "M") (name "M") (separator colon-colon) (span (offset 533) (line 21) (column 34) (len 1)))))
    (reference r17 (scope relative) (span (offset 559) (line 22) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 559) (line 22) (column 24) (len 1)))))
    (reference r18 (scope absolute) (span (offset 564) (line 22) (column 29) (len 9)) (segments (segment 0 (token "Pkg") (name "Pkg") (separator none) (span (offset 567) (line 22) (column 32) (len 3))) (segment 1 (token "M") (name "M") (separator colon-colon) (span (offset 572) (line 22) (column 37) (len 1)))))
    (reference r19 (scope relative) (span (offset 598) (line 23) (column 24) (len 2)) (segments (segment 0 (token "xs") (name "xs") (separator none) (span (offset 598) (line 23) (column 24) (len 2)))))
    (reference r20 (scope relative) (span (offset 617) (line 23) (column 43) (len 1)) (segments (segment 0 (token "e") (name "e") (separator none) (span (offset 617) (line 23) (column 43) (len 1)))))
    (reference r21 (scope relative) (span (offset 622) (line 23) (column 48) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 622) (line 23) (column 48) (len 3)))))
    (reference r22 (scope relative) (span (offset 652) (line 24) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 652) (line 24) (column 24) (len 1)))))
    (reference r23 (scope relative) (span (offset 661) (line 24) (column 33) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 661) (line 24) (column 33) (len 1)))))
    (reference r24 (scope relative) (span (offset 687) (line 25) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 687) (line 25) (column 24) (len 1)))))
    (reference r25 (scope relative) (span (offset 697) (line 25) (column 34) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 697) (line 25) (column 34) (len 1)))))
    (reference r26 (scope relative) (span (offset 723) (line 26) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 723) (line 26) (column 24) (len 1)))))
    (reference r27 (scope relative) (span (offset 728) (line 26) (column 29) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 728) (line 26) (column 29) (len 1)))))
    (reference r28 (scope relative) (span (offset 754) (line 27) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 754) (line 27) (column 24) (len 1)))))
    (reference r29 (scope relative) (span (offset 761) (line 27) (column 31) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 761) (line 27) (column 31) (len 3)))))
    (reference r30 (scope relative) (span (offset 841) (line 30) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 841) (line 30) (column 24) (len 1)))))
    (reference r31 (scope relative) (span (offset 843) (line 30) (column 26) (len 1)) (segments (segment 0 (token "y") (name "y") (separator none) (span (offset 843) (line 30) (column 26) (len 1)))))
    (reference r32 (scope relative) (span (offset 847) (line 30) (column 30) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 847) (line 30) (column 30) (len 1)))))
    (reference r33 (scope relative) (span (offset 874) (line 31) (column 25) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 874) (line 31) (column 25) (len 1)))))
    (reference r34 (scope relative) (span (offset 879) (line 31) (column 30) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 879) (line 31) (column 30) (len 1)))))
    (reference r35 (scope relative) (span (offset 905) (line 32) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 905) (line 32) (column 24) (len 1)))))
    (reference r36 (scope relative) (span (offset 918) (line 32) (column 37) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 918) (line 32) (column 37) (len 3)))))
    (reference r37 (scope absolute) (span (offset 946) (line 33) (column 24) (len 4)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 949) (line 33) (column 27) (len 1)))))
    (reference r38 (scope relative) (span (offset 954) (line 33) (column 32) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 954) (line 33) (column 32) (len 3)))))
    (reference r39 (scope relative) (span (offset 982) (line 34) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 982) (line 34) (column 24) (len 1)))))
    (reference r40 (scope relative) (span (offset 986) (line 34) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 986) (line 34) (column 28) (len 1)))))
    (reference r41 (scope relative) (span (offset 992) (line 34) (column 34) (len 1)) (segments (segment 0 (token "y") (name "y") (separator none) (span (offset 992) (line 34) (column 34) (len 1)))))
    (reference r42 (scope relative) (span (offset 997) (line 34) (column 39) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 997) (line 34) (column 39) (len 3)))))
    (reference r43 (scope relative) (span (offset 1025) (line 35) (column 24) (len 11)) (segments (segment 0 (token "Pkg") (name "Pkg") (separator none) (span (offset 1025) (line 35) (column 24) (len 3))) (segment 1 (token "'part'") (name "part") (separator colon-colon) (span (offset 1030) (line 35) (column 29) (len 6)))))
    (reference r44 (scope relative) (span (offset 1040) (line 35) (column 39) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1040) (line 35) (column 39) (len 3)))))
    (reference r45 (scope relative) (span (offset 1068) (line 36) (column 24) (len 2)) (segments (segment 0 (token "n1") (name "n1") (separator none) (span (offset 1068) (line 36) (column 24) (len 2)))))
    (reference r46 (scope relative) (span (offset 1073) (line 36) (column 29) (len 2)) (segments (segment 0 (token "n2") (name "n2") (separator none) (span (offset 1073) (line 36) (column 29) (len 2)))))
    (reference r47 (scope relative) (span (offset 1078) (line 36) (column 34) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 1078) (line 36) (column 34) (len 1)))))
    (reference r48 (scope relative) (span (offset 1104) (line 37) (column 24) (len 2)) (segments (segment 0 (token "n1") (name "n1") (separator none) (span (offset 1104) (line 37) (column 24) (len 2)))))
    (reference r49 (scope relative) (span (offset 1109) (line 37) (column 29) (len 2)) (segments (segment 0 (token "n2") (name "n2") (separator none) (span (offset 1109) (line 37) (column 29) (len 2)))))
    (reference r50 (scope relative) (span (offset 1114) (line 37) (column 34) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 1114) (line 37) (column 34) (len 1)))))
    (reference r51 (scope relative) (span (offset 1140) (line 38) (column 24) (len 2)) (segments (segment 0 (token "n1") (name "n1") (separator none) (span (offset 1140) (line 38) (column 24) (len 2)))))
    (reference r52 (scope relative) (span (offset 1146) (line 38) (column 30) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 1146) (line 38) (column 30) (len 1)))))
    (reference r53 (scope relative) (span (offset 1151) (line 38) (column 35) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1151) (line 38) (column 35) (len 3)))))
    (reference r54 (scope relative) (span (offset 1183) (line 39) (column 28) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 1183) (line 39) (column 28) (len 1)))))
    (reference r55 (scope relative) (span (offset 1187) (line 39) (column 32) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 1187) (line 39) (column 32) (len 1)))))
    (reference r56 (scope relative) (span (offset 1213) (line 40) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 1213) (line 40) (column 24) (len 1)))))
    (reference r57 (scope relative) (span (offset 1217) (line 40) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 1217) (line 40) (column 28) (len 1)))))
    (reference r58 (scope relative) (span (offset 1253) (line 41) (column 26) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 1253) (line 41) (column 26) (len 1)))))
    (reference r59 (scope relative) (span (offset 1256) (line 41) (column 29) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 1256) (line 41) (column 29) (len 1)))))
    (reference r60 (scope relative) (span (offset 1283) (line 42) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 1283) (line 42) (column 25) (len 1)))))
    (reference r61 (scope relative) (span (offset 1289) (line 42) (column 31) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 1289) (line 42) (column 31) (len 1)))))
    (reference r62 (scope relative) (span (offset 1316) (line 43) (column 25) (len 11)) (segments (segment 0 (token "Pkg") (name "Pkg") (separator none) (span (offset 1316) (line 43) (column 25) (len 3))) (segment 1 (token "'part'") (name "part") (separator colon-colon) (span (offset 1321) (line 43) (column 30) (len 6)))))
    (reference r63 (scope relative) (span (offset 1380) (line 47) (column 9) (len 1)) (segments (segment 0 (token "p") (name "p") (separator none) (span (offset 1380) (line 47) (column 9) (len 1)))))
    (reference r64 (scope relative) (span (offset 1384) (line 47) (column 13) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 1384) (line 47) (column 13) (len 1)))))
    (reference r65 (scope relative) (span (offset 1420) (line 50) (column 16) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 1420) (line 50) (column 16) (len 1)))))
    (reference r66 (scope relative) (span (offset 1431) (line 51) (column 9) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 1431) (line 51) (column 9) (len 1)))))
    (reference r67 (scope relative) (span (offset 1436) (line 51) (column 14) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1436) (line 51) (column 14) (len 3)))))
  )
  (root (package (visibility none) (name "ClassificationOperators") (body brace (package (visibility none) (name "Pkg") (body brace (part-def (name "T") (modifiers) (body semicolon)) (part-def (name "My Type") (modifiers) (body semicolon)) (part-def (name "part") (modifiers) (body semicolon)) (metadata-def (name "M") (abstract false) (specializes none) (body semicolon)))) (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (import (visibility private) (target (span (span (offset 228) (line 11) (column 20) (len 7))) (all none) (ref r0) (shape (filter (recursive-suffix none) (members (filter-member (span (span (offset 231) (line 11) (column 23) (len 4))) (open (span (offset 231) (line 11) (column 23) (len 1))) (expression (expression (span (offset 232) (line 11) (column 24) (len 2)) (type-check (kind @) (operand none) (type (ref r1))))) (close (span (offset 234) (line 11) (column 26) (len 1)))))))) (body semicolon)) (part-def (name "Probe") (modifiers) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "x") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "y") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "xs") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (multiplicity (lower (expression (span (offset 318) (line 15) (column 21) (len 1)) (integer 0))) (upper (expression (span (offset 321) (line 15) (column 24) (len 1)) (infinity)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (attribute-usage (declaration-name "c1") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 348) (line 16) (column 24) (len 5)) (type-check (kind @) (operand (expression (span (offset 348) (line 16) (column 24) (len 1)) (ref r5))) (type (ref r6))))))) (body semicolon)) (attribute-usage (declaration-name "c2") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 378) (line 17) (column 24) (len 10)) (type-check (kind @) (operand (expression (span (offset 378) (line 17) (column 24) (len 1)) (ref r7))) (type (ref r8))))))) (body semicolon)) (attribute-usage (declaration-name "c3") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 413) (line 18) (column 24) (len 13)) (type-check (kind @) (operand (expression (span (offset 413) (line 18) (column 24) (len 1)) (ref r9))) (type (ref r10))))))) (body semicolon)) (attribute-usage (declaration-name "c4") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 451) (line 19) (column 24) (len 14)) (type-check (kind @) (operand (expression (span (offset 451) (line 19) (column 24) (len 1)) (ref r11))) (type (ref r12))))))) (body semicolon)) (attribute-usage (declaration-name "m1") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 490) (line 20) (column 24) (len 8)) (meta-classification (operand (ref r13)) (metaclass (ref r14))))))) (body semicolon)) (attribute-usage (declaration-name "m2") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 523) (line 21) (column 24) (len 11)) (meta-classification (operand (ref r15)) (metaclass (ref r16))))))) (body semicolon)) (attribute-usage (declaration-name "m3") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 559) (line 22) (column 24) (len 14)) (meta-classification (operand (ref r17)) (metaclass (ref r18))))))) (body semicolon)) (attribute-usage (declaration-name "s1") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 598) (line 23) (column 24) (len 29)) (collection-op (operator "select") (base (expression (span (offset 598) (line 23) (column 24) (len 2)) (ref r19))) (arguments) (brace-body (body (span (offset 609) (line 23) (column 35) (len 18)) (open-brace (span (offset 609) (line 23) (column 35) (len 1))) (parameters (parameter (span (offset 611) (line 23) (column 37) (len 5)) (direction in (span (offset 611) (line 23) (column 37) (len 2))) (reference-keyword none) (declaration (name "e") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none))) (terminator (semicolon (span (offset 615) (line 23) (column 41) (len 1)))))) (result (expression (span (offset 617) (line 23) (column 43) (len 8)) (meta-classification (operand (ref r20)) (metaclass (ref r21))))) (close-brace (span (offset 626) (line 23) (column 52) (len 1)))))))))) (body semicolon)) (attribute-usage (declaration-name "k1") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 652) (line 24) (column 24) (len 10)) (type-check (kind istype) (operand (expression (span (offset 652) (line 24) (column 24) (len 1)) (ref r22))) (type (ref r23))))))) (body semicolon)) (attribute-usage (declaration-name "k2") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 687) (line 25) (column 24) (len 11)) (type-check (kind hastype) (operand (expression (span (offset 687) (line 25) (column 24) (len 1)) (ref r24))) (type (ref r25))))))) (body semicolon)) (attribute-usage (declaration-name "k3") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 723) (line 26) (column 24) (len 6)) (type-check (kind as) (operand (expression (span (offset 723) (line 26) (column 24) (len 1)) (ref r26))) (type (ref r27))))))) (body semicolon)) (attribute-usage (declaration-name "k4") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 754) (line 27) (column 24) (len 10)) (meta-cast (base (expression (span (offset 754) (line 27) (column 24) (len 1)) (ref r28))) (metaclass (ref r29))))))) (body semicolon)) (attribute-usage (declaration-name "n1") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 789) (line 28) (column 24) (len 1)) (integer 1))))) (body semicolon)) (attribute-usage (declaration-name "n2") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 815) (line 29) (column 24) (len 1)) (integer 2))))) (body semicolon)) (attribute-usage (declaration-name "o1") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 841) (line 30) (column 24) (len 7)) (type-check (kind @) (operand (expression (span (offset 841) (line 30) (column 24) (len 3)) (member-access (base (expression (span (offset 841) (line 30) (column 24) (len 1)) (ref r30))) (separator dot) (member (ref r31))))) (type (ref r32))))))) (body semicolon)) (attribute-usage (declaration-name "o2") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 873) (line 31) (column 24) (len 7)) (type-check (kind @) (operand (expression (span (offset 873) (line 31) (column 24) (len 3)) (sequence (sequence-list (element first (expression (span (offset 874) (line 31) (column 25) (len 1)) (ref r33))))))) (type (ref r34))))))) (body semicolon)) (attribute-usage (declaration-name "o3") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 905) (line 32) (column 24) (len 16)) (type-check (kind @) (operand (expression (span (offset 905) (line 32) (column 24) (len 10)) (metadata-access (expression (span (offset 905) (line 32) (column 24) (len 1)) (ref r35))))) (type (ref r36))))))) (body semicolon)) (attribute-usage (declaration-name "o4") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 946) (line 33) (column 24) (len 11)) (meta-classification (operand (ref r37)) (metaclass (ref r38))))))) (body semicolon)) (attribute-usage (declaration-name "o5") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 982) (line 34) (column 24) (len 18)) (binary (operator "&&") (left (expression (span (offset 982) (line 34) (column 24) (len 5)) (type-check (kind @) (operand (expression (span (offset 982) (line 34) (column 24) (len 1)) (ref r39))) (type (ref r40))))) (right (expression (span (offset 992) (line 34) (column 34) (len 8)) (meta-classification (operand (ref r41)) (metaclass (ref r42)))))))))) (body semicolon)) (attribute-usage (declaration-name "o6") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1025) (line 35) (column 24) (len 18)) (meta-classification (operand (ref r43)) (metaclass (ref r44))))))) (body semicolon)) (attribute-usage (declaration-name "g1") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1068) (line 36) (column 24) (len 11)) (type-check (kind @) (operand (expression (span (offset 1068) (line 36) (column 24) (len 7)) (binary (operator "+") (left (expression (span (offset 1068) (line 36) (column 24) (len 2)) (ref r45))) (right (expression (span (offset 1073) (line 36) (column 29) (len 2)) (ref r46)))))) (type (ref r47))))))) (body semicolon)) (attribute-usage (declaration-name "g2") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1104) (line 37) (column 24) (len 11)) (type-check (kind @) (operand (expression (span (offset 1104) (line 37) (column 24) (len 7)) (binary (operator "<") (left (expression (span (offset 1104) (line 37) (column 24) (len 2)) (ref r48))) (right (expression (span (offset 1109) (line 37) (column 29) (len 2)) (ref r49)))))) (type (ref r50))))))) (body semicolon)) (attribute-usage (declaration-name "g3") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1140) (line 38) (column 24) (len 14)) (binary (operator "==") (left (expression (span (offset 1140) (line 38) (column 24) (len 2)) (ref r51))) (right (expression (span (offset 1146) (line 38) (column 30) (len 8)) (meta-classification (operand (ref r52)) (metaclass (ref r53)))))))))) (body semicolon)) (attribute-usage (declaration-name "g4") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1179) (line 39) (column 24) (len 9)) (type-check (kind @) (operand (expression (span (offset 1179) (line 39) (column 24) (len 5)) (unary (operator "not") (operand (expression (span (offset 1183) (line 39) (column 28) (len 1)) (ref r54)))))) (type (ref r55))))))) (body semicolon)) (attribute-usage (declaration-name "g5") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1213) (line 40) (column 24) (len 13)) (binary (operator "==") (left (expression (span (offset 1213) (line 40) (column 24) (len 5)) (type-check (kind @) (operand (expression (span (offset 1213) (line 40) (column 24) (len 1)) (ref r56))) (type (ref r57))))) (right (expression (span (offset 1222) (line 40) (column 33) (len 4)) (boolean true)))))))) (body semicolon)) (attribute-usage (declaration-name "p1") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1251) (line 41) (column 24) (len 6)) (member-access (base (expression (span (offset 1251) (line 41) (column 24) (len 4)) (sequence (sequence-list (element first (expression (span (offset 1252) (line 41) (column 25) (len 2)) (type-check (kind @) (operand none) (type (ref r58))))))))) (separator dot) (member (ref r59))))))) (body semicolon)) (attribute-usage (declaration-name "p2") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1282) (line 42) (column 24) (len 8)) (binary (operator "||") (left (expression (span (offset 1282) (line 42) (column 24) (len 2)) (type-check (kind @) (operand none) (type (ref r60))))) (right (expression (span (offset 1288) (line 42) (column 30) (len 2)) (type-check (kind @) (operand none) (type (ref r61)))))))))) (body semicolon)) (attribute-usage (declaration-name "p3") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1315) (line 43) (column 24) (len 12)) (type-check (kind @) (operand none) (type (ref r62))))))) (body semicolon)))) (constraint-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "k") (short-name none) (type none) (multiplicity none) (subsets none) (redefines none) (body brace (in-out-declaration) (expression (span (offset 1380) (line 47) (column 9) (len 5)) (type-check (kind @) (operand (expression (span (offset 1380) (line 47) (column 9) (len 1)) (ref r63))) (type (ref r64)))))) (calc-usage (name "c") (short-name none) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body brace (in-out (direction in) (kind none) (reference false) (declaration "x") (short-name none) (subsets none) (type (ref r65)) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (redefines none) (value none) (span (offset 1413) (line 50) (column 9) (len 9))) (expression (expression (span (offset 1431) (line 51) (column 9) (len 8)) (meta-classification (operand (ref r66)) (metaclass (ref r67))))))))))
)
~~~

# META
~~~sexpr
(snapshot (type malformed) (description "Dangling `@` or `@@`, prefix `@@` without an operand, non-QualifiedName `@@` operands (`x.y @@ Tag`, `(x) @@ Tag`), reserved targets (`x @ part`), and postfix chaining after `@`/`@@` (`x @ A.b`) are recovered as malformed nodes. So are `@@` operands that are not a bare QualifiedName because a tighter operator already applied (`-x @@ Tag`, `n1 + x @@ Tag`), a dangling `@@` inside an argument list (`f(x @@ )`), a reserved unquoted segment in the `@@` operand or operand-less `@` target (`Pkg::part @@ Tag`, `@Pkg::part`), postfixes on operand-less `@M` (`@A.b`, `@A()`), an operand-less `@M` under a prefix or a tighter operator (`n1 + @A`, `not @T`, which Pilot also rejects), a chained test (`x @ A @ A`), a second test after an unparenthesized legacy test (`not x istype A @ B`, `a + x istype A @ B`), and a reserved segment in a feature-reference operand (`Pkg::part @ A`) are recovered. The bitwise forms `a | b @ T`, `a | b + c @ T`, `a | b < c @ T`, `a & b <= c @ T`, `a & b @ T`, `a & b @@ Tag`, `a & b .. c @ T` and `x @ A | y @ B` are legal in KerML but refused as known gaps, because a test may not take an unsealed `|` or `&` into its operand (see docs/SYSML_V2_COMPLIANCE_GAP.md). `x @ A | n1` stays typed, because the test is sealed before the `|`. `(a | b) @ T`, `(a | b) < c @ T`, `a | (b @ T)`, `a & (b @@ Tag)` and `(x istype A) @ B` are the parenthesized forms that stay typed. Groups of malformed members are interleaved with valid siblings (quoted `'part'`, parenthesized `(@A).b`, `n1 == x @@ Tag`) that must stay typed in the AST; the malformed nodes must each appear in the AST (later diagnostics summarized by cascade suppression) while interleaved valid classification expressions stay typed and projected."))
~~~
# SOURCE
~~~sysml
package ClassificationOperatorsRecovery {
    part def A;
    metadata def Tag;
    part def Probe {
        part x : A;
        attribute bad1 = x @@ ;
        attribute ok1 = x @ A;
        attribute bad2 = x @ ;
        attribute ok2 = x @@ Tag;
        attribute bad3 = @@ Tag;
        attribute ok3 = x @ A;
        attribute bad4 = x.y @@ Tag;
        attribute ok4 = x @ A;
        attribute bad5 = (x) @@ Tag;
        attribute ok5 = x @ A;
        attribute bad6 = x @ part;
        attribute ok6 = x @ A;
        attribute bad7 = x @ A.b;
        attribute kept = x @ A;
        attribute n1 = 1;
        attribute bad8 = -x @@ Tag;
        attribute ok8 = x @@ Tag;
        attribute bad9 = n1 + x @@ Tag;
        attribute ok9 = n1 == x @@ Tag;
        attribute bad10 = f(x @@ );
        attribute ok10 = f(x @@ Tag);
        attribute bad11 = Pkg::part @@ Tag;
        attribute ok11 = Pkg::'part' @@ Tag;
        attribute bad12 = @Pkg::part;
        attribute ok12 = @Pkg::'part';
        attribute bad13 = @A.b;
        attribute ok13 = (@A).b;
        attribute bad14 = @A();
        attribute ok14 = @A or @Tag;
        attribute bad15 = x @ A @ A;
        attribute last = x @ A;
        attribute bad16 = a | b @ T;
        attribute ok16 = x @ A | n1;
        attribute bad17 = a | b + c @ T;
        attribute ok17 = (a | b) @ T;
        attribute bad18 = a | b < c @ T;
        attribute bad19 = a & b <= c @ T;
        attribute bad20 = x @ A | y @ B;
        attribute ok20 = a | (b @ T);
        attribute bad21 = not x istype A @ B;
        attribute bad22 = a + x istype A @ B;
        attribute ok22 = (x istype A) @ B;
        attribute bad23 = Pkg::part @ A;
        attribute bad24 = a & b @ T;
        attribute bad25 = a & b @@ Tag;
        attribute ok25 = a & (b @@ Tag);
        attribute bad26 = a & b .. c @ T;
        attribute bad27 = n1 + @A;
        attribute bad28 = not @T;
        attribute ok26 = (a | b) < c @ T;
        attribute bad29 = Pkg::part.y @ A;
        attribute bad30 = Pkg::part.metadata @ A;
        attribute bad31 = x.part @ A;
        attribute ok29 = Pkg::'part'.y @ A;
    }
    package Pkg {
        part def 'part';
    }
    calc def f {
        in v : A;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "classification_and_metaclassification_recovery.md"
    (diagnostics
      (diagnostic (code "recovered_part_def_body_element") (severity error) (category parseerror) (span (offset 129) (line 6) (column 9) (len 32)) (message "unexpected token in part definition body"))
      (diagnostic (code "recovery_cascade_suppressed") (severity warning) (category parseerror) (span (offset 129) (line 6) (column 9) (len 32)) (message "suppressed 30 cascading recovered diagnostics after earlier recovery errors"))
    )
  )
)
~~~
# FORMAT
~~~sysml
package ClassificationOperatorsRecovery {
    part def A;
    metadata def Tag;
    part def Probe {
        part x : A;
        attribute bad1 = x @@ ;
        attribute ok1 = x @ A;
        attribute bad2 = x @ ;
        attribute ok2 = x @@ Tag;
        attribute bad3 = @@ Tag;
        attribute ok3 = x @ A;
        attribute bad4 = x.y @@ Tag;
        attribute ok4 = x @ A;
        attribute bad5 = (x) @@ Tag;
        attribute ok5 = x @ A;
        attribute bad6 = x @ part;
        attribute ok6 = x @ A;
        attribute bad7 = x @ A.b;
        attribute kept = x @ A;
        attribute n1 = 1;
        attribute bad8 = -x @@ Tag;
        attribute ok8 = x @@ Tag;
        attribute bad9 = n1 + x @@ Tag;
        attribute ok9 = n1 == x @@ Tag;
        attribute bad10 = f(x @@ );
        attribute ok10 = f(x @@ Tag);
        attribute bad11 = Pkg::part @@ Tag;
        attribute ok11 = Pkg::'part' @@ Tag;
        attribute bad12 = @Pkg::part;
        attribute ok12 = @Pkg::'part';
        attribute bad13 = @A.b;
        attribute ok13 = (@A).b;
        attribute bad14 = @A();
        attribute ok14 = @A || @Tag;
        attribute bad15 = x @ A @ A;
        attribute last = x @ A;
        attribute bad16 = a | b @ T;
        attribute ok16 = x @ A | n1;
        attribute bad17 = a | b + c @ T;
        attribute ok17 = (a | b) @ T;
        attribute bad18 = a | b < c @ T;
        attribute bad19 = a & b <= c @ T;
        attribute bad20 = x @ A | y @ B;
        attribute ok20 = a | (b @ T);
        attribute bad21 = not x istype A @ B;
        attribute bad22 = a + x istype A @ B;
        attribute ok22 = (x istype A) @ B;
        attribute bad23 = Pkg::part @ A;
        attribute bad24 = a & b @ T;
        attribute bad25 = a & b @@ Tag;
        attribute ok25 = a & (b @@ Tag);
        attribute bad26 = a & b .. c @ T;
        attribute bad27 = n1 + @A;
        attribute bad28 = not @T;
        attribute ok26 = (a | b) < c @ T;
        attribute bad29 = Pkg::part.y @ A;
        attribute bad30 = Pkg::part.metadata @ A;
        attribute bad31 = x.part @ A;
        attribute ok29 = Pkg::'part'.y @ A;
    }
    package Pkg {
        part def 'part';
    }
    calc def f {
        in v : A;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 118) (line 5) (column 18) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 118) (line 5) (column 18) (len 1)))))
    (reference r1 (scope relative) (span (offset 177) (line 7) (column 25) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 177) (line 7) (column 25) (len 1)))))
    (reference r2 (scope relative) (span (offset 181) (line 7) (column 29) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 181) (line 7) (column 29) (len 1)))))
    (reference r3 (scope relative) (span (offset 239) (line 9) (column 25) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 239) (line 9) (column 25) (len 1)))))
    (reference r4 (scope relative) (span (offset 244) (line 9) (column 30) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 244) (line 9) (column 30) (len 3)))))
    (reference r5 (scope relative) (span (offset 306) (line 11) (column 25) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 306) (line 11) (column 25) (len 1)))))
    (reference r6 (scope relative) (span (offset 310) (line 11) (column 29) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 310) (line 11) (column 29) (len 1)))))
    (reference r7 (scope relative) (span (offset 374) (line 13) (column 25) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 374) (line 13) (column 25) (len 1)))))
    (reference r8 (scope relative) (span (offset 378) (line 13) (column 29) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 378) (line 13) (column 29) (len 1)))))
    (reference r9 (scope relative) (span (offset 442) (line 15) (column 25) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 442) (line 15) (column 25) (len 1)))))
    (reference r10 (scope relative) (span (offset 446) (line 15) (column 29) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 446) (line 15) (column 29) (len 1)))))
    (reference r11 (scope relative) (span (offset 508) (line 17) (column 25) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 508) (line 17) (column 25) (len 1)))))
    (reference r12 (scope relative) (span (offset 512) (line 17) (column 29) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 512) (line 17) (column 29) (len 1)))))
    (reference r13 (scope relative) (span (offset 574) (line 19) (column 26) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 574) (line 19) (column 26) (len 1)))))
    (reference r14 (scope relative) (span (offset 578) (line 19) (column 30) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 578) (line 19) (column 30) (len 1)))))
    (reference r15 (scope relative) (span (offset 667) (line 22) (column 25) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 667) (line 22) (column 25) (len 1)))))
    (reference r16 (scope relative) (span (offset 672) (line 22) (column 30) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 672) (line 22) (column 30) (len 3)))))
    (reference r17 (scope relative) (span (offset 741) (line 24) (column 25) (len 2)) (segments (segment 0 (token "n1") (name "n1") (separator none) (span (offset 741) (line 24) (column 25) (len 2)))))
    (reference r18 (scope relative) (span (offset 747) (line 24) (column 31) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 747) (line 24) (column 31) (len 1)))))
    (reference r19 (scope relative) (span (offset 752) (line 24) (column 36) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 752) (line 24) (column 36) (len 3)))))
    (reference r20 (scope relative) (span (offset 818) (line 26) (column 26) (len 1)) (segments (segment 0 (token "f") (name "f") (separator none) (span (offset 818) (line 26) (column 26) (len 1)))))
    (reference r21 (scope relative) (span (offset 820) (line 26) (column 28) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 820) (line 26) (column 28) (len 1)))))
    (reference r22 (scope relative) (span (offset 825) (line 26) (column 33) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 825) (line 26) (column 33) (len 3)))))
    (reference r23 (scope relative) (span (offset 900) (line 28) (column 26) (len 11)) (segments (segment 0 (token "Pkg") (name "Pkg") (separator none) (span (offset 900) (line 28) (column 26) (len 3))) (segment 1 (token "'part'") (name "part") (separator colon-colon) (span (offset 905) (line 28) (column 31) (len 6)))))
    (reference r24 (scope relative) (span (offset 915) (line 28) (column 41) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 915) (line 28) (column 41) (len 3)))))
    (reference r25 (scope relative) (span (offset 984) (line 30) (column 27) (len 11)) (segments (segment 0 (token "Pkg") (name "Pkg") (separator none) (span (offset 984) (line 30) (column 27) (len 3))) (segment 1 (token "'part'") (name "part") (separator colon-colon) (span (offset 989) (line 30) (column 32) (len 6)))))
    (reference r26 (scope relative) (span (offset 1056) (line 32) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 1056) (line 32) (column 28) (len 1)))))
    (reference r27 (scope relative) (span (offset 1059) (line 32) (column 31) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 1059) (line 32) (column 31) (len 1)))))
    (reference r28 (scope relative) (span (offset 1120) (line 34) (column 27) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 1120) (line 34) (column 27) (len 1)))))
    (reference r29 (scope relative) (span (offset 1126) (line 34) (column 33) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1126) (line 34) (column 33) (len 3)))))
    (reference r30 (scope relative) (span (offset 1193) (line 36) (column 26) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 1193) (line 36) (column 26) (len 1)))))
    (reference r31 (scope relative) (span (offset 1197) (line 36) (column 30) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 1197) (line 36) (column 30) (len 1)))))
    (reference r32 (scope relative) (span (offset 1262) (line 38) (column 26) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 1262) (line 38) (column 26) (len 1)))))
    (reference r33 (scope relative) (span (offset 1266) (line 38) (column 30) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 1266) (line 38) (column 30) (len 1)))))
    (reference r34 (scope relative) (span (offset 1270) (line 38) (column 34) (len 2)) (segments (segment 0 (token "n1") (name "n1") (separator none) (span (offset 1270) (line 38) (column 34) (len 2)))))
    (reference r35 (scope relative) (span (offset 1341) (line 40) (column 27) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 1341) (line 40) (column 27) (len 1)))))
    (reference r36 (scope relative) (span (offset 1345) (line 40) (column 31) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 1345) (line 40) (column 31) (len 1)))))
    (reference r37 (scope relative) (span (offset 1350) (line 40) (column 36) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 1350) (line 40) (column 36) (len 1)))))
    (reference r38 (scope relative) (span (offset 1502) (line 44) (column 26) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 1502) (line 44) (column 26) (len 1)))))
    (reference r39 (scope relative) (span (offset 1507) (line 44) (column 31) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 1507) (line 44) (column 31) (len 1)))))
    (reference r40 (scope relative) (span (offset 1511) (line 44) (column 35) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 1511) (line 44) (column 35) (len 1)))))
    (reference r41 (scope relative) (span (offset 1633) (line 47) (column 27) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 1633) (line 47) (column 27) (len 1)))))
    (reference r42 (scope relative) (span (offset 1642) (line 47) (column 36) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 1642) (line 47) (column 36) (len 1)))))
    (reference r43 (scope relative) (span (offset 1647) (line 47) (column 41) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 1647) (line 47) (column 41) (len 1)))))
    (reference r44 (scope relative) (span (offset 1793) (line 51) (column 26) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 1793) (line 51) (column 26) (len 1)))))
    (reference r45 (scope relative) (span (offset 1798) (line 51) (column 31) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 1798) (line 51) (column 31) (len 1)))))
    (reference r46 (scope relative) (span (offset 1803) (line 51) (column 36) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1803) (line 51) (column 36) (len 3)))))
    (reference r47 (scope relative) (span (offset 1946) (line 55) (column 27) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 1946) (line 55) (column 27) (len 1)))))
    (reference r48 (scope relative) (span (offset 1950) (line 55) (column 31) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 1950) (line 55) (column 31) (len 1)))))
    (reference r49 (scope relative) (span (offset 1955) (line 55) (column 36) (len 1)) (segments (segment 0 (token "c") (name "c") (separator none) (span (offset 1955) (line 55) (column 36) (len 1)))))
    (reference r50 (scope relative) (span (offset 1959) (line 55) (column 40) (len 1)) (segments (segment 0 (token "T") (name "T") (separator none) (span (offset 1959) (line 55) (column 40) (len 1)))))
    (reference r51 (scope relative) (span (offset 2118) (line 59) (column 26) (len 11)) (segments (segment 0 (token "Pkg") (name "Pkg") (separator none) (span (offset 2118) (line 59) (column 26) (len 3))) (segment 1 (token "'part'") (name "part") (separator colon-colon) (span (offset 2123) (line 59) (column 31) (len 6)))))
    (reference r52 (scope relative) (span (offset 2130) (line 59) (column 38) (len 1)) (segments (segment 0 (token "y") (name "y") (separator none) (span (offset 2130) (line 59) (column 38) (len 1)))))
    (reference r53 (scope relative) (span (offset 2134) (line 59) (column 42) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 2134) (line 59) (column 42) (len 1)))))
    (reference r54 (scope relative) (span (offset 2224) (line 65) (column 16) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 2224) (line 65) (column 16) (len 1)))))
  )
  (root (package (visibility none) (name "ClassificationOperatorsRecovery") (body brace (part-def (name "A") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (part-def (name "Probe") (modifiers) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "x") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad1 = x @@ ;") (span (offset 129) (line 6) (column 9) (len 32))) (attribute-usage (declaration-name "ok1") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 177) (line 7) (column 25) (len 5)) (type-check (kind @) (operand (expression (span (offset 177) (line 7) (column 25) (len 1)) (ref r1))) (type (ref r2))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad2 = x @ ;") (span (offset 192) (line 8) (column 9) (len 31))) (attribute-usage (declaration-name "ok2") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 239) (line 9) (column 25) (len 8)) (meta-classification (operand (ref r3)) (metaclass (ref r4))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad3 = @@ Tag;") (span (offset 257) (line 10) (column 9) (len 33))) (attribute-usage (declaration-name "ok3") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 306) (line 11) (column 25) (len 5)) (type-check (kind @) (operand (expression (span (offset 306) (line 11) (column 25) (len 1)) (ref r5))) (type (ref r6))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad4 = x.y @@ Tag;") (span (offset 321) (line 12) (column 9) (len 37))) (attribute-usage (declaration-name "ok4") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 374) (line 13) (column 25) (len 5)) (type-check (kind @) (operand (expression (span (offset 374) (line 13) (column 25) (len 1)) (ref r7))) (type (ref r8))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad5 = (x) @@ Tag;") (span (offset 389) (line 14) (column 9) (len 37))) (attribute-usage (declaration-name "ok5") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 442) (line 15) (column 25) (len 5)) (type-check (kind @) (operand (expression (span (offset 442) (line 15) (column 25) (len 1)) (ref r9))) (type (ref r10))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad6 = x @ part;") (span (offset 457) (line 16) (column 9) (len 35))) (attribute-usage (declaration-name "ok6") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 508) (line 17) (column 25) (len 5)) (type-check (kind @) (operand (expression (span (offset 508) (line 17) (column 25) (len 1)) (ref r11))) (type (ref r12))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad7 = x @ A.b;") (span (offset 523) (line 18) (column 9) (len 34))) (attribute-usage (declaration-name "kept") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 574) (line 19) (column 26) (len 5)) (type-check (kind @) (operand (expression (span (offset 574) (line 19) (column 26) (len 1)) (ref r13))) (type (ref r14))))))) (body semicolon)) (attribute-usage (declaration-name "n1") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 604) (line 20) (column 24) (len 1)) (integer 1))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad8 = -x @@ Tag;") (span (offset 615) (line 21) (column 9) (len 36))) (attribute-usage (declaration-name "ok8") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 667) (line 22) (column 25) (len 8)) (meta-classification (operand (ref r15)) (metaclass (ref r16))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad9 = n1 + x @@ Tag;") (span (offset 685) (line 23) (column 9) (len 40))) (attribute-usage (declaration-name "ok9") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 741) (line 24) (column 25) (len 14)) (binary (operator "==") (left (expression (span (offset 741) (line 24) (column 25) (len 2)) (ref r17))) (right (expression (span (offset 747) (line 24) (column 31) (len 8)) (meta-classification (operand (ref r18)) (metaclass (ref r19)))))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad10 = f(x @@ );") (span (offset 765) (line 25) (column 9) (len 36))) (attribute-usage (declaration-name "ok10") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 818) (line 26) (column 26) (len 11)) (invocation (callee (expression (span (offset 818) (line 26) (column 26) (len 1)) (ref r20))) (arguments (argument (parameter none) (value (expression (span (offset 820) (line 26) (column 28) (len 8)) (meta-classification (operand (ref r21)) (metaclass (ref r22)))))))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad11 = Pkg::part @@ Tag;") (span (offset 839) (line 27) (column 9) (len 44))) (attribute-usage (declaration-name "ok11") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 900) (line 28) (column 26) (len 18)) (meta-classification (operand (ref r23)) (metaclass (ref r24))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad12 = @Pkg::part;") (span (offset 928) (line 29) (column 9) (len 38))) (attribute-usage (declaration-name "ok12") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 983) (line 30) (column 26) (len 12)) (type-check (kind @) (operand none) (type (ref r25))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad13 = @A.b;") (span (offset 1005) (line 31) (column 9) (len 32))) (attribute-usage (declaration-name "ok13") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1054) (line 32) (column 26) (len 6)) (member-access (base (expression (span (offset 1054) (line 32) (column 26) (len 4)) (sequence (sequence-list (element first (expression (span (offset 1055) (line 32) (column 27) (len 2)) (type-check (kind @) (operand none) (type (ref r26))))))))) (separator dot) (member (ref r27))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad14 = @A();") (span (offset 1070) (line 33) (column 9) (len 32))) (attribute-usage (declaration-name "ok14") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1119) (line 34) (column 26) (len 10)) (binary (operator "||") (left (expression (span (offset 1119) (line 34) (column 26) (len 2)) (type-check (kind @) (operand none) (type (ref r28))))) (right (expression (span (offset 1125) (line 34) (column 32) (len 4)) (type-check (kind @) (operand none) (type (ref r29)))))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad15 = x @ A @ A;") (span (offset 1139) (line 35) (column 9) (len 37))) (attribute-usage (declaration-name "last") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1193) (line 36) (column 26) (len 5)) (type-check (kind @) (operand (expression (span (offset 1193) (line 36) (column 26) (len 1)) (ref r30))) (type (ref r31))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad16 = a | b @ T;") (span (offset 1208) (line 37) (column 9) (len 37))) (attribute-usage (declaration-name "ok16") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1262) (line 38) (column 26) (len 10)) (binary (operator "|") (left (expression (span (offset 1262) (line 38) (column 26) (len 5)) (type-check (kind @) (operand (expression (span (offset 1262) (line 38) (column 26) (len 1)) (ref r32))) (type (ref r33))))) (right (expression (span (offset 1270) (line 38) (column 34) (len 2)) (ref r34)))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad17 = a | b + c @ T;") (span (offset 1282) (line 39) (column 9) (len 41))) (attribute-usage (declaration-name "ok17") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1340) (line 40) (column 26) (len 11)) (type-check (kind @) (operand (expression (span (offset 1340) (line 40) (column 26) (len 7)) (sequence (sequence-list (element first (expression (span (offset 1341) (line 40) (column 27) (len 5)) (binary (operator "|") (left (expression (span (offset 1341) (line 40) (column 27) (len 1)) (ref r35))) (right (expression (span (offset 1345) (line 40) (column 31) (len 1)) (ref r36)))))))))) (type (ref r37))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad18 = a | b < c @ T;") (span (offset 1361) (line 41) (column 9) (len 41))) (malformed (code "recovered_part_def_body_element") (found "attribute bad19 = a & b <= c @ T;") (span (offset 1402) (line 42) (column 9) (len 42))) (malformed (code "recovered_part_def_body_element") (found "attribute bad20 = x @ A | y @ B;") (span (offset 1444) (line 43) (column 9) (len 41))) (attribute-usage (declaration-name "ok20") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1502) (line 44) (column 26) (len 11)) (binary (operator "|") (left (expression (span (offset 1502) (line 44) (column 26) (len 1)) (ref r38))) (right (expression (span (offset 1506) (line 44) (column 30) (len 7)) (sequence (sequence-list (element first (expression (span (offset 1507) (line 44) (column 31) (len 5)) (type-check (kind @) (operand (expression (span (offset 1507) (line 44) (column 31) (len 1)) (ref r39))) (type (ref r40)))))))))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad21 = not x istype A @ B;") (span (offset 1523) (line 45) (column 9) (len 46))) (malformed (code "recovered_part_def_body_element") (found "attribute bad22 = a + x istype A @ B;") (span (offset 1569) (line 46) (column 9) (len 46))) (attribute-usage (declaration-name "ok22") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1632) (line 47) (column 26) (len 16)) (type-check (kind @) (operand (expression (span (offset 1632) (line 47) (column 26) (len 12)) (sequence (sequence-list (element first (expression (span (offset 1633) (line 47) (column 27) (len 10)) (type-check (kind istype) (operand (expression (span (offset 1633) (line 47) (column 27) (len 1)) (ref r41))) (type (ref r42))))))))) (type (ref r43))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad23 = Pkg::part @ A;") (span (offset 1658) (line 48) (column 9) (len 41))) (malformed (code "recovered_part_def_body_element") (found "attribute bad24 = a & b @ T;") (span (offset 1699) (line 49) (column 9) (len 37))) (malformed (code "recovered_part_def_body_element") (found "attribute bad25 = a & b @@ Tag;") (span (offset 1736) (line 50) (column 9) (len 40))) (attribute-usage (declaration-name "ok25") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1793) (line 51) (column 26) (len 14)) (binary (operator "&") (left (expression (span (offset 1793) (line 51) (column 26) (len 1)) (ref r44))) (right (expression (span (offset 1797) (line 51) (column 30) (len 10)) (sequence (sequence-list (element first (expression (span (offset 1798) (line 51) (column 31) (len 8)) (meta-classification (operand (ref r45)) (metaclass (ref r46)))))))))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad26 = a & b .. c @ T;") (span (offset 1817) (line 52) (column 9) (len 42))) (malformed (code "recovered_part_def_body_element") (found "attribute bad27 = n1 + @A;") (span (offset 1859) (line 53) (column 9) (len 35))) (malformed (code "recovered_part_def_body_element") (found "attribute bad28 = not @T;") (span (offset 1894) (line 54) (column 9) (len 34))) (attribute-usage (declaration-name "ok26") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1945) (line 55) (column 26) (len 15)) (type-check (kind @) (operand (expression (span (offset 1945) (line 55) (column 26) (len 11)) (binary (operator "<") (left (expression (span (offset 1945) (line 55) (column 26) (len 7)) (sequence (sequence-list (element first (expression (span (offset 1946) (line 55) (column 27) (len 5)) (binary (operator "|") (left (expression (span (offset 1946) (line 55) (column 27) (len 1)) (ref r47))) (right (expression (span (offset 1950) (line 55) (column 31) (len 1)) (ref r48)))))))))) (right (expression (span (offset 1955) (line 55) (column 36) (len 1)) (ref r49)))))) (type (ref r50))))))) (body semicolon)) (malformed (code "recovered_part_def_body_element") (found "attribute bad29 = Pkg::part.y @ A;") (span (offset 1970) (line 56) (column 9) (len 43))) (malformed (code "recovered_part_def_body_element") (found "attribute bad30 = Pkg::part.metadata @ A;") (span (offset 2013) (line 57) (column 9) (len 50))) (malformed (code "recovered_part_def_body_element") (found "attribute bad31 = x.part @ A;") (span (offset 2063) (line 58) (column 9) (len 38))) (attribute-usage (declaration-name "ok29") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 2118) (line 59) (column 26) (len 17)) (type-check (kind @) (operand (expression (span (offset 2118) (line 59) (column 26) (len 13)) (member-access (base (expression (span (offset 2118) (line 59) (column 26) (len 11)) (ref r51))) (separator dot) (member (ref r52))))) (type (ref r53))))))) (body semicolon)))) (package (visibility none) (name "Pkg") (body brace (part-def (name "part") (modifiers) (body semicolon)))) (calc-def (name "f") (modifiers) (body brace (in-out (direction in) (kind none) (reference false) (declaration "v") (short-name none) (subsets none) (type (ref r54)) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (redefines none) (value none) (span (offset 2217) (line 65) (column 9) (len 9))))))))
)
~~~

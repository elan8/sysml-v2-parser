# META
~~~sexpr
(snapshot (type semantic) (description "ActionNodeMember visibility is preserved on fork, join, merge, and decide in action, calculation, and case bodies. SysML v2 clauses 8.2.2.17.1, 8.2.2.17.3 and 8.2.2.19."))
~~~
# SOURCE
~~~sysml
package VisibleControls {
    action def A {
        private fork split;
        protected join combine;
        public merge mergeBranches;
        private decide choose;
        fork visibleByDefault;
    }
    action a {
        private fork split;
    }
    calc def C {
        private join combine;
    }
    use case def Scenario {
        protected decide choose;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_member_visibility.md"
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
    (reference r0 (scope relative) (span (offset 66) (line 3) (column 22) (len 5)) (segments (segment 0 (token "split") (name "split") (separator none) (span (offset 66) (line 3) (column 22) (len 5)))))
    (reference r1 (scope relative) (span (offset 96) (line 4) (column 24) (len 7)) (segments (segment 0 (token "combine") (name "combine") (separator none) (span (offset 96) (line 4) (column 24) (len 7)))))
    (reference r2 (scope relative) (span (offset 126) (line 5) (column 22) (len 13)) (segments (segment 0 (token "mergeBranches") (name "mergeBranches") (separator none) (span (offset 126) (line 5) (column 22) (len 13)))))
    (reference r3 (scope relative) (span (offset 164) (line 6) (column 24) (len 6)) (segments (segment 0 (token "choose") (name "choose") (separator none) (span (offset 164) (line 6) (column 24) (len 6)))))
    (reference r4 (scope relative) (span (offset 185) (line 7) (column 14) (len 16)) (segments (segment 0 (token "visibleByDefault") (name "visibleByDefault") (separator none) (span (offset 185) (line 7) (column 14) (len 16)))))
    (reference r5 (scope relative) (span (offset 245) (line 10) (column 22) (len 5)) (segments (segment 0 (token "split") (name "split") (separator none) (span (offset 245) (line 10) (column 22) (len 5)))))
    (reference r6 (scope relative) (span (offset 296) (line 13) (column 22) (len 7)) (segments (segment 0 (token "combine") (name "combine") (separator none) (span (offset 296) (line 13) (column 22) (len 7)))))
    (reference r7 (scope relative) (span (offset 364) (line 16) (column 26) (len 6)) (segments (segment 0 (token "choose") (name "choose") (separator none) (span (offset 364) (line 16) (column 26) (len 6)))))
  )
  (root (package (visibility none) (name "VisibleControls") (body brace (action-def (name "A") (modifiers) (specializes none) (body brace (fork (visibility private (span (offset 53) (line 3) (column 9) (len 8))) (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (named (expression (span (offset 66) (line 3) (column 22) (len 5)) (ref r0)))) (body semicolon (span (span (offset 71) (line 3) (column 27) (len 1))))) (join (visibility protected (span (offset 81) (line 4) (column 9) (len 10))) (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (named (expression (span (offset 96) (line 4) (column 24) (len 7)) (ref r1)))) (body semicolon (span (span (offset 103) (line 4) (column 31) (len 1))))) (merge (visibility public (span (offset 113) (line 5) (column 9) (len 7))) (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (named (expression (span (offset 126) (line 5) (column 22) (len 13)) (ref r2)))) (body semicolon (span (span (offset 139) (line 5) (column 35) (len 1))))) (decide (visibility private (span (offset 149) (line 6) (column 9) (len 8))) (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (named (expression (span (offset 164) (line 6) (column 24) (len 6)) (ref r3)))) (body semicolon (span (span (offset 170) (line 6) (column 30) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (named (expression (span (offset 185) (line 7) (column 14) (len 16)) (ref r4)))) (body semicolon (span (span (offset 201) (line 7) (column 30) (len 1))))))) (action-usage (keyword action) (name "a") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (fork (visibility private (span (offset 232) (line 10) (column 9) (len 8))) (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (named (expression (span (offset 245) (line 10) (column 22) (len 5)) (ref r5)))) (body semicolon (span (span (offset 250) (line 10) (column 27) (len 1))))))) (calc-def (name "C") (modifiers) (body brace (join (visibility private (span (offset 283) (line 13) (column 9) (len 8))) (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (named (expression (span (offset 296) (line 13) (column 22) (len 7)) (ref r6)))) (body semicolon (span (span (offset 303) (line 13) (column 29) (len 1))))))) (use-case-def (name "Scenario") (modifiers) (body brace (decide (visibility protected (span (offset 347) (line 16) (column 9) (len 10))) (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (named (expression (span (offset 364) (line 16) (column 26) (len 6)) (ref r7)))) (body semicolon (span (span (offset 370) (line 16) (column 32) (len 1))))))))))
)
~~~

# META
~~~sexpr
(snapshot (type semantic) (description "Standalone and declared connections retain occurrence prefixes, connector shapes, named ends, and body members."))
~~~
# SOURCE
~~~sysml
package CauseAndEffect {
    private #multicausation connect (cause ::> input, effect references output) {
        doc /* A standalone two-ended parenthesized connector. */
    }
    #multicausation connect (cause1 ::> input1, cause2 ::> input2, effect ::> output);
    connection grouped connect (input1, input2, output);
    connection binary connect input to output;
    part mechanism {
        #multicausation connect (input1, input2, output);
        connect input to output;
    }
    connection def Assembly {
        protected #multicausation connect (input1, input2, output);
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "standalone_nary_connectors.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package CauseAndEffect {
    private #multicausation connect (cause ::> input, effect references output) {
        doc
        /* A standalone two-ended parenthesized connector. */
    }
    #multicausation connect (cause1 ::> input1, cause2 ::> input2, effect ::> output);
    connection grouped connect (input1, input2, output);
    connection binary connect input to output;
    part mechanism {
        #multicausation connect (input1, input2, output);
        connect input to output;
    }
    connection def Assembly {
        protected #multicausation connect (input1, input2, output);
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 38) (line 2) (column 14) (len 14)) (segments (segment 0 (token "multicausation") (name "multicausation") (separator none) (span (offset 38) (line 2) (column 14) (len 14)))))
    (reference r1 (scope relative) (span (offset 72) (line 2) (column 48) (len 5)) (segments (segment 0 (token "input") (name "input") (separator none) (span (offset 72) (line 2) (column 48) (len 5)))))
    (reference r2 (scope relative) (span (offset 97) (line 2) (column 73) (len 6)) (segments (segment 0 (token "output") (name "output") (separator none) (span (offset 97) (line 2) (column 73) (len 6)))))
    (reference r3 (scope relative) (span (offset 184) (line 5) (column 6) (len 14)) (segments (segment 0 (token "multicausation") (name "multicausation") (separator none) (span (offset 184) (line 5) (column 6) (len 14)))))
    (reference r4 (scope relative) (span (offset 219) (line 5) (column 41) (len 6)) (segments (segment 0 (token "input1") (name "input1") (separator none) (span (offset 219) (line 5) (column 41) (len 6)))))
    (reference r5 (scope relative) (span (offset 238) (line 5) (column 60) (len 6)) (segments (segment 0 (token "input2") (name "input2") (separator none) (span (offset 238) (line 5) (column 60) (len 6)))))
    (reference r6 (scope relative) (span (offset 257) (line 5) (column 79) (len 6)) (segments (segment 0 (token "output") (name "output") (separator none) (span (offset 257) (line 5) (column 79) (len 6)))))
    (reference r7 (scope relative) (span (offset 298) (line 6) (column 33) (len 6)) (segments (segment 0 (token "input1") (name "input1") (separator none) (span (offset 298) (line 6) (column 33) (len 6)))))
    (reference r8 (scope relative) (span (offset 306) (line 6) (column 41) (len 6)) (segments (segment 0 (token "input2") (name "input2") (separator none) (span (offset 306) (line 6) (column 41) (len 6)))))
    (reference r9 (scope relative) (span (offset 314) (line 6) (column 49) (len 6)) (segments (segment 0 (token "output") (name "output") (separator none) (span (offset 314) (line 6) (column 49) (len 6)))))
    (reference r10 (scope relative) (span (offset 353) (line 7) (column 31) (len 5)) (segments (segment 0 (token "input") (name "input") (separator none) (span (offset 353) (line 7) (column 31) (len 5)))))
    (reference r11 (scope relative) (span (offset 362) (line 7) (column 40) (len 6)) (segments (segment 0 (token "output") (name "output") (separator none) (span (offset 362) (line 7) (column 40) (len 6)))))
    (reference r12 (scope relative) (span (offset 537) (line 13) (column 20) (len 14)) (segments (segment 0 (token "multicausation") (name "multicausation") (separator none) (span (offset 537) (line 13) (column 20) (len 14)))))
    (reference r13 (scope relative) (span (offset 561) (line 13) (column 44) (len 6)) (segments (segment 0 (token "input1") (name "input1") (separator none) (span (offset 561) (line 13) (column 44) (len 6)))))
    (reference r14 (scope relative) (span (offset 569) (line 13) (column 52) (len 6)) (segments (segment 0 (token "input2") (name "input2") (separator none) (span (offset 569) (line 13) (column 52) (len 6)))))
    (reference r15 (scope relative) (span (offset 577) (line 13) (column 60) (len 6)) (segments (segment 0 (token "output") (name "output") (separator none) (span (offset 577) (line 13) (column 60) (len 6)))))
  )
  (root (package (visibility none) (name "CauseAndEffect") (body brace (connect (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions (ref r0))) (visibility private) (nary (end (end-span (span (offset 62) (line 2) (column 38) (len 15))) (declared-name "cause") (operator ::>) (expression (span (offset 72) (line 2) (column 48) (len 5)) (ref r1))) (end (end-span (span (offset 79) (line 2) (column 55) (len 24))) (declared-name "effect") (operator references) (expression (span (offset 97) (line 2) (column 73) (len 6)) (ref r2)))) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 121) (line 3) (column 15) (len 49)) (normalized "A standalone two-ended parenthesized connector. ")))) (subsets none) (redefines none)) (connect (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions (ref r3))) (visibility none) (nary (end (end-span (span (offset 208) (line 5) (column 30) (len 17))) (declared-name "cause1") (operator ::>) (expression (span (offset 219) (line 5) (column 41) (len 6)) (ref r4))) (end (end-span (span (offset 227) (line 5) (column 49) (len 17))) (declared-name "cause2") (operator ::>) (expression (span (offset 238) (line 5) (column 60) (len 6)) (ref r5))) (end (end-span (span (offset 246) (line 5) (column 68) (len 17))) (declared-name "effect") (operator ::>) (expression (span (offset 257) (line 5) (column 79) (len 6)) (ref r6)))) (body semicolon) (subsets none) (redefines none)) (connection-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "grouped") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (connect (nary (end (expression (span (offset 298) (line 6) (column 33) (len 6)) (ref r7))) (end (expression (span (offset 306) (line 6) (column 41) (len 6)) (ref r8))) (end (expression (span (offset 314) (line 6) (column 49) (len 6)) (ref r9))))) (body semicolon)) (connection-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "binary") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (connect (binary (from (expression (span (offset 353) (line 7) (column 31) (len 5)) (ref r10))) (to (expression (span (offset 362) (line 7) (column 40) (len 6)) (ref r11))))) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "mechanism") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (connect) (connect))) (connection-def (name "Assembly") (modifiers) (extensions) (specializes none) (body brace (connect (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions (ref r12))) (visibility protected) (nary (end (expression (span (offset 561) (line 13) (column 44) (len 6)) (ref r13))) (end (expression (span (offset 569) (line 13) (column 52) (len 6)) (ref r14))) (end (expression (span (offset 577) (line 13) (column 60) (len 6)) (ref r15)))) (body semicolon)))))))
)
~~~

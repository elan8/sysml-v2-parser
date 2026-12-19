# META
~~~sexpr
(snapshot (type semantic) (description "Occurrence bodies (`occurrence def`, `occurrence`, `event occurrence`, `snapshot`, `timeslice`) accept named, unnamed and #Tag-prefixed dependency members. The named and unnamed ones are typed Dependency elements with client and supplier references; the #Tag prefix is currently projected as a sibling prefix metadata member, not as metadata owned by the dependency."))
~~~
# SOURCE
~~~sysml
package OccurrenceDependencies {
    part def A;
    part def B;
    metadata def Tag;
    occurrence def O {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    occurrence o {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    event occurrence e {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    snapshot s {
        dependency d1 from A to B;
        dependency from A to B;
        #Tag
        dependency d2 from A to B;
    }
    timeslice t {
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
  (document "dependency_in_occurrence_bodies.md"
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
    (reference r0 (scope relative) (span (offset 137) (line 6) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 137) (line 6) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 142) (line 6) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 142) (line 6) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 169) (line 7) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 169) (line 7) (column 25) (len 1)))))
    (reference r3 (scope relative) (span (offset 174) (line 7) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 174) (line 7) (column 30) (len 1)))))
    (reference r4 (scope relative) (span (offset 186) (line 8) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 186) (line 8) (column 10) (len 3)))))
    (reference r5 (scope relative) (span (offset 217) (line 9) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 217) (line 9) (column 28) (len 1)))))
    (reference r6 (scope relative) (span (offset 222) (line 9) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 222) (line 9) (column 33) (len 1)))))
    (reference r7 (scope relative) (span (offset 277) (line 12) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 277) (line 12) (column 28) (len 1)))))
    (reference r8 (scope relative) (span (offset 282) (line 12) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 282) (line 12) (column 33) (len 1)))))
    (reference r9 (scope relative) (span (offset 309) (line 13) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 309) (line 13) (column 25) (len 1)))))
    (reference r10 (scope relative) (span (offset 314) (line 13) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 314) (line 13) (column 30) (len 1)))))
    (reference r11 (scope relative) (span (offset 326) (line 14) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 326) (line 14) (column 10) (len 3)))))
    (reference r12 (scope relative) (span (offset 357) (line 15) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 357) (line 15) (column 28) (len 1)))))
    (reference r13 (scope relative) (span (offset 362) (line 15) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 362) (line 15) (column 33) (len 1)))))
    (reference r14 (scope relative) (span (offset 423) (line 18) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 423) (line 18) (column 28) (len 1)))))
    (reference r15 (scope relative) (span (offset 428) (line 18) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 428) (line 18) (column 33) (len 1)))))
    (reference r16 (scope relative) (span (offset 455) (line 19) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 455) (line 19) (column 25) (len 1)))))
    (reference r17 (scope relative) (span (offset 460) (line 19) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 460) (line 19) (column 30) (len 1)))))
    (reference r18 (scope relative) (span (offset 472) (line 20) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 472) (line 20) (column 10) (len 3)))))
    (reference r19 (scope relative) (span (offset 503) (line 21) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 503) (line 21) (column 28) (len 1)))))
    (reference r20 (scope relative) (span (offset 508) (line 21) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 508) (line 21) (column 33) (len 1)))))
    (reference r21 (scope relative) (span (offset 561) (line 24) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 561) (line 24) (column 28) (len 1)))))
    (reference r22 (scope relative) (span (offset 566) (line 24) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 566) (line 24) (column 33) (len 1)))))
    (reference r23 (scope relative) (span (offset 593) (line 25) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 593) (line 25) (column 25) (len 1)))))
    (reference r24 (scope relative) (span (offset 598) (line 25) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 598) (line 25) (column 30) (len 1)))))
    (reference r25 (scope relative) (span (offset 610) (line 26) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 610) (line 26) (column 10) (len 3)))))
    (reference r26 (scope relative) (span (offset 641) (line 27) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 641) (line 27) (column 28) (len 1)))))
    (reference r27 (scope relative) (span (offset 646) (line 27) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 646) (line 27) (column 33) (len 1)))))
    (reference r28 (scope relative) (span (offset 700) (line 30) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 700) (line 30) (column 28) (len 1)))))
    (reference r29 (scope relative) (span (offset 705) (line 30) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 705) (line 30) (column 33) (len 1)))))
    (reference r30 (scope relative) (span (offset 732) (line 31) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 732) (line 31) (column 25) (len 1)))))
    (reference r31 (scope relative) (span (offset 737) (line 31) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 737) (line 31) (column 30) (len 1)))))
    (reference r32 (scope relative) (span (offset 749) (line 32) (column 10) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 749) (line 32) (column 10) (len 3)))))
    (reference r33 (scope relative) (span (offset 780) (line 33) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 780) (line 33) (column 28) (len 1)))))
    (reference r34 (scope relative) (span (offset 785) (line 33) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 785) (line 33) (column 33) (len 1)))))
  )
  (root (package (visibility none) (name "OccurrenceDependencies") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (occurrence-def (name "O") (short-name none) (modifiers) (specializes none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)) (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)) (metadata-keyword-usage (type (ref r4)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r5)) (suppliers (ref r6)) (body semicolon)))) (occurrence (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration "o") (short-name none) (target none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r7)) (suppliers (ref r8)) (body semicolon)) (dependency (identification none) (clients (ref r9)) (suppliers (ref r10)) (body semicolon)) (metadata-keyword-usage (type (ref r11)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r12)) (suppliers (ref r13)) (body semicolon)))) (occurrence (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (event true) (declaration "e") (short-name none) (target none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r14)) (suppliers (ref r15)) (body semicolon)) (dependency (identification none) (clients (ref r16)) (suppliers (ref r17)) (body semicolon)) (metadata-keyword-usage (type (ref r18)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r19)) (suppliers (ref r20)) (body semicolon)))) (occurrence (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion snapshot) (extensions)) (declaration "s") (short-name none) (target none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r21)) (suppliers (ref r22)) (body semicolon)) (dependency (identification none) (clients (ref r23)) (suppliers (ref r24)) (body semicolon)) (metadata-keyword-usage (type (ref r25)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r26)) (suppliers (ref r27)) (body semicolon)))) (occurrence (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion timeslice) (extensions)) (declaration "t") (short-name none) (target none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r28)) (suppliers (ref r29)) (body semicolon)) (dependency (identification none) (clients (ref r30)) (suppliers (ref r31)) (body semicolon)) (metadata-keyword-usage (type (ref r32)) (body none)) (dependency (identification (short-name none) (name "d2")) (clients (ref r33)) (suppliers (ref r34)) (body semicolon)))))))
)
~~~

# META
~~~sexpr
(snapshot (type malformed) (description "In KerML, a dangling `@@`, a non-QualifiedName `@@` operand (`x.y @@ M`, `-x @@ M`), a chained test (`x @ A @ A`) and a postfix on operand-less `@A` (`@A.b`) are recovered as malformed classifier body members. Each of the five malformed members carries its own visible diagnostic, all with the generic `unexpected keyword 'feature' in calc body` wording (a pre-existing message that names the wrong scope, not changed here). Every malformed node must appear in the AST while the valid features after each one stay typed.") (name-language kerml))
~~~
# SOURCE
~~~sysml
package KermlClassificationRecovery {
    classifier A;
    metaclass M;
    feature x : A;
    classifier Probe {
        feature bad1 = x @@ ;
        feature ok1 = x @@ M;
        feature bad2 = x.y @@ M;
        feature ok2 = x.y @ A;
        feature bad3 = -x @@ M;
        feature ok3 = x @ A;
        feature bad4 = x @ A @ A;
        feature ok4 = (@A).b;
        feature bad5 = @A.b;
        feature kept = x @ A;
        feature bad6 = x @ A + 1;
        feature ok6 = (x @ A) + 1;
    }
    classifier TailProbe {
        x @ A + 1;
        feature ok7 = x @ A;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "classification_and_metaclassification_recovery.md"
    (diagnostics
      (diagnostic (code "unexpected_keyword_in_scope") (severity error) (category parseerror) (span (offset 123) (line 6) (column 9) (len 30)) (message "unexpected keyword `feature` in calc body"))
      (diagnostic (code "unexpected_keyword_in_scope") (severity error) (category parseerror) (span (offset 183) (line 8) (column 9) (len 33)) (message "unexpected keyword `feature` in calc body"))
      (diagnostic (code "unexpected_keyword_in_scope") (severity error) (category parseerror) (span (offset 247) (line 10) (column 9) (len 32)) (message "unexpected keyword `feature` in calc body"))
      (diagnostic (code "unexpected_keyword_in_scope") (severity error) (category parseerror) (span (offset 308) (line 12) (column 9) (len 34)) (message "unexpected keyword `feature` in calc body"))
      (diagnostic (code "unexpected_keyword_in_scope") (severity error) (category parseerror) (span (offset 372) (line 14) (column 9) (len 29)) (message "unexpected keyword `feature` in calc body"))
      (diagnostic (code "unexpected_keyword_in_scope") (severity error) (category parseerror) (span (offset 431) (line 16) (column 9) (len 34)) (message "unexpected keyword `feature` in calc body"))
      (diagnostic (code "unrecognized_declaration_in_scope") (severity error) (category parseerror) (span (offset 533) (line 20) (column 9) (len 19)) (message "unrecognized declaration `x` in calc body"))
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
  (name-language kerml)
  (references
    (reference r0 (scope relative) (span (offset 89) (line 4) (column 17) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 89) (line 4) (column 17) (len 1)))))
    (reference r1 (scope relative) (span (offset 167) (line 7) (column 23) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 167) (line 7) (column 23) (len 1)))))
    (reference r2 (scope relative) (span (offset 172) (line 7) (column 28) (len 1)) (segments (segment 0 (token "M") (name "M") (separator none) (span (offset 172) (line 7) (column 28) (len 1)))))
    (reference r3 (scope relative) (span (offset 230) (line 9) (column 23) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 230) (line 9) (column 23) (len 1)))))
    (reference r4 (scope relative) (span (offset 232) (line 9) (column 25) (len 1)) (segments (segment 0 (token "y") (name "y") (separator none) (span (offset 232) (line 9) (column 25) (len 1)))))
    (reference r5 (scope relative) (span (offset 236) (line 9) (column 29) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 236) (line 9) (column 29) (len 1)))))
    (reference r6 (scope relative) (span (offset 293) (line 11) (column 23) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 293) (line 11) (column 23) (len 1)))))
    (reference r7 (scope relative) (span (offset 297) (line 11) (column 27) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 297) (line 11) (column 27) (len 1)))))
    (reference r8 (scope relative) (span (offset 358) (line 13) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 358) (line 13) (column 25) (len 1)))))
    (reference r9 (scope relative) (span (offset 361) (line 13) (column 28) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 361) (line 13) (column 28) (len 1)))))
    (reference r10 (scope relative) (span (offset 416) (line 15) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 416) (line 15) (column 24) (len 1)))))
    (reference r11 (scope relative) (span (offset 420) (line 15) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 420) (line 15) (column 28) (len 1)))))
    (reference r12 (scope relative) (span (offset 480) (line 17) (column 24) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 480) (line 17) (column 24) (len 1)))))
    (reference r13 (scope relative) (span (offset 484) (line 17) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 484) (line 17) (column 28) (len 1)))))
    (reference r14 (scope relative) (span (offset 566) (line 21) (column 23) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 566) (line 21) (column 23) (len 1)))))
    (reference r15 (scope relative) (span (offset 570) (line 21) (column 27) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 570) (line 21) (column 27) (len 1)))))
  )
  (root (package (visibility none) (name "KermlClassificationRecovery") (body brace (kerml-classifier (keyword classifier) (abstract false) (name "A") (multiplicity none) (specializes none) (conjugates none) (body semicolon)) (kerml-classifier (keyword metaclass) (abstract false) (name "M") (multiplicity none) (specializes none) (conjugates none) (body semicolon)) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "x") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (kerml-classifier (keyword classifier) (abstract false) (name "Probe") (multiplicity none) (specializes none) (conjugates none) (body brace (malformed (code "unexpected_keyword_in_scope") (found "feature bad1 = x @@ ;") (span (offset 123) (line 6) (column 9) (len 30))) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "ok1") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 167) (line 7) (column 23) (len 6)) (meta-classification (operand (ref r1)) (metaclass (ref r2))))))) (body semicolon)) (malformed (code "unexpected_keyword_in_scope") (found "feature bad2 = x.y @@ M;") (span (offset 183) (line 8) (column 9) (len 33))) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "ok2") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 230) (line 9) (column 23) (len 7)) (type-check (kind @) (operand (expression (span (offset 230) (line 9) (column 23) (len 3)) (member-access (base (expression (span (offset 230) (line 9) (column 23) (len 1)) (ref r3))) (separator dot) (member (ref r4))))) (type (ref r5))))))) (body semicolon)) (malformed (code "unexpected_keyword_in_scope") (found "feature bad3 = -x @@ M;") (span (offset 247) (line 10) (column 9) (len 32))) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "ok3") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 293) (line 11) (column 23) (len 5)) (type-check (kind @) (operand (expression (span (offset 293) (line 11) (column 23) (len 1)) (ref r6))) (type (ref r7))))))) (body semicolon)) (malformed (code "unexpected_keyword_in_scope") (found "feature bad4 = x @ A @ A;") (span (offset 308) (line 12) (column 9) (len 34))) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "ok4") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 356) (line 13) (column 23) (len 6)) (member-access (base (expression (span (offset 356) (line 13) (column 23) (len 4)) (sequence (sequence-list (element first (expression (span (offset 357) (line 13) (column 24) (len 2)) (type-check (kind @) (operand none) (type (ref r8))))))))) (separator dot) (member (ref r9))))))) (body semicolon)) (malformed (code "unexpected_keyword_in_scope") (found "feature bad5 = @A.b;") (span (offset 372) (line 14) (column 9) (len 29))) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "kept") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 416) (line 15) (column 24) (len 5)) (type-check (kind @) (operand (expression (span (offset 416) (line 15) (column 24) (len 1)) (ref r10))) (type (ref r11))))))) (body semicolon)) (malformed (code "unexpected_keyword_in_scope") (found "feature bad6 = x @ A + 1;") (span (offset 431) (line 16) (column 9) (len 34))) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "ok6") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 479) (line 17) (column 23) (len 11)) (binary (operator "+") (left (expression (span (offset 479) (line 17) (column 23) (len 7)) (sequence (sequence-list (element first (expression (span (offset 480) (line 17) (column 24) (len 5)) (type-check (kind @) (operand (expression (span (offset 480) (line 17) (column 24) (len 1)) (ref r12))) (type (ref r13))))))))) (right (expression (span (offset 489) (line 17) (column 33) (len 1)) (integer 1)))))))) (body semicolon)))) (kerml-classifier (keyword classifier) (abstract false) (name "TailProbe") (multiplicity none) (specializes none) (conjugates none) (body brace (malformed (code "unrecognized_declaration_in_scope") (found "x @ A + 1;") (span (offset 533) (line 20) (column 9) (len 19))) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "ok7") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 566) (line 21) (column 23) (len 5)) (type-check (kind @) (operand (expression (span (offset 566) (line 21) (column 23) (len 1)) (ref r14))) (type (ref r15))))))) (body semicolon)))))))
)
~~~

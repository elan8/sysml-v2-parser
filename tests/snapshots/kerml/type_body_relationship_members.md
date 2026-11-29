# META
~~~sexpr
(snapshot (type semantic) (description "KerML type bodies structure connector, binding, succession, end-cross-feature, nested classifier, import, attribute, and keyword-less binding members that were previously captured opaquely without diagnostics.") (name-language kerml))
~~~
# SOURCE
~~~sysml
standard library package Occurrences {
    private import SequenceFunctions::*;
    assoc all Within specializes HappensDuring, InsideOf {
        connector :HappensDuring from [1] self to [1] this;
        connector :Without
            from [0..*] separateOccurrenceToo references elements.notIntersection
            to [1] separateOccurrence references intersection;
        binding [1] startShot = [1] endShot;
        binding oSelf of sourceOccurrence.portionOfLife = targetOccurrence.portionOfLife;
        end happensDuring [1..*] feature longerOccurrence: Occurrence redefines targetOccurrence;
        end [1] feature transferSource references source;
        private succession all [*] trigger then [*] guard;
        private succession triggerAfter [taNum] first [0..1] transitionLinkSource then [*] trigger.endShot;
        feature self: Anything[1] subsets things chains things.that;
        feature withoutOccurrences: Occurrence[0..*] unions successors, predecessors
            inverse of withoutOccurrences;
        portion redefines portionOfLife = (that as Occurrence).portionOfLife;
        private instantNum: Natural[1] = if isInstant? 1 else 0;
        private thisClock : Clock :>> self;
        struct StructuredSurface specializes StructuredSpaceObject, Surface {
            doc /* A nested classifier. */
        }
    }
    function dot { in v : CartesianVectorValue[1]; in w : CartesianVectorValue[1];
        return x: Real[1] =
            (1..v.dimension)->collect{in i : Positive; v#(i) * w#(i)}->reduce RealFunctions::'+';
    }
    function sum0 { in collection: ScalarValue[0..*]; in zero: ScalarValue;
        return : ScalarValue = collection->reduce '+' ?? zero;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "type_body_relationship_members.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
standard library package Occurrences {
    private import SequenceFunctions::*;
    assoc all Within specializes HappensDuring, InsideOf {
        connector : HappensDuring from [1] self to [1] this;
        connector : Without from [0..*] separateOccurrenceToo references elements.notIntersection to [1] separateOccurrence references intersection;
        binding [1] startShot = [1] endShot;
        binding oSelf of sourceOccurrence.portionOfLife = targetOccurrence.portionOfLife;
        end happensDuring [1..*] feature longerOccurrence : Occurrence redefines targetOccurrence;
        end [1] feature transferSource references source;
        private succession all [*] trigger then [*] guard;
        private succession triggerAfter[taNum] first [0..1] transitionLinkSource then [*] trigger.endShot;
        feature self : Anything subsets things[1] chains things.that;
        feature withoutOccurrences : Occurrence[0..*] unions successors, predecessors inverse of withoutOccurrences;
        portion redefines portionOfLife = (that as Occurrence).portionOfLife;
        private instantNum : Natural[1] = if isInstant ? 1 else 0;
        private thisClock : Clock :>> self;
        struct StructuredSurface specializes StructuredSpaceObject, Surface {
            doc
            /* A nested classifier. */
        }
    }
    function dot {
        in v : CartesianVectorValue[1];
        in w : CartesianVectorValue[1];
        return x : Real[1] = (1 .. v.dimension)->collect { in i : Positive; v#(i) * w#(i) }->reduce(RealFunctions::'+');
    }
    function sum0 {
        in collection : ScalarValue[0..*];
        in zero : ScalarValue;
        return : ScalarValue = collection->reduce('+') ?? zero;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language kerml)
  (references
    (reference r0 (scope relative) (span (offset 58) (line 2) (column 20) (len 17)) (segments (segment 0 (token "SequenceFunctions") (name "SequenceFunctions") (separator none) (span (offset 58) (line 2) (column 20) (len 17)))))
    (reference r1 (scope relative) (span (offset 113) (line 3) (column 34) (len 13)) (segments (segment 0 (token "HappensDuring") (name "HappensDuring") (separator none) (span (offset 113) (line 3) (column 34) (len 13)))))
    (reference r2 (scope relative) (span (offset 128) (line 3) (column 49) (len 8)) (segments (segment 0 (token "InsideOf") (name "InsideOf") (separator none) (span (offset 128) (line 3) (column 49) (len 8)))))
    (reference r3 (scope relative) (span (offset 158) (line 4) (column 20) (len 13)) (segments (segment 0 (token "HappensDuring") (name "HappensDuring") (separator none) (span (offset 158) (line 4) (column 20) (len 13)))))
    (reference r4 (scope relative) (span (offset 181) (line 4) (column 43) (len 4)) (segments (segment 0 (token "self") (name "self") (separator none) (span (offset 181) (line 4) (column 43) (len 4)))))
    (reference r5 (scope relative) (span (offset 193) (line 4) (column 55) (len 4)) (segments (segment 0 (token "this") (name "this") (separator none) (span (offset 193) (line 4) (column 55) (len 4)))))
    (reference r6 (scope relative) (span (offset 218) (line 5) (column 20) (len 7)) (segments (segment 0 (token "Without") (name "Without") (separator none) (span (offset 218) (line 5) (column 20) (len 7)))))
    (reference r7 (scope relative) (span (offset 283) (line 6) (column 58) (len 24)) (segments (segment 0 (token "elements") (name "elements") (separator none) (span (offset 283) (line 6) (column 58) (len 8))) (segment 1 (token "notIntersection") (name "notIntersection") (separator dot) (span (offset 292) (line 6) (column 67) (len 15)))))
    (reference r8 (scope relative) (span (offset 357) (line 7) (column 50) (len 12)) (segments (segment 0 (token "intersection") (name "intersection") (separator none) (span (offset 357) (line 7) (column 50) (len 12)))))
    (reference r9 (scope relative) (span (offset 391) (line 8) (column 21) (len 9)) (segments (segment 0 (token "startShot") (name "startShot") (separator none) (span (offset 391) (line 8) (column 21) (len 9)))))
    (reference r10 (scope relative) (span (offset 407) (line 8) (column 37) (len 7)) (segments (segment 0 (token "endShot") (name "endShot") (separator none) (span (offset 407) (line 8) (column 37) (len 7)))))
    (reference r11 (scope relative) (span (offset 441) (line 9) (column 26) (len 30)) (segments (segment 0 (token "sourceOccurrence") (name "sourceOccurrence") (separator none) (span (offset 441) (line 9) (column 26) (len 16))) (segment 1 (token "portionOfLife") (name "portionOfLife") (separator dot) (span (offset 458) (line 9) (column 43) (len 13)))))
    (reference r12 (scope relative) (span (offset 474) (line 9) (column 59) (len 30)) (segments (segment 0 (token "targetOccurrence") (name "targetOccurrence") (separator none) (span (offset 474) (line 9) (column 59) (len 16))) (segment 1 (token "portionOfLife") (name "portionOfLife") (separator dot) (span (offset 491) (line 9) (column 76) (len 13)))))
    (reference r13 (scope relative) (span (offset 565) (line 10) (column 60) (len 10)) (segments (segment 0 (token "Occurrence") (name "Occurrence") (separator none) (span (offset 565) (line 10) (column 60) (len 10)))))
    (reference r14 (scope relative) (span (offset 586) (line 10) (column 81) (len 16)) (segments (segment 0 (token "targetOccurrence") (name "targetOccurrence") (separator none) (span (offset 586) (line 10) (column 81) (len 16)))))
    (reference r15 (scope relative) (span (offset 654) (line 11) (column 51) (len 6)) (segments (segment 0 (token "source") (name "source") (separator none) (span (offset 654) (line 11) (column 51) (len 6)))))
    (reference r16 (scope relative) (span (offset 697) (line 12) (column 36) (len 7)) (segments (segment 0 (token "trigger") (name "trigger") (separator none) (span (offset 697) (line 12) (column 36) (len 7)))))
    (reference r17 (scope relative) (span (offset 714) (line 12) (column 53) (len 5)) (segments (segment 0 (token "guard") (name "guard") (separator none) (span (offset 714) (line 12) (column 53) (len 5)))))
    (reference r18 (scope relative) (span (offset 762) (line 13) (column 42) (len 5)) (segments (segment 0 (token "taNum") (name "taNum") (separator none) (span (offset 762) (line 13) (column 42) (len 5)))))
    (reference r19 (scope relative) (span (offset 782) (line 13) (column 62) (len 20)) (segments (segment 0 (token "transitionLinkSource") (name "transitionLinkSource") (separator none) (span (offset 782) (line 13) (column 62) (len 20)))))
    (reference r20 (scope relative) (span (offset 812) (line 13) (column 92) (len 15)) (segments (segment 0 (token "trigger") (name "trigger") (separator none) (span (offset 812) (line 13) (column 92) (len 7))) (segment 1 (token "endShot") (name "endShot") (separator dot) (span (offset 820) (line 13) (column 100) (len 7)))))
    (reference r21 (scope relative) (span (offset 851) (line 14) (column 23) (len 8)) (segments (segment 0 (token "Anything") (name "Anything") (separator none) (span (offset 851) (line 14) (column 23) (len 8)))))
    (reference r22 (scope relative) (span (offset 871) (line 14) (column 43) (len 6)) (segments (segment 0 (token "things") (name "things") (separator none) (span (offset 871) (line 14) (column 43) (len 6)))))
    (reference r23 (scope relative) (span (offset 885) (line 14) (column 57) (len 11)) (segments (segment 0 (token "things") (name "things") (separator none) (span (offset 885) (line 14) (column 57) (len 6))) (segment 1 (token "that") (name "that") (separator dot) (span (offset 892) (line 14) (column 64) (len 4)))))
    (reference r24 (scope relative) (span (offset 934) (line 15) (column 37) (len 10)) (segments (segment 0 (token "Occurrence") (name "Occurrence") (separator none) (span (offset 934) (line 15) (column 37) (len 10)))))
    (reference r25 (scope relative) (span (offset 958) (line 15) (column 61) (len 10)) (segments (segment 0 (token "successors") (name "successors") (separator none) (span (offset 958) (line 15) (column 61) (len 10)))))
    (reference r26 (scope relative) (span (offset 970) (line 15) (column 73) (len 12)) (segments (segment 0 (token "predecessors") (name "predecessors") (separator none) (span (offset 970) (line 15) (column 73) (len 12)))))
    (reference r27 (scope relative) (span (offset 1006) (line 16) (column 24) (len 18)) (segments (segment 0 (token "withoutOccurrences") (name "withoutOccurrences") (separator none) (span (offset 1006) (line 16) (column 24) (len 18)))))
    (reference r28 (scope relative) (span (offset 1052) (line 17) (column 27) (len 13)) (segments (segment 0 (token "portionOfLife") (name "portionOfLife") (separator none) (span (offset 1052) (line 17) (column 27) (len 13)))))
    (reference r29 (scope relative) (span (offset 1069) (line 17) (column 44) (len 4)) (segments (segment 0 (token "that") (name "that") (separator none) (span (offset 1069) (line 17) (column 44) (len 4)))))
    (reference r30 (scope relative) (span (offset 1077) (line 17) (column 52) (len 10)) (segments (segment 0 (token "Occurrence") (name "Occurrence") (separator none) (span (offset 1077) (line 17) (column 52) (len 10)))))
    (reference r31 (scope relative) (span (offset 1089) (line 17) (column 64) (len 13)) (segments (segment 0 (token "portionOfLife") (name "portionOfLife") (separator none) (span (offset 1089) (line 17) (column 64) (len 13)))))
    (reference r32 (scope relative) (span (offset 1132) (line 18) (column 29) (len 7)) (segments (segment 0 (token "Natural") (name "Natural") (separator none) (span (offset 1132) (line 18) (column 29) (len 7)))))
    (reference r33 (scope relative) (span (offset 1148) (line 18) (column 45) (len 9)) (segments (segment 0 (token "isInstant") (name "isInstant") (separator none) (span (offset 1148) (line 18) (column 45) (len 9)))))
    (reference r34 (scope relative) (span (offset 1197) (line 19) (column 29) (len 5)) (segments (segment 0 (token "Clock") (name "Clock") (separator none) (span (offset 1197) (line 19) (column 29) (len 5)))))
    (reference r35 (scope relative) (span (offset 1207) (line 19) (column 39) (len 4)) (segments (segment 0 (token "self") (name "self") (separator none) (span (offset 1207) (line 19) (column 39) (len 4)))))
    (reference r36 (scope relative) (span (offset 1258) (line 20) (column 46) (len 21)) (segments (segment 0 (token "StructuredSpaceObject") (name "StructuredSpaceObject") (separator none) (span (offset 1258) (line 20) (column 46) (len 21)))))
    (reference r37 (scope relative) (span (offset 1281) (line 20) (column 69) (len 7)) (segments (segment 0 (token "Surface") (name "Surface") (separator none) (span (offset 1281) (line 20) (column 69) (len 7)))))
    (reference r38 (scope relative) (span (offset 1376) (line 24) (column 27) (len 20)) (segments (segment 0 (token "CartesianVectorValue") (name "CartesianVectorValue") (separator none) (span (offset 1376) (line 24) (column 27) (len 20)))))
    (reference r39 (scope relative) (span (offset 1408) (line 24) (column 59) (len 20)) (segments (segment 0 (token "CartesianVectorValue") (name "CartesianVectorValue") (separator none) (span (offset 1408) (line 24) (column 59) (len 20)))))
    (reference r40 (scope relative) (span (offset 1600) (line 28) (column 36) (len 11)) (segments (segment 0 (token "ScalarValue") (name "ScalarValue") (separator none) (span (offset 1600) (line 28) (column 36) (len 11)))))
    (reference r41 (scope relative) (span (offset 1628) (line 28) (column 64) (len 11)) (segments (segment 0 (token "ScalarValue") (name "ScalarValue") (separator none) (span (offset 1628) (line 28) (column 64) (len 11)))))
  )
  (root (library-package (visibility none) (name "Occurrences") (standard true) (body brace (import (visibility private) (target (span (span (offset 58) (line 2) (column 20) (len 20))) (all none) (ref r0) (shape (namespace (wildcard-suffix (span (span (offset 75) (line 2) (column 37) (len 3))) (separator (span (offset 75) (line 2) (column 37) (len 2))) (marker (span (offset 77) (line 2) (column 39) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (kerml-classifier (keyword assoc) (abstract false) (name "Within") (multiplicity none) (specializes (typing (kind subclassification) (conjugated false) (implied false) (targets (ref r1) (ref r2)))) (conjugates none) (body brace (kerml-connector (visibility none) (member false) (all false) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name none) (short-name none) (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (binary (from-keyword true) (from (connector-end (multiplicity (lower none) (upper (expression (span (offset 178) (line 4) (column 40) (len 1)) (integer 1)))) (target (ref r4)))) (to (connector-end (multiplicity (lower none) (upper (expression (span (offset 190) (line 4) (column 52) (len 1)) (integer 1)))) (target (ref r5))))) (body semicolon)) (kerml-connector (visibility none) (member false) (all false) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name none) (short-name none) (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r6))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (binary (from-keyword true) (from (connector-end (multiplicity (lower (expression (span (offset 244) (line 6) (column 19) (len 1)) (integer 0))) (upper (expression (span (offset 247) (line 6) (column 22) (len 1)) (infinity)))) (declared-name "separateOccurrenceToo") (operator references) (target (ref r7)))) (to (connector-end (multiplicity (lower none) (upper (expression (span (offset 324) (line 7) (column 17) (len 1)) (integer 1)))) (declared-name "separateOccurrence") (operator references) (target (ref r8))))) (body semicolon)) (binding (all false) (name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (inline-ends (pair (of false) (left (connector-end (multiplicity (lower none) (upper (expression (span (offset 388) (line 8) (column 18) (len 1)) (integer 1)))) (target (ref r9)))) (right (connector-end (multiplicity (lower none) (upper (expression (span (offset 404) (line 8) (column 34) (len 1)) (integer 1)))) (target (ref r10)))))) (body semicolon)) (binding (all false) (name "oSelf") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (inline-ends (pair (of true) (left (connector-end (multiplicity none) (target (ref r11)))) (right (connector-end (multiplicity none) (target (ref r12)))))) (body semicolon)) (kerml-feature (prefix (head end) (constant false) (cross present) (metadata)) (kind feature) (member false) (all false) (name "longerOccurrence") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r13)))) (redefinition (relationship (kind redefines) (implied false) (targets (ref r14))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (kerml-feature (prefix (head end) (constant false) (cross present) (metadata)) (kind feature) (member false) (all false) (name "transferSource") (specializations (reference-subsetting (relationship (kind references) (spelling keyword) (target (ref r15))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (kerml-succession (visibility private) (all true) (name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (inline-ends (pair (first-keyword false) (first (connector-end (multiplicity (lower none) (upper (expression (span (offset 694) (line 12) (column 33) (len 1)) (infinity)))) (target (ref r16)))) (then (connector-end (multiplicity (lower none) (upper (expression (span (offset 711) (line 12) (column 50) (len 1)) (infinity)))) (target (ref r17)))))) (body semicolon)) (kerml-succession (visibility private) (all false) (name "triggerAfter") (specializations) (multiplicity (lower none) (upper (expression (span (offset 762) (line 13) (column 42) (len 5)) (ref r18)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (inline-ends (pair (first-keyword true) (first (connector-end (multiplicity (lower (expression (span (offset 776) (line 13) (column 56) (len 1)) (integer 0))) (upper (expression (span (offset 779) (line 13) (column 59) (len 1)) (integer 1)))) (target (ref r19)))) (then (connector-end (multiplicity (lower none) (upper (expression (span (offset 809) (line 13) (column 89) (len 1)) (infinity)))) (target (ref r20)))))) (body semicolon)) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "self") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r21)))) (subsetting (relationship (kind subsets) (implied false) (targets (ref r22))) (value none))) (multiplicity (lower none) (upper (expression (span (offset 860) (line 14) (column 32) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships (chains (ref r23))) (value none) (body semicolon)) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "withoutOccurrences") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r24))))) (multiplicity (lower (expression (span (offset 945) (line 15) (column 48) (len 1)) (integer 0))) (upper (expression (span (offset 948) (line 15) (column 51) (len 1)) (infinity)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships (type-relationship (keyword unions) (targets (ref r25) (ref r26))) (inverse-of (ref r27))) (value none) (body semicolon)) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion portion) (variability none) (metadata)) (kind none) (member false) (all false) (name none) (specializations (redefinition (relationship (kind redefines) (implied false) (targets (ref r28))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1068) (line 17) (column 43) (len 34)) (member-access (base (expression (span (offset 1068) (line 17) (column 43) (len 20)) (sequence (sequence-list (element first (expression (span (offset 1069) (line 17) (column 44) (len 18)) (type-check (kind as) (operand (expression (span (offset 1069) (line 17) (column 44) (len 4)) (ref r29))) (type (ref r30))))))))) (separator dot) (member (ref r31))))))) (body semicolon)) (default-reference-usage (prefix (direction none) (derived false) (variance none) (constant false)) (declaration-name "instantNum") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r32)))) (multiplicity (lower none) (upper (expression (span (offset 1140) (line 18) (column 37) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1145) (line 18) (column 42) (len 22)) (conditional (test (expression (span (offset 1148) (line 18) (column 45) (len 9)) (ref r33))) (then (expression (span (offset 1159) (line 18) (column 56) (len 1)) (integer 1))) (else (expression (span (offset 1166) (line 18) (column 63) (len 1)) (integer 0)))))))) (body semicolon)) (default-reference-usage (prefix (direction none) (derived false) (variance none) (constant false)) (declaration-name "thisClock") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r34)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r35)))) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (kerml-classifier (keyword struct) (abstract false) (name "StructuredSurface") (multiplicity none) (specializes (typing (kind subclassification) (conjugated false) (implied false) (targets (ref r36) (ref r37)))) (conjugates none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 1309) (line 21) (column 19) (len 22)) (normalized "A nested classifier. "))))))) (kerml-classifier (keyword function) (abstract false) (name "dot") (multiplicity none) (specializes none) (conjugates none) (body brace (kerml-feature (prefix (head basic) (direction in) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind none) (member false) (all false) (name "v") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r38))))) (multiplicity (lower none) (upper (expression (span (offset 1397) (line 24) (column 48) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (kerml-feature (prefix (head basic) (direction in) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind none) (member false) (all false) (name "w") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r39))))) (multiplicity (lower none) (upper (expression (span (offset 1429) (line 24) (column 80) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (return-declaration (name "x") (short-name none)))) (kerml-classifier (keyword function) (abstract false) (name "sum0") (multiplicity none) (specializes none) (conjugates none) (body brace (kerml-feature (prefix (head basic) (direction in) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind none) (member false) (all false) (name "collection") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r40))))) (multiplicity (lower (expression (span (offset 1612) (line 28) (column 48) (len 1)) (integer 0))) (upper (expression (span (offset 1615) (line 28) (column 51) (len 1)) (infinity)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (kerml-feature (prefix (head basic) (direction in) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind none) (member false) (all false) (name "zero") (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r41))))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)) (return-declaration (name none) (short-name none)))))))
)
~~~

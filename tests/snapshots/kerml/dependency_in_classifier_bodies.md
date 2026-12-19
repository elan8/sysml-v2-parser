# META
~~~sexpr
(snapshot (type semantic) (description "KerML classifier, struct, function, behavior and feature bodies, and the bodies of connector, binding connector, succession and invariant features owned by a classifier, which share one type body element parser, accept named and unnamed dependency members as typed Dependency elements, as KerML NonFeatureElement allows. In KerML a dependency body may also own a feature member (RelationshipOwnedElement). Note: `inv` currently projects as a `(invariant)` marker, so the AST shows neither the dependency node nor its arena references for `inv`; DIAGNOSTICS (empty) and FORMAT (stable-idempotent) are the coverage (#264).") (name-language kerml))
~~~
# SOURCE
~~~sysml
package KermlDependencies {
    classifier A;
    classifier B;
    classifier C {
        dependency d1 from A to B;
    }
    struct S {
        dependency from A to B;
    }
    function F {
        dependency d2 from A to B;
    }
    behavior Bh {
        dependency d3 from A to B {
            feature e;
        }
    }
    feature f {
        dependency from A to B;
    }
    classifier H {
        connector c {
            dependency d4 from A to B;
        }
        binding b {
            dependency d5 from A to B;
        }
        succession s {
            dependency d6 from A to B;
        }
        inv i {
            dependency d7 from A to B;
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_in_classifier_bodies.md"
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
  (name-language kerml)
  (references
    (reference r0 (scope relative) (span (offset 110) (line 5) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 110) (line 5) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 115) (line 5) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 115) (line 5) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 163) (line 8) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 163) (line 8) (column 25) (len 1)))))
    (reference r3 (scope relative) (span (offset 168) (line 8) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 168) (line 8) (column 30) (len 1)))))
    (reference r4 (scope relative) (span (offset 221) (line 11) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 221) (line 11) (column 28) (len 1)))))
    (reference r5 (scope relative) (span (offset 226) (line 11) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 226) (line 11) (column 33) (len 1)))))
    (reference r6 (scope relative) (span (offset 280) (line 14) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 280) (line 14) (column 28) (len 1)))))
    (reference r7 (scope relative) (span (offset 285) (line 14) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 285) (line 14) (column 33) (len 1)))))
    (reference r8 (scope relative) (span (offset 368) (line 19) (column 25) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 368) (line 19) (column 25) (len 1)))))
    (reference r9 (scope relative) (span (offset 373) (line 19) (column 30) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 373) (line 19) (column 30) (len 1)))))
    (reference r10 (scope relative) (span (offset 454) (line 23) (column 32) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 454) (line 23) (column 32) (len 1)))))
    (reference r11 (scope relative) (span (offset 459) (line 23) (column 37) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 459) (line 23) (column 37) (len 1)))))
    (reference r12 (scope relative) (span (offset 523) (line 26) (column 32) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 523) (line 26) (column 32) (len 1)))))
    (reference r13 (scope relative) (span (offset 528) (line 26) (column 37) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 528) (line 26) (column 37) (len 1)))))
    (reference r14 (scope relative) (span (offset 595) (line 29) (column 32) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 595) (line 29) (column 32) (len 1)))))
    (reference r15 (scope relative) (span (offset 600) (line 29) (column 37) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 600) (line 29) (column 37) (len 1)))))
  )
  (root (package (visibility none) (name "KermlDependencies") (body brace (kerml-classifier (keyword classifier) (abstract false) (name "A") (multiplicity none) (specializes none) (conjugates none) (body semicolon)) (kerml-classifier (keyword classifier) (abstract false) (name "B") (multiplicity none) (specializes none) (conjugates none) (body semicolon)) (kerml-classifier (keyword classifier) (abstract false) (name "C") (multiplicity none) (specializes none) (conjugates none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)))) (kerml-classifier (keyword struct) (abstract false) (name "S") (multiplicity none) (specializes none) (conjugates none) (body brace (dependency (identification none) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)))) (kerml-classifier (keyword function) (abstract false) (name "F") (multiplicity none) (specializes none) (conjugates none) (body brace (dependency (identification (short-name none) (name "d2")) (clients (ref r4)) (suppliers (ref r5)) (body semicolon)))) (kerml-classifier (keyword behavior) (abstract false) (name "Bh") (multiplicity none) (specializes none) (conjugates none) (body brace (dependency (identification (short-name none) (name "d3")) (clients (ref r6)) (suppliers (ref r7)) (body brace (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "e") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body semicolon)))))) (kerml-feature (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (kind feature) (member false) (all false) (name "f") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (value none) (body brace (dependency (identification none) (clients (ref r8)) (suppliers (ref r9)) (body semicolon)))) (kerml-classifier (keyword classifier) (abstract false) (name "H") (multiplicity none) (specializes none) (conjugates none) (body brace (kerml-connector (visibility none) (member false) (all false) (prefix (head basic) (direction none) (derived false) (abstract false) (portion none) (variability none) (metadata)) (name "c") (short-name none) (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (relationships) (feature (value none)) (body brace (dependency (identification (short-name none) (name "d4")) (clients (ref r10)) (suppliers (ref r11)) (body semicolon)))) (binding (all false) (name "b") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (inline-ends none) (body brace (dependency (identification (short-name none) (name "d5")) (clients (ref r12)) (suppliers (ref r13)) (body semicolon)))) (kerml-succession (visibility none) (all false) (name "s") (specializations) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (inline-ends none) (body brace (dependency (identification (short-name none) (name "d6")) (clients (ref r14)) (suppliers (ref r15)) (body semicolon)))) (invariant))))))
)
~~~

# META
~~~sexpr
(snapshot (type semantic) (description "The 2026-05 SysML FramedConcernUsage production gives a framed concern a RequirementBody and declares its second alternative with ConstraintUsageDeclaration. Framed concerns in requirement definitions and requirement usages keep subject, stakeholder, typed actor, require and assume constraint, constraint reference and nested frame members, and the concern-keyword form accepts a typing, a multiplicity, a value part, a subsetting and a redefinition. The projection must show `(subsets (ref ...))` targeting `base` for `s` and `(redefines (ref ...))` targeting `prior` for `r`, each with the other relationship `none`, and no diagnostics. Known gap: the reference-form members `frame f;` and `frame g { ... }` are projected with their target recorded as a declared name, not as a reference such as the `require r2;` target.") (name-language sysml))
~~~
# SOURCE
~~~sysml
package FramedConcernBody {
    part def H;
    concern def C;
    concern base : C;
    requirement def Base {
        frame concern prior : C;
    }
    requirement def R :> Base {
        frame concern c {
            subject s;
            stakeholder h : H;
            actor a : H;
            require constraint r;
            assume constraint q;
            require r2;
            frame f;
        }
        frame concern d : C {
            subject s;
        }
        frame concern e : C[1] = true;
        frame concern s :> base;
        frame concern r :>> prior;
        frame g {
            subject s;
        }
    }
    requirement u {
        frame concern c {
            subject s;
            assume constraint q;
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "framed_concern_requirement_body.md"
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
    (reference r0 (scope relative) (span (offset 82) (line 4) (column 20) (len 1)) (segments (segment 0 (token "C") (name "C") (separator none) (span (offset 82) (line 4) (column 20) (len 1)))))
    (reference r1 (scope relative) (span (offset 142) (line 6) (column 31) (len 1)) (segments (segment 0 (token "C") (name "C") (separator none) (span (offset 142) (line 6) (column 31) (len 1)))))
    (reference r2 (scope relative) (span (offset 260) (line 11) (column 29) (len 1)) (segments (segment 0 (token "H") (name "H") (separator none) (span (offset 260) (line 11) (column 29) (len 1)))))
    (reference r3 (scope relative) (span (offset 285) (line 12) (column 23) (len 1)) (segments (segment 0 (token "H") (name "H") (separator none) (span (offset 285) (line 12) (column 23) (len 1)))))
    (reference r4 (scope relative) (span (offset 375) (line 15) (column 21) (len 2)) (segments (segment 0 (token "r2") (name "r2") (separator none) (span (offset 375) (line 15) (column 21) (len 2)))))
    (reference r5 (scope relative) (span (offset 436) (line 18) (column 27) (len 1)) (segments (segment 0 (token "C") (name "C") (separator none) (span (offset 436) (line 18) (column 27) (len 1)))))
    (reference r6 (scope relative) (span (offset 499) (line 21) (column 27) (len 1)) (segments (segment 0 (token "C") (name "C") (separator none) (span (offset 499) (line 21) (column 27) (len 1)))))
    (reference r7 (scope relative) (span (offset 539) (line 22) (column 28) (len 4)) (segments (segment 0 (token "base") (name "base") (separator none) (span (offset 539) (line 22) (column 28) (len 4)))))
    (reference r8 (scope relative) (span (offset 573) (line 23) (column 29) (len 5)) (segments (segment 0 (token "prior") (name "prior") (separator none) (span (offset 573) (line 23) (column 29) (len 5)))))
  )
  (root (package (visibility none) (name "FramedConcernBody") (body brace (part-def (name "H") (modifiers) (body semicolon)) (concern-usage (name "C") (short-name none) (visibility none) (abstract false) (individual false) (definition true) (type none) (multiplicity none) (subsets none) (redefines none) (body semicolon)) (concern-usage (name "base") (short-name none) (visibility none) (abstract false) (individual false) (definition false) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (multiplicity none) (subsets none) (redefines none) (body semicolon)) (requirement-def (name "Base") (modifiers) (body brace (frame (concern-keyword true) (name "prior") (short-name none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r1)))) (multiplicity none) (subsets none) (redefines none) (value none) (body semicolon)))) (requirement-def (name "R") (modifiers) (body brace (frame (concern-keyword true) (name "c") (short-name none) (type none) (multiplicity none) (subsets none) (redefines none) (value none) (body brace (subject (name "s") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (stakeholder (declaration "h") (short-name none) (target none) (type (ref r2)) (redefinition false)) (actor (name "a") (short-name none) (type (ref r3)) (multiplicity none)) (require-constraint (kind require) (constraint-keyword true) (name "r") (target none) (specializations) (value none) (body semicolon)) (require-constraint (kind assume) (constraint-keyword true) (name "q") (target none) (specializations) (value none) (body semicolon)) (require-constraint (kind require) (constraint-keyword false) (name none) (target (ref r4)) (specializations) (value none) (body semicolon)) (frame (concern-keyword false) (name "f") (short-name none) (type none) (multiplicity none) (subsets none) (redefines none) (value none) (body semicolon)))) (frame (concern-keyword true) (name "d") (short-name none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r5)))) (multiplicity none) (subsets none) (redefines none) (value none) (body brace (subject (name "s") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (frame (concern-keyword true) (name "e") (short-name none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r6)))) (multiplicity (lower none) (upper (expression (span (offset 501) (line 21) (column 29) (len 1)) (integer 1)))) (subsets none) (redefines none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 506) (line 21) (column 34) (len 4)) (boolean true))))) (body semicolon)) (frame (concern-keyword true) (name "s") (short-name none) (type none) (multiplicity none) (subsets (relationship (kind subsets) (implied false) (targets (ref r7)))) (redefines none) (value none) (body semicolon)) (frame (concern-keyword true) (name "r") (short-name none) (type none) (multiplicity none) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r8)))) (value none) (body semicolon)) (frame (concern-keyword false) (name "g") (short-name none) (type none) (multiplicity none) (subsets none) (redefines none) (value none) (body brace (subject (name "s") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))) (requirement-usage (name "u") (short-name none) (typing none) (abstract false) (variation false) none (subsets none) (redefines none) (references none) (body brace (frame (concern-keyword true) (name "c") (short-name none) (type none) (multiplicity none) (subsets none) (redefines none) (value none) (body brace (subject (name "s") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (require-constraint (kind assume) (constraint-keyword true) (name "q") (target none) (specializations) (value none) (body semicolon)))))))))
)
~~~

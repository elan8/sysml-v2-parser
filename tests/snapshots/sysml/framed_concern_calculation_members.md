# META
~~~sexpr
(snapshot (type malformed) (description "The 2026-05 SysML FramedConcernUsage body is a RequirementBody, not a CalculationBody, so a return parameter, a trailing result expression and the action-only `first` and `merge` members inside a framed concern each report a diagnostic at the member, while the following valid subject or framed concern keeps its typed shape.") (name-language sysml))
~~~
# SOURCE
~~~sysml
package FramedConcernCalculationMembers {
    part def T;
    requirement def R1 {
        frame concern c {
            return x : T;
            subject s;
        }
    }
    requirement def R2 {
        frame concern c {
            subject s;
            x
        }
        frame concern kept;
    }
    requirement def R3 {
        frame concern c {
            first start;
            subject s;
        }
    }
    requirement def R4 {
        frame concern c {
            merge m;
            subject s;
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "framed_concern_calculation_members.md"
    (diagnostics
      (diagnostic (code "unexpected_keyword_in_scope") (severity error) (category parseerror) (span (offset 121) (line 5) (column 13) (len 26)) (message "unexpected keyword `return` in requirement body"))
      (diagnostic (code "unrecognized_declaration_in_scope") (severity error) (category parseerror) (span (offset 260) (line 12) (column 13) (len 10)) (message "unrecognized declaration `x` in requirement body"))
      (diagnostic (code "unexpected_keyword_in_scope") (severity error) (category parseerror) (span (offset 369) (line 18) (column 13) (len 25)) (message "unexpected keyword `first` in requirement body"))
      (diagnostic (code "unexpected_keyword_in_scope") (severity error) (category parseerror) (span (offset 484) (line 24) (column 13) (len 21)) (message "unexpected keyword `merge` in requirement body"))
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
  )
  (root (package (visibility none) (name "FramedConcernCalculationMembers") (body brace (part-def (name "T") (modifiers) (body semicolon)) (requirement-def (name "R1") (modifiers) (body brace (frame (concern-keyword true) (name "c") (short-name none) (type none) (multiplicity none) (subsets none) (redefines none) (value none) (body brace (malformed (code "unexpected_keyword_in_scope") (found "return x : T;") (span (offset 121) (line 5) (column 13) (len 26))) (subject (name "s") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))) (requirement-def (name "R2") (modifiers) (body brace (frame (concern-keyword true) (name "c") (short-name none) (type none) (multiplicity none) (subsets none) (redefines none) (value none) (body brace (subject (name "s") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (malformed (code "unrecognized_declaration_in_scope") (found "x") (span (offset 260) (line 12) (column 13) (len 10))))) (frame (concern-keyword true) (name "kept") (short-name none) (type none) (multiplicity none) (subsets none) (redefines none) (value none) (body semicolon)))) (requirement-def (name "R3") (modifiers) (body brace (frame (concern-keyword true) (name "c") (short-name none) (type none) (multiplicity none) (subsets none) (redefines none) (value none) (body brace (malformed (code "unexpected_keyword_in_scope") (found "first start;") (span (offset 369) (line 18) (column 13) (len 25))) (subject (name "s") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))) (requirement-def (name "R4") (modifiers) (body brace (frame (concern-keyword true) (name "c") (short-name none) (type none) (multiplicity none) (subsets none) (redefines none) (value none) (body brace (malformed (code "unexpected_keyword_in_scope") (found "merge m;") (span (offset 484) (line 24) (column 13) (len 21))) (subject (name "s") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))))))
)
~~~

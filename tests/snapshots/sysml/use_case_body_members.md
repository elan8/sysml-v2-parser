# META
~~~sexpr
(snapshot (type semantic) (description "Use-case-family bodies accept directed parameter shorthands (in/out with no kind keyword, spec42 Gap 45) and bare untyped actor declarations (spec42 Gap 46); variation requirement bodies accept the variant requirement kind keyword (spec42 Gap 44). A return declaration keeps a :>> clause written after its type, which is a different position from the leading anonymous return :>> target form. Nested case usages (use case / case / verification) are members of these bodies and keep the multiplicity and every subsets target their declaration tail used to discard."))
~~~
# SOURCE
~~~sysml
package UseCaseBodyMembers {
    analysis def A {
        out voltage :> electricPotential = vehicle.battery.voltage;
        out current = vehicle.battery.current;
    }
    use case def U {
        actor environment;
        actor passenger [0..4];
        actor driver : Person;
        analysis fuelEconomyAnalysis : A {
            in scenario = cityScenario;
        }
    }
    variation requirement r {
        variant requirement r1;
    }
    verification def VerificationCase {
        return verdict : VerdictKind :>> result;
        return :>> otherResult;
        abstract verification subVerificationCases : VerificationCase[0..*] :> verificationCases, subcases;
    }
    use case def UseCase {
        abstract use case subUseCases : UseCase[0..*] :> useCases, subcases;
    }
    case def Case {
        abstract case subcases : Case[0..*] :> cases, subcalculations;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "use_case_body_members.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package UseCaseBodyMembers {
    analysis def A {
        out voltage :> electricPotential = vehicle.battery.voltage;
        out current = vehicle.battery.current;
    }
    use case def U {
        actor environment;
        actor passenger[0..4];
        actor driver : Person;
        analysis fuelEconomyAnalysis : A {
            in scenario = cityScenario;
        }
    }
    variation requirement r {
        variant requirement r1;
    }
    verification def VerificationCase {
        return verdict : VerdictKind :>> result;
        return :>> otherResult;
        abstract verification subVerificationCases : VerificationCase[0..*] :> verificationCases, subcases;
    }
    use case def UseCase {
        abstract use case subUseCases : UseCase[0..*] :> useCases, subcases;
    }
    case def Case {
        abstract case subcases : Case[0..*] :> cases, subcalculations;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 274) (line 9) (column 24) (len 6)) (segments (segment 0 (token "Person") (name "Person") (separator none) (span (offset 274) (line 9) (column 24) (len 6)))))
    (reference r1 (scope relative) (span (offset 321) (line 10) (column 40) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 321) (line 10) (column 40) (len 1)))))
    (reference r2 (scope relative) (span (offset 514) (line 18) (column 26) (len 11)) (segments (segment 0 (token "VerdictKind") (name "VerdictKind") (separator none) (span (offset 514) (line 18) (column 26) (len 11)))))
    (reference r3 (scope relative) (span (offset 530) (line 18) (column 42) (len 6)) (segments (segment 0 (token "result") (name "result") (separator none) (span (offset 530) (line 18) (column 42) (len 6)))))
    (reference r4 (scope relative) (span (offset 557) (line 19) (column 20) (len 11)) (segments (segment 0 (token "otherResult") (name "otherResult") (separator none) (span (offset 557) (line 19) (column 20) (len 11)))))
    (reference r5 (scope relative) (span (offset 623) (line 20) (column 54) (len 16)) (segments (segment 0 (token "VerificationCase") (name "VerificationCase") (separator none) (span (offset 623) (line 20) (column 54) (len 16)))))
    (reference r6 (scope relative) (span (offset 649) (line 20) (column 80) (len 17)) (segments (segment 0 (token "verificationCases") (name "verificationCases") (separator none) (span (offset 649) (line 20) (column 80) (len 17)))))
    (reference r7 (scope relative) (span (offset 668) (line 20) (column 99) (len 8)) (segments (segment 0 (token "subcases") (name "subcases") (separator none) (span (offset 668) (line 20) (column 99) (len 8)))))
    (reference r8 (scope relative) (span (offset 751) (line 23) (column 41) (len 7)) (segments (segment 0 (token "UseCase") (name "UseCase") (separator none) (span (offset 751) (line 23) (column 41) (len 7)))))
    (reference r9 (scope relative) (span (offset 768) (line 23) (column 58) (len 8)) (segments (segment 0 (token "useCases") (name "useCases") (separator none) (span (offset 768) (line 23) (column 58) (len 8)))))
    (reference r10 (scope relative) (span (offset 778) (line 23) (column 68) (len 8)) (segments (segment 0 (token "subcases") (name "subcases") (separator none) (span (offset 778) (line 23) (column 68) (len 8)))))
    (reference r11 (scope relative) (span (offset 847) (line 26) (column 34) (len 4)) (segments (segment 0 (token "Case") (name "Case") (separator none) (span (offset 847) (line 26) (column 34) (len 4)))))
    (reference r12 (scope relative) (span (offset 861) (line 26) (column 48) (len 5)) (segments (segment 0 (token "cases") (name "cases") (separator none) (span (offset 861) (line 26) (column 48) (len 5)))))
    (reference r13 (scope relative) (span (offset 868) (line 26) (column 55) (len 15)) (segments (segment 0 (token "subcalculations") (name "subcalculations") (separator none) (span (offset 868) (line 26) (column 55) (len 15)))))
  )
  (root (package (visibility none) (name "UseCaseBodyMembers") (body brace (analysis-case-def (name "A") (modifiers) (body brace (in-out) (in-out))) (use-case-def (name "U") (modifiers) (body brace (actor (name "environment") (short-name none) (type none) (redefines none) (multiplicity none)) (actor (name "passenger") (short-name none) (type none) (redefines none) (multiplicity (lower (expression (span (offset 244) (line 8) (column 26) (len 1)) (integer 0))) (upper (expression (span (offset 247) (line 8) (column 29) (len 1)) (integer 4))))) (actor (name "driver") (short-name none) (type (ref r0)) (redefines none) (multiplicity none)) (analysis-case-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "fuelEconomyAnalysis") (short-name none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r1)))) (subsets none) (redefines none) (body brace (in-out))))) (requirement-usage (name "r") (short-name none) (typing none) (abstract false) (variation true) none (subsets none) (redefines none) (references none) (body brace (variant-usage (target none) (usage (requirement-usage)) (body absent)))) (verification-case-def (name "VerificationCase") (modifiers) (body brace (case-return (declaration "verdict") (target none) (type (ref r2)) (redefines (relationship (kind redefines) (implied false) (targets (ref r3)))) (feature-kind none) (subsetting false) (value none)) (case-return (declaration none) (target (ref r4)) (type none) (redefines none) (feature-kind none) (subsetting false) (value none)) (verification-case-usage (declaration (name "subVerificationCases") (short-name none) (abstract true) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r5)))) (subsets (relationship (kind subsets) (implied false) (targets (ref r6) (ref r7))))) (body semicolon)))) (use-case-def (name "UseCase") (modifiers) (body brace (use-case-usage (declaration (name "subUseCases") (short-name none) (abstract true) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r8)))) (subsets (relationship (kind subsets) (implied false) (targets (ref r9) (ref r10))))) (variation false) (body semicolon)))) (case-def (name "Case") (modifiers) (body brace (case-usage (declaration (name "subcases") (short-name none) (abstract true) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r11)))) (subsets (relationship (kind subsets) (implied false) (targets (ref r12) (ref r13))))) (body semicolon)))))))
)
~~~

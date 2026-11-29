# META
~~~sexpr
(snapshot (type recovery) (description "Incomplete require and verify target paths report recovery and leave valid later members and reference spans intact. SysML v2 clauses 8.2.2.21.1 and 8.2.2.24."))
~~~
# SOURCE
~~~sysml
package IncompleteTargets {
    requirement def FuelEconomy {
        require vehicleSpecification.;
        require vehicleSpecification.vehicleFuelEconomyRequirements;
    }
    verification def CheckMass {
        objective {
            verify vehicleSpecification.;
            verify vehicleSpecification.vehicleMassRequirement;
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "annex_a_requirement_targets_recovery.md"
    (diagnostics
      (diagnostic (code "recovered_requirement_body_element") (severity error) (category parseerror) (span (offset 70) (line 3) (column 9) (len 30)) (message "unexpected token in requirement body"))
      (diagnostic (code "recovery_cascade_suppressed") (severity warning) (category parseerror) (span (offset 70) (line 3) (column 9) (len 30)) (message "suppressed 1 cascading recovered diagnostic after earlier recovery errors"))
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
    (reference r0 (scope relative) (span (offset 117) (line 4) (column 17) (len 51)) (segments (segment 0 (token "vehicleSpecification") (name "vehicleSpecification") (separator none) (span (offset 117) (line 4) (column 17) (len 20))) (segment 1 (token "vehicleFuelEconomyRequirements") (name "vehicleFuelEconomyRequirements") (separator dot) (span (offset 138) (line 4) (column 38) (len 30)))))
    (reference r1 (scope relative) (span (offset 290) (line 9) (column 20) (len 43)) (segments (segment 0 (token "vehicleSpecification") (name "vehicleSpecification") (separator none) (span (offset 290) (line 9) (column 20) (len 20))) (segment 1 (token "vehicleMassRequirement") (name "vehicleMassRequirement") (separator dot) (span (offset 311) (line 9) (column 41) (len 22)))))
  )
  (root (package (visibility none) (name "IncompleteTargets") (body brace (requirement-def (name "FuelEconomy") (modifiers) (body brace (malformed (code "recovered_requirement_body_element") (found "require vehicleSpecification.;") (span (offset 70) (line 3) (column 9) (len 30))) (require-constraint (kind require) (constraint-keyword false) (name none) (target (ref r0)) (specializations) (value none) (body semicolon)))) (verification-case-def (name "CheckMass") (modifiers) (body brace (objective (visibility none) (name none) (type none) (body brace (malformed (code "recovered_requirement_body_element") (found "verify vehicleSpecification.;") (span (offset 241) (line 8) (column 13) (len 29))) (verify (explicit-requirement false) (requirement none) (target (ref r1)) (redefines none) (body semicolon)))))))))
)
~~~

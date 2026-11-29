# META
~~~sexpr
(snapshot (type semantic) (description "Annex A calculation and requirement members retain the constraint result, the dotted require and verify targets, and the verify body. SysML v2 clauses 8.2.2.19, 8.2.2.21.1 and 8.2.2.24."))
~~~
# SOURCE
~~~sysml
package AnnexAMembers {
    calc def Power {
        in required_power_avg;
        in mass;
        in tpd_avg;
        in distance;
        constraint { required_power_avg == 1/2 * mass * tpd_avg **(-3) / distance }
    }
    requirement def FuelEconomy {
        require vehicleSpecification.vehicleFuelEconomyRequirements;
    }
    verification def CheckMass {
        objective {
            verify vehicleSpecification.vehicleMassRequirement {
                redefines massActual = weighVehicle.massMeasured;
            }
            verify requirementPlan;
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "annex_a_calculation_and_requirement_members.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package AnnexAMembers {
    calc def Power {
        in required_power_avg;
        in mass;
        in tpd_avg;
        in distance;
        constraint {
            required_power_avg == 1 / 2 * mass * tpd_avg ** (-3) / distance
        }
    }
    requirement def FuelEconomy {
        require vehicleSpecification.vehicleFuelEconomyRequirements;
    }
    verification def CheckMass {
        objective {
            verify vehicleSpecification.vehicleMassRequirement {
                :>> massActual = weighVehicle.massMeasured;
            }
            verify requirementPlan;
        }
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 155) (line 7) (column 22) (len 18)) (segments (segment 0 (token "required_power_avg") (name "required_power_avg") (separator none) (span (offset 155) (line 7) (column 22) (len 18)))))
    (reference r1 (scope relative) (span (offset 183) (line 7) (column 50) (len 4)) (segments (segment 0 (token "mass") (name "mass") (separator none) (span (offset 183) (line 7) (column 50) (len 4)))))
    (reference r2 (scope relative) (span (offset 190) (line 7) (column 57) (len 7)) (segments (segment 0 (token "tpd_avg") (name "tpd_avg") (separator none) (span (offset 190) (line 7) (column 57) (len 7)))))
    (reference r3 (scope relative) (span (offset 207) (line 7) (column 74) (len 8)) (segments (segment 0 (token "distance") (name "distance") (separator none) (span (offset 207) (line 7) (column 74) (len 8)))))
    (reference r4 (scope relative) (span (offset 274) (line 10) (column 17) (len 51)) (segments (segment 0 (token "vehicleSpecification") (name "vehicleSpecification") (separator none) (span (offset 274) (line 10) (column 17) (len 20))) (segment 1 (token "vehicleFuelEconomyRequirements") (name "vehicleFuelEconomyRequirements") (separator dot) (span (offset 295) (line 10) (column 38) (len 30)))))
    (reference r5 (scope relative) (span (offset 405) (line 14) (column 20) (len 43)) (segments (segment 0 (token "vehicleSpecification") (name "vehicleSpecification") (separator none) (span (offset 405) (line 14) (column 20) (len 20))) (segment 1 (token "vehicleMassRequirement") (name "vehicleMassRequirement") (separator dot) (span (offset 426) (line 14) (column 41) (len 22)))))
    (reference r6 (scope relative) (span (offset 550) (line 17) (column 20) (len 15)) (segments (segment 0 (token "requirementPlan") (name "requirementPlan") (separator none) (span (offset 550) (line 17) (column 20) (len 15)))))
  )
  (root (package (visibility none) (name "AnnexAMembers") (body brace (calc-def (name "Power") (modifiers) (body brace (in-out (direction in) (kind none) (reference false) (declaration "required_power_avg") (short-name none) (subsets none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (redefines none) (value none) (span (offset 53) (line 3) (column 9) (len 22))) (in-out (direction in) (kind none) (reference false) (declaration "mass") (short-name none) (subsets none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (redefines none) (value none) (span (offset 84) (line 4) (column 9) (len 8))) (in-out (direction in) (kind none) (reference false) (declaration "tpd_avg") (short-name none) (subsets none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (redefines none) (value none) (span (offset 101) (line 5) (column 9) (len 11))) (in-out (direction in) (kind none) (reference false) (declaration "distance") (short-name none) (subsets none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (redefines none) (value none) (span (offset 121) (line 6) (column 9) (len 12))) (constraint-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (type none) (multiplicity none) (subsets none) (redefines none) (body brace (expression (span (offset 155) (line 7) (column 22) (len 60)) (binary (operator "==") (left (expression (span (offset 155) (line 7) (column 22) (len 18)) (ref r0))) (right (expression (span (offset 177) (line 7) (column 44) (len 38)) (binary (operator "/") (left (expression (span (offset 177) (line 7) (column 44) (len 27)) (binary (operator "**") (left (expression (span (offset 177) (line 7) (column 44) (len 20)) (binary (operator "*") (left (expression (span (offset 177) (line 7) (column 44) (len 10)) (binary (operator "*") (left (expression (span (offset 177) (line 7) (column 44) (len 3)) (binary (operator "/") (left (expression (span (offset 177) (line 7) (column 44) (len 1)) (integer 1))) (right (expression (span (offset 179) (line 7) (column 46) (len 1)) (integer 2)))))) (right (expression (span (offset 183) (line 7) (column 50) (len 4)) (ref r1)))))) (right (expression (span (offset 190) (line 7) (column 57) (len 7)) (ref r2)))))) (right (expression (span (offset 200) (line 7) (column 67) (len 4)) (sequence (sequence-list (element first (expression (span (offset 201) (line 7) (column 68) (len 2)) (unary (operator "-") (operand (expression (span (offset 202) (line 7) (column 69) (len 1)) (integer 3))))))))))))) (right (expression (span (offset 207) (line 7) (column 74) (len 8)) (ref r3)))))))))))) (requirement-def (name "FuelEconomy") (modifiers) (body brace (require-constraint (kind require) (constraint-keyword false) (name none) (target (ref r4)) (specializations) (value none) (body semicolon)))) (verification-case-def (name "CheckMass") (modifiers) (body brace (objective (visibility none) (name none) (type none) (body brace (verify (explicit-requirement false) (requirement none) (target (ref r5)) (redefines none) (body brace (attribute-usage))) (verify (explicit-requirement false) (requirement none) (target (ref r6)) (redefines none) (body semicolon)))))))))
)
~~~

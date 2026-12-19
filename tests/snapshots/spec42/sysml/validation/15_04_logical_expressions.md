# META
~~~sexpr
(snapshot (type semantic) (description "SysML Validation (15-Properties-Values-Expressions): 15_04-Logical Expressions"))
~~~
# SOURCE
~~~sysml
package '15_04-Logical Expressions' {
	private import ScalarValues::*;
	
	part def Engine;
	part def '4CylEngine' :> Engine;
	part def '6CylEngine' :> Engine;
	
	part def Transmission;
	part def ManualTransmission :> Transmission;
	part def AutomaticTransmission :> Transmission;
	
	part def Vehicle {
		attribute isHighPerformance: Boolean;
		
		part engine: Engine[1];
		part transmission: Transmission[1];
		
		assert constraint {
			if isHighPerformance? engine istype '6CylEngine'
			else engine istype '4CylEngine'
		}
		
		assert constraint {
			(engine istype '4CylEngine' and 
			 transmission istype ManualTransmission) xor
			(engine istype '6CylEngine' and
			 transmission istype AutomaticTransmission)
		}
	}
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "15_04_logical_expressions.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package '15_04-Logical Expressions' {
    private import ScalarValues::*;
    part def Engine;
    part def '4CylEngine' :> Engine;
    part def '6CylEngine' :> Engine;
    part def Transmission;
    part def ManualTransmission :> Transmission;
    part def AutomaticTransmission :> Transmission;
    part def Vehicle {
        attribute isHighPerformance : Boolean;
        part engine : Engine[1];
        part transmission : Transmission[1];
        assert constraint {
            if isHighPerformance ? engine istype '6CylEngine' else engine istype '4CylEngine'
        }
        assert constraint {
            (engine istype '4CylEngine' && transmission istype ManualTransmission) xor (engine istype '6CylEngine' && transmission istype AutomaticTransmission)
        }
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 54) (line 2) (column 17) (len 12)) (segments (segment 0 (token "ScalarValues") (name "ScalarValues") (separator none) (span (offset 54) (line 2) (column 17) (len 12)))))
    (reference r1 (scope relative) (span (offset 333) (line 13) (column 32) (len 7)) (segments (segment 0 (token "Boolean") (name "Boolean") (separator none) (span (offset 333) (line 13) (column 32) (len 7)))))
    (reference r2 (scope relative) (span (offset 360) (line 15) (column 16) (len 6)) (segments (segment 0 (token "Engine") (name "Engine") (separator none) (span (offset 360) (line 15) (column 16) (len 6)))))
    (reference r3 (scope relative) (span (offset 392) (line 16) (column 22) (len 12)) (segments (segment 0 (token "Transmission") (name "Transmission") (separator none) (span (offset 392) (line 16) (column 22) (len 12)))))
    (reference r4 (scope relative) (span (offset 440) (line 19) (column 7) (len 17)) (segments (segment 0 (token "isHighPerformance") (name "isHighPerformance") (separator none) (span (offset 440) (line 19) (column 7) (len 17)))))
    (reference r5 (scope relative) (span (offset 459) (line 19) (column 26) (len 6)) (segments (segment 0 (token "engine") (name "engine") (separator none) (span (offset 459) (line 19) (column 26) (len 6)))))
    (reference r6 (scope relative) (span (offset 473) (line 19) (column 40) (len 12)) (segments (segment 0 (token "'6CylEngine'") (name "6CylEngine") (separator none) (span (offset 473) (line 19) (column 40) (len 12)))))
    (reference r7 (scope relative) (span (offset 494) (line 20) (column 9) (len 6)) (segments (segment 0 (token "engine") (name "engine") (separator none) (span (offset 494) (line 20) (column 9) (len 6)))))
    (reference r8 (scope relative) (span (offset 508) (line 20) (column 23) (len 12)) (segments (segment 0 (token "'4CylEngine'") (name "4CylEngine") (separator none) (span (offset 508) (line 20) (column 23) (len 12)))))
    (reference r9 (scope relative) (span (offset 554) (line 24) (column 5) (len 6)) (segments (segment 0 (token "engine") (name "engine") (separator none) (span (offset 554) (line 24) (column 5) (len 6)))))
    (reference r10 (scope relative) (span (offset 568) (line 24) (column 19) (len 12)) (segments (segment 0 (token "'4CylEngine'") (name "4CylEngine") (separator none) (span (offset 568) (line 24) (column 19) (len 12)))))
    (reference r11 (scope relative) (span (offset 590) (line 25) (column 5) (len 12)) (segments (segment 0 (token "transmission") (name "transmission") (separator none) (span (offset 590) (line 25) (column 5) (len 12)))))
    (reference r12 (scope relative) (span (offset 610) (line 25) (column 25) (len 18)) (segments (segment 0 (token "ManualTransmission") (name "ManualTransmission") (separator none) (span (offset 610) (line 25) (column 25) (len 18)))))
    (reference r13 (scope relative) (span (offset 638) (line 26) (column 5) (len 6)) (segments (segment 0 (token "engine") (name "engine") (separator none) (span (offset 638) (line 26) (column 5) (len 6)))))
    (reference r14 (scope relative) (span (offset 652) (line 26) (column 19) (len 12)) (segments (segment 0 (token "'6CylEngine'") (name "6CylEngine") (separator none) (span (offset 652) (line 26) (column 19) (len 12)))))
    (reference r15 (scope relative) (span (offset 673) (line 27) (column 5) (len 12)) (segments (segment 0 (token "transmission") (name "transmission") (separator none) (span (offset 673) (line 27) (column 5) (len 12)))))
    (reference r16 (scope relative) (span (offset 693) (line 27) (column 25) (len 21)) (segments (segment 0 (token "AutomaticTransmission") (name "AutomaticTransmission") (separator none) (span (offset 693) (line 27) (column 25) (len 21)))))
  )
  (root (package (visibility none) (name "15_04-Logical Expressions") (body brace (import (visibility private) (target (span (span (offset 54) (line 2) (column 17) (len 15))) (all none) (ref r0) (shape (namespace (wildcard-suffix (span (span (offset 66) (line 2) (column 29) (len 3))) (separator (span (offset 66) (line 2) (column 29) (len 2))) (marker (span (offset 68) (line 2) (column 31) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (part-def (name "Engine") (modifiers) (body semicolon)) (part-def (name "4CylEngine") (modifiers) (body semicolon)) (part-def (name "6CylEngine") (modifiers) (body semicolon)) (part-def (name "Transmission") (modifiers) (body semicolon)) (part-def (name "ManualTransmission") (modifiers) (body semicolon)) (part-def (name "AutomaticTransmission") (modifiers) (body semicolon)) (part-def (name "Vehicle") (modifiers) (body brace (attribute-usage (declaration-name "isHighPerformance") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r1)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "engine") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (multiplicity (lower none) (upper (expression (span (offset 367) (line 15) (column 23) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "transmission") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3)))) (multiplicity (lower none) (upper (expression (span (offset 405) (line 16) (column 35) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (assert-constraint (visibility none) (negated false) (target none) (declaration none) (short-name none) (type none) (body brace (expression (span (offset 437) (line 19) (column 4) (len 83)) (conditional (test (expression (span (offset 440) (line 19) (column 7) (len 17)) (ref r4))) (then (expression (span (offset 459) (line 19) (column 26) (len 26)) (type-check (kind istype) (operand (expression (span (offset 459) (line 19) (column 26) (len 6)) (ref r5))) (type (ref r6))))) (else (expression (span (offset 494) (line 20) (column 9) (len 26)) (type-check (kind istype) (operand (expression (span (offset 494) (line 20) (column 9) (len 6)) (ref r7))) (type (ref r8))))))))) (assert-constraint (visibility none) (negated false) (target none) (declaration none) (short-name none) (type none) (body brace (expression (span (offset 553) (line 24) (column 4) (len 162)) (binary (operator "xor") (left (expression (span (offset 553) (line 24) (column 4) (len 76)) (sequence (sequence-list (element first (expression (span (offset 554) (line 24) (column 5) (len 74)) (binary (operator "&&") (left (expression (span (offset 554) (line 24) (column 5) (len 26)) (type-check (kind istype) (operand (expression (span (offset 554) (line 24) (column 5) (len 6)) (ref r9))) (type (ref r10))))) (right (expression (span (offset 590) (line 25) (column 5) (len 38)) (type-check (kind istype) (operand (expression (span (offset 590) (line 25) (column 5) (len 12)) (ref r11))) (type (ref r12)))))))))))) (right (expression (span (offset 637) (line 26) (column 4) (len 78)) (sequence (sequence-list (element first (expression (span (offset 638) (line 26) (column 5) (len 76)) (binary (operator "&&") (left (expression (span (offset 638) (line 26) (column 5) (len 26)) (type-check (kind istype) (operand (expression (span (offset 638) (line 26) (column 5) (len 6)) (ref r13))) (type (ref r14))))) (right (expression (span (offset 673) (line 27) (column 5) (len 41)) (type-check (kind istype) (operand (expression (span (offset 673) (line 27) (column 5) (len 12)) (ref r15))) (type (ref r16)))))))))))))))))))))
)
~~~

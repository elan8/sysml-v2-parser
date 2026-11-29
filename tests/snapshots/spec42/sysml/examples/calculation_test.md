# META
~~~sexpr
(snapshot (type semantic) (description "SysML Example (Simple Tests): CalculationTest"))
~~~
# SOURCE
~~~sysml
package CalculationExample {
	private import ISQ::*;
	private import NumericalFunctions::*;
	
	part def VehiclePart {
		attribute m : MassValue;
	}
	
	part def Vehicle :> VehiclePart;
	
	part vehicle : Vehicle {		
		part eng : VehiclePart;		
		part trans : VehiclePart;
		attribute ::> m = ms.totalMass;
	}
	
	calc def MassSum {
		in partMasses : MassValue[0..*];
		return totalMass : MassValue = sum(partMasses);
	}
	
	calc ms: MassSum {
		in partMasses = (vehicle.eng.m, vehicle.trans.m);
		return totalMass;
	}
	
	part vehicles[*] = (vehicle, vehicle);
	attribute masses1[*] = (vehicles as VehiclePart).m;
	attribute masses2[*] = (vehicles as vehicle).m;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "calculation_test.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package CalculationExample {
    private import ISQ::*;
    private import NumericalFunctions::*;
    part def VehiclePart {
        attribute m : MassValue;
    }
    part def Vehicle :> VehiclePart;
    part vehicle : Vehicle {
        part eng : VehiclePart;
        part trans : VehiclePart;
        attribute ::> m = ms.totalMass;
    }
    calc def MassSum {
        in partMasses : MassValue[0..*];
        return totalMass : MassValue = sum(partMasses);
    }
    calc ms : MassSum {
        in partMasses = (vehicle.eng.m, vehicle.trans.m);
        return totalMass;
    }
    part vehicles[*] = (vehicle, vehicle);
    attribute masses1[*] = (vehicles as VehiclePart).m;
    attribute masses2[*] = (vehicles as vehicle).m;
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 45) (line 2) (column 17) (len 3)) (segments (segment 0 (token "ISQ") (name "ISQ") (separator none) (span (offset 45) (line 2) (column 17) (len 3)))))
    (reference r1 (scope relative) (span (offset 69) (line 3) (column 17) (len 18)) (segments (segment 0 (token "NumericalFunctions") (name "NumericalFunctions") (separator none) (span (offset 69) (line 3) (column 17) (len 18)))))
    (reference r2 (scope relative) (span (offset 134) (line 6) (column 17) (len 9)) (segments (segment 0 (token "MassValue") (name "MassValue") (separator none) (span (offset 134) (line 6) (column 17) (len 9)))))
    (reference r3 (scope relative) (span (offset 202) (line 11) (column 17) (len 7)) (segments (segment 0 (token "Vehicle") (name "Vehicle") (separator none) (span (offset 202) (line 11) (column 17) (len 7)))))
    (reference r4 (scope relative) (span (offset 227) (line 12) (column 14) (len 11)) (segments (segment 0 (token "VehiclePart") (name "VehiclePart") (separator none) (span (offset 227) (line 12) (column 14) (len 11)))))
    (reference r5 (scope relative) (span (offset 257) (line 13) (column 16) (len 11)) (segments (segment 0 (token "VehiclePart") (name "VehiclePart") (separator none) (span (offset 257) (line 13) (column 16) (len 11)))))
    (reference r6 (scope relative) (span (offset 286) (line 14) (column 17) (len 1)) (segments (segment 0 (token "m") (name "m") (separator none) (span (offset 286) (line 14) (column 17) (len 1)))))
    (reference r7 (scope relative) (span (offset 290) (line 14) (column 21) (len 2)) (segments (segment 0 (token "ms") (name "ms") (separator none) (span (offset 290) (line 14) (column 21) (len 2)))))
    (reference r8 (scope relative) (span (offset 293) (line 14) (column 24) (len 9)) (segments (segment 0 (token "totalMass") (name "totalMass") (separator none) (span (offset 293) (line 14) (column 24) (len 9)))))
    (reference r9 (scope relative) (span (offset 347) (line 18) (column 19) (len 9)) (segments (segment 0 (token "MassValue") (name "MassValue") (separator none) (span (offset 347) (line 18) (column 19) (len 9)))))
    (reference r10 (scope relative) (span (offset 429) (line 22) (column 11) (len 7)) (segments (segment 0 (token "MassSum") (name "MassSum") (separator none) (span (offset 429) (line 22) (column 11) (len 7)))))
    (reference r11 (scope relative) (span (offset 458) (line 23) (column 20) (len 7)) (segments (segment 0 (token "vehicle") (name "vehicle") (separator none) (span (offset 458) (line 23) (column 20) (len 7)))))
    (reference r12 (scope relative) (span (offset 466) (line 23) (column 28) (len 3)) (segments (segment 0 (token "eng") (name "eng") (separator none) (span (offset 466) (line 23) (column 28) (len 3)))))
    (reference r13 (scope relative) (span (offset 470) (line 23) (column 32) (len 1)) (segments (segment 0 (token "m") (name "m") (separator none) (span (offset 470) (line 23) (column 32) (len 1)))))
    (reference r14 (scope relative) (span (offset 473) (line 23) (column 35) (len 7)) (segments (segment 0 (token "vehicle") (name "vehicle") (separator none) (span (offset 473) (line 23) (column 35) (len 7)))))
    (reference r15 (scope relative) (span (offset 481) (line 23) (column 43) (len 5)) (segments (segment 0 (token "trans") (name "trans") (separator none) (span (offset 481) (line 23) (column 43) (len 5)))))
    (reference r16 (scope relative) (span (offset 487) (line 23) (column 49) (len 1)) (segments (segment 0 (token "m") (name "m") (separator none) (span (offset 487) (line 23) (column 49) (len 1)))))
    (reference r17 (scope relative) (span (offset 537) (line 27) (column 22) (len 7)) (segments (segment 0 (token "vehicle") (name "vehicle") (separator none) (span (offset 537) (line 27) (column 22) (len 7)))))
    (reference r18 (scope relative) (span (offset 546) (line 27) (column 31) (len 7)) (segments (segment 0 (token "vehicle") (name "vehicle") (separator none) (span (offset 546) (line 27) (column 31) (len 7)))))
  )
  (root (package (visibility none) (name "CalculationExample") (body brace (import (visibility private) (target (span (span (offset 45) (line 2) (column 17) (len 6))) (all none) (ref r0) (shape (namespace (wildcard-suffix (span (span (offset 48) (line 2) (column 20) (len 3))) (separator (span (offset 48) (line 2) (column 20) (len 2))) (marker (span (offset 50) (line 2) (column 22) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 69) (line 3) (column 17) (len 21))) (all none) (ref r1) (shape (namespace (wildcard-suffix (span (span (offset 87) (line 3) (column 35) (len 3))) (separator (span (offset 87) (line 3) (column 35) (len 2))) (marker (span (offset 89) (line 3) (column 37) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (part-def (name "VehiclePart") (modifiers) (body brace (attribute-usage (declaration-name "m") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-def (name "Vehicle") (modifiers) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "vehicle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "eng") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "trans") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r5)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (attribute-usage (declaration-name none) (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references (relationship (kind references) (spelling operator) (target (ref r6)))) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 290) (line 14) (column 21) (len 12)) (member-access (base (expression (span (offset 290) (line 14) (column 21) (len 2)) (ref r7))) (separator dot) (member (ref r8))))))) (body semicolon)))) (calc-def (name "MassSum") (modifiers) (body brace (in-out (direction in) (kind none) (reference false) (declaration "partMasses") (short-name none) (subsets none) (type (ref r9)) (multiplicity (lower (expression (span (offset 357) (line 18) (column 29) (len 1)) (integer 0))) (upper (expression (span (offset 360) (line 18) (column 32) (len 1)) (infinity)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (redefines none) (value none) (span (offset 331) (line 18) (column 3) (len 32))) (return-declaration (name "totalMass") (short-name none)))) (calc-usage (name "ms") (short-name none) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r10)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body brace (in-out (direction in) (kind none) (reference false) (declaration "partMasses") (short-name none) (subsets none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (redefines none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 457) (line 23) (column 19) (len 32)) (sequence (sequence-list (element first (expression (span (offset 458) (line 23) (column 20) (len 13)) (member-access (base (expression (span (offset 458) (line 23) (column 20) (len 11)) (member-access (base (expression (span (offset 458) (line 23) (column 20) (len 7)) (ref r11))) (separator dot) (member (ref r12))))) (separator dot) (member (ref r13))))) (element comma (expression (span (offset 473) (line 23) (column 35) (len 15)) (member-access (base (expression (span (offset 473) (line 23) (column 35) (len 13)) (member-access (base (expression (span (offset 473) (line 23) (column 35) (len 7)) (ref r14))) (separator dot) (member (ref r15))))) (separator dot) (member (ref r16))))))))))) (span (offset 441) (line 23) (column 3) (len 49))) (return-declaration (name "totalMass") (short-name none)))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "vehicles") (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 531) (line 27) (column 16) (len 1)) (infinity)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 536) (line 27) (column 21) (len 18)) (sequence (sequence-list (element first (expression (span (offset 537) (line 27) (column 22) (len 7)) (ref r17))) (element comma (expression (span (offset 546) (line 27) (column 31) (len 7)) (ref r18))))))))) (body semicolon)) (attribute-usage) (attribute-usage))))
)
~~~

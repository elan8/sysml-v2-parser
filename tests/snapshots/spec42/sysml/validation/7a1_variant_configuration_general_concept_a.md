# META
~~~sexpr
(snapshot (type semantic) (description "SysML Validation (07-Variant Configuration): 7a1-Variant Configuration - General Concept-a"))
~~~
# SOURCE
~~~sysml
package '7a1-Variant Configuration - General Concept-a' {
	
	action doX;
	action doY;
	
	part part1;
	part part2;
	part part3 {
		port p1;
	}
	part part4;
	part part5 {
		port p2;
		variation perform action doXorY {
			variant perform doX;
			variant perform doY;
		}
	}
	part part6;
	
	abstract part def SubsystemA {
		abstract part :>> part3[0..1];
	}
	
	abstract part def SubsystemB {
		abstract part :>> part5[1];		
	}
	
	part anyVehicleConfig {
		
		variation part subsystemA : SubsystemA {
			variant part subsystem1 : SubsystemA {
				part :>> part1[1];
				part :>> part2[1];
			}
			variant part subsystem2 : SubsystemA {
				part :>> part2[1];
				part :>> part3[1];
			}
		}

		variation part subsystemB : SubsystemB {
			variant part subsystem3 : SubsystemB {
				part :>> part4[1];
				part :>> part5[1];
			}
			variant part subsystem4 : SubsystemB {
				part :>> part5[1];
				part :>> part6[1];
			}
		}
		
		connect [0..1] subsystemA.part3.p1 to [1] subsystemB.part5.p2;
		
		assert constraint {
			subsystemA != subsystemA::subsystem2 | 
			subsystemB == subsystemB::subsystem3
		}
		
	}
	
	part vehicleConfigA :> anyVehicleConfig {		
		part :>> subsystemA = subsystemA::subsystem1;
		part :>> subsystemB = subsystemB::subsystem3 {
			part :>> part5 {
				perform action :>> doXorY = doX;
			}
		}
	}
	
	part VehicleConfigB :> anyVehicleConfig {
		part :>> subsystemA = subsystemA::subsystem2;
		part :>> subsystemB = subsystemB::subsystem4 {
			part :>> part5 {
				perform action :>> doXorY = doY;
			}
		}
	}
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "7a1_variant_configuration_general_concept_a.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package '7a1-Variant Configuration - General Concept-a' {
    action doX;
    action doY;
    part part1;
    part part2;
    part part3 {
        port p1;
    }
    part part4;
    part part5 {
        port p2;
        variation perform action doXorY {
            variant perform doX;
            variant perform doY;
        }
    }
    part part6;
    abstract part def SubsystemA {
        abstract part :>> part3[0..1];
    }
    abstract part def SubsystemB {
        abstract part :>> part5[1];
    }
    part anyVehicleConfig {
        variation part subsystemA : SubsystemA {
            variant part subsystem1 : SubsystemA {
                part :>> part1[1];
                part :>> part2[1];
            }
            variant part subsystem2 : SubsystemA {
                part :>> part2[1];
                part :>> part3[1];
            }
        }
        variation part subsystemB : SubsystemB {
            variant part subsystem3 : SubsystemB {
                part :>> part4[1];
                part :>> part5[1];
            }
            variant part subsystem4 : SubsystemB {
                part :>> part5[1];
                part :>> part6[1];
            }
        }
        connect [0..1] subsystemA.part3.p1 to [1] subsystemB.part5.p2;
        assert constraint {
            subsystemA != subsystemA::subsystem2 | subsystemB == subsystemB::subsystem3
        }
    }
    part vehicleConfigA :> anyVehicleConfig {
        part :>> subsystemA = subsystemA::subsystem1;
        part :>> subsystemB = subsystemB::subsystem3 {
            part :>> part5 {
                perform action :>> doXorY = doX;
            }
        }
    }
    part VehicleConfigB :> anyVehicleConfig {
        part :>> subsystemA = subsystemA::subsystem2;
        part :>> subsystemB = subsystemB::subsystem4 {
            part :>> part5 {
                perform action :>> doXorY = doY;
            }
        }
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 338) (line 22) (column 21) (len 5)) (segments (segment 0 (token "part3") (name "part3") (separator none) (span (offset 338) (line 22) (column 21) (len 5)))))
    (reference r1 (scope relative) (span (offset 408) (line 26) (column 21) (len 5)) (segments (segment 0 (token "part5") (name "part5") (separator none) (span (offset 408) (line 26) (column 21) (len 5)))))
    (reference r2 (scope relative) (span (offset 483) (line 31) (column 31) (len 10)) (segments (segment 0 (token "SubsystemA") (name "SubsystemA") (separator none) (span (offset 483) (line 31) (column 31) (len 10)))))
    (reference r3 (scope relative) (span (offset 525) (line 32) (column 30) (len 10)) (segments (segment 0 (token "SubsystemA") (name "SubsystemA") (separator none) (span (offset 525) (line 32) (column 30) (len 10)))))
    (reference r4 (scope relative) (span (offset 551) (line 33) (column 14) (len 5)) (segments (segment 0 (token "part1") (name "part1") (separator none) (span (offset 551) (line 33) (column 14) (len 5)))))
    (reference r5 (scope relative) (span (offset 574) (line 34) (column 14) (len 5)) (segments (segment 0 (token "part2") (name "part2") (separator none) (span (offset 574) (line 34) (column 14) (len 5)))))
    (reference r6 (scope relative) (span (offset 618) (line 36) (column 30) (len 10)) (segments (segment 0 (token "SubsystemA") (name "SubsystemA") (separator none) (span (offset 618) (line 36) (column 30) (len 10)))))
    (reference r7 (scope relative) (span (offset 644) (line 37) (column 14) (len 5)) (segments (segment 0 (token "part2") (name "part2") (separator none) (span (offset 644) (line 37) (column 14) (len 5)))))
    (reference r8 (scope relative) (span (offset 667) (line 38) (column 14) (len 5)) (segments (segment 0 (token "part3") (name "part3") (separator none) (span (offset 667) (line 38) (column 14) (len 5)))))
    (reference r9 (scope relative) (span (offset 717) (line 42) (column 31) (len 10)) (segments (segment 0 (token "SubsystemB") (name "SubsystemB") (separator none) (span (offset 717) (line 42) (column 31) (len 10)))))
    (reference r10 (scope relative) (span (offset 759) (line 43) (column 30) (len 10)) (segments (segment 0 (token "SubsystemB") (name "SubsystemB") (separator none) (span (offset 759) (line 43) (column 30) (len 10)))))
    (reference r11 (scope relative) (span (offset 785) (line 44) (column 14) (len 5)) (segments (segment 0 (token "part4") (name "part4") (separator none) (span (offset 785) (line 44) (column 14) (len 5)))))
    (reference r12 (scope relative) (span (offset 808) (line 45) (column 14) (len 5)) (segments (segment 0 (token "part5") (name "part5") (separator none) (span (offset 808) (line 45) (column 14) (len 5)))))
    (reference r13 (scope relative) (span (offset 852) (line 47) (column 30) (len 10)) (segments (segment 0 (token "SubsystemB") (name "SubsystemB") (separator none) (span (offset 852) (line 47) (column 30) (len 10)))))
    (reference r14 (scope relative) (span (offset 878) (line 48) (column 14) (len 5)) (segments (segment 0 (token "part5") (name "part5") (separator none) (span (offset 878) (line 48) (column 14) (len 5)))))
    (reference r15 (scope relative) (span (offset 901) (line 49) (column 14) (len 5)) (segments (segment 0 (token "part6") (name "part6") (separator none) (span (offset 901) (line 49) (column 14) (len 5)))))
    (reference r16 (scope relative) (span (offset 1016) (line 56) (column 4) (len 10)) (segments (segment 0 (token "subsystemA") (name "subsystemA") (separator none) (span (offset 1016) (line 56) (column 4) (len 10)))))
    (reference r17 (scope relative) (span (offset 1030) (line 56) (column 18) (len 22)) (segments (segment 0 (token "subsystemA") (name "subsystemA") (separator none) (span (offset 1030) (line 56) (column 18) (len 10))) (segment 1 (token "subsystem2") (name "subsystem2") (separator colon-colon) (span (offset 1042) (line 56) (column 30) (len 10)))))
    (reference r18 (scope relative) (span (offset 1059) (line 57) (column 4) (len 10)) (segments (segment 0 (token "subsystemB") (name "subsystemB") (separator none) (span (offset 1059) (line 57) (column 4) (len 10)))))
    (reference r19 (scope relative) (span (offset 1073) (line 57) (column 18) (len 22)) (segments (segment 0 (token "subsystemB") (name "subsystemB") (separator none) (span (offset 1073) (line 57) (column 18) (len 10))) (segment 1 (token "subsystem3") (name "subsystem3") (separator colon-colon) (span (offset 1085) (line 57) (column 30) (len 10)))))
    (reference r20 (scope relative) (span (offset 1132) (line 62) (column 25) (len 16)) (segments (segment 0 (token "anyVehicleConfig") (name "anyVehicleConfig") (separator none) (span (offset 1132) (line 62) (column 25) (len 16)))))
    (reference r21 (scope relative) (span (offset 1164) (line 63) (column 12) (len 10)) (segments (segment 0 (token "subsystemA") (name "subsystemA") (separator none) (span (offset 1164) (line 63) (column 12) (len 10)))))
    (reference r22 (scope relative) (span (offset 1177) (line 63) (column 25) (len 22)) (segments (segment 0 (token "subsystemA") (name "subsystemA") (separator none) (span (offset 1177) (line 63) (column 25) (len 10))) (segment 1 (token "subsystem1") (name "subsystem1") (separator colon-colon) (span (offset 1189) (line 63) (column 37) (len 10)))))
    (reference r23 (scope relative) (span (offset 1212) (line 64) (column 12) (len 10)) (segments (segment 0 (token "subsystemB") (name "subsystemB") (separator none) (span (offset 1212) (line 64) (column 12) (len 10)))))
    (reference r24 (scope relative) (span (offset 1225) (line 64) (column 25) (len 22)) (segments (segment 0 (token "subsystemB") (name "subsystemB") (separator none) (span (offset 1225) (line 64) (column 25) (len 10))) (segment 1 (token "subsystem3") (name "subsystem3") (separator colon-colon) (span (offset 1237) (line 64) (column 37) (len 10)))))
    (reference r25 (scope relative) (span (offset 1262) (line 65) (column 13) (len 5)) (segments (segment 0 (token "part5") (name "part5") (separator none) (span (offset 1262) (line 65) (column 13) (len 5)))))
    (reference r26 (scope relative) (span (offset 1293) (line 66) (column 24) (len 6)) (segments (segment 0 (token "doXorY") (name "doXorY") (separator none) (span (offset 1293) (line 66) (column 24) (len 6)))))
    (reference r27 (scope relative) (span (offset 1302) (line 66) (column 33) (len 3)) (segments (segment 0 (token "doX") (name "doX") (separator none) (span (offset 1302) (line 66) (column 33) (len 3)))))
    (reference r28 (scope relative) (span (offset 1345) (line 71) (column 25) (len 16)) (segments (segment 0 (token "anyVehicleConfig") (name "anyVehicleConfig") (separator none) (span (offset 1345) (line 71) (column 25) (len 16)))))
    (reference r29 (scope relative) (span (offset 1375) (line 72) (column 12) (len 10)) (segments (segment 0 (token "subsystemA") (name "subsystemA") (separator none) (span (offset 1375) (line 72) (column 12) (len 10)))))
    (reference r30 (scope relative) (span (offset 1388) (line 72) (column 25) (len 22)) (segments (segment 0 (token "subsystemA") (name "subsystemA") (separator none) (span (offset 1388) (line 72) (column 25) (len 10))) (segment 1 (token "subsystem2") (name "subsystem2") (separator colon-colon) (span (offset 1400) (line 72) (column 37) (len 10)))))
    (reference r31 (scope relative) (span (offset 1423) (line 73) (column 12) (len 10)) (segments (segment 0 (token "subsystemB") (name "subsystemB") (separator none) (span (offset 1423) (line 73) (column 12) (len 10)))))
    (reference r32 (scope relative) (span (offset 1436) (line 73) (column 25) (len 22)) (segments (segment 0 (token "subsystemB") (name "subsystemB") (separator none) (span (offset 1436) (line 73) (column 25) (len 10))) (segment 1 (token "subsystem4") (name "subsystem4") (separator colon-colon) (span (offset 1448) (line 73) (column 37) (len 10)))))
    (reference r33 (scope relative) (span (offset 1473) (line 74) (column 13) (len 5)) (segments (segment 0 (token "part5") (name "part5") (separator none) (span (offset 1473) (line 74) (column 13) (len 5)))))
    (reference r34 (scope relative) (span (offset 1504) (line 75) (column 24) (len 6)) (segments (segment 0 (token "doXorY") (name "doXorY") (separator none) (span (offset 1504) (line 75) (column 24) (len 6)))))
    (reference r35 (scope relative) (span (offset 1513) (line 75) (column 33) (len 3)) (segments (segment 0 (token "doY") (name "doY") (separator none) (span (offset 1513) (line 75) (column 33) (len 3)))))
  )
  (root (package (visibility none) (name "7a1-Variant Configuration - General Concept-a") (body brace (action-usage (keyword action) (name "doX") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (action-usage (keyword action) (name "doY") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "part1") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "part2") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "part3") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "p1") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "part4") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "part5") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "p2") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (perform (target (action (name "doXorY") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none))) (value none) (body brace (variant-usage (target none) (usage (perform)) (body absent)) (variant-usage (target none) (usage (perform)) (body absent)))))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "part6") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-def (name "SubsystemA") (modifiers (abstract (span (offset 287) (line 21) (column 2) (len 8)))) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance abstract) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity (lower (expression (span (offset 344) (line 22) (column 27) (len 1)) (integer 0))) (upper (expression (span (offset 347) (line 22) (column 30) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r0)))) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-def (name "SubsystemB") (modifiers (abstract (span (offset 357) (line 25) (column 2) (len 8)))) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance abstract) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 414) (line 26) (column 27) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r1)))) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "anyVehicleConfig") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance variation) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "subsystemA") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (variant-usage (target none) (usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "subsystem1") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 557) (line 33) (column 20) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r4)))) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 580) (line 34) (column 20) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r5)))) (references none) (crosses none) (intersects none) (value none) (body semicolon))))) (body absent)) (variant-usage (target none) (usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "subsystem2") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r6)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 650) (line 37) (column 20) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r7)))) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 673) (line 38) (column 20) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r8)))) (references none) (crosses none) (intersects none) (value none) (body semicolon))))) (body absent)))) (part-usage (then false) (prefix (direction none) (derived false) (variance variation) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "subsystemB") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r9)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (variant-usage (target none) (usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "subsystem3") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r10)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 791) (line 44) (column 20) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r11)))) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 814) (line 45) (column 20) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r12)))) (references none) (crosses none) (intersects none) (value none) (body semicolon))))) (body absent)) (variant-usage (target none) (usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "subsystem4") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r13)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 884) (line 48) (column 20) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r14)))) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity (lower none) (upper (expression (span (offset 907) (line 49) (column 20) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r15)))) (references none) (crosses none) (intersects none) (value none) (body semicolon))))) (body absent)))) (connect) (assert-constraint (visibility none) (negated false) (target none) (declaration none) (short-name none) (type none) (body brace (expression (span (offset 1016) (line 56) (column 4) (len 79)) (binary (operator "==") (left (expression (span (offset 1016) (line 56) (column 4) (len 53)) (binary (operator "!=") (left (expression (span (offset 1016) (line 56) (column 4) (len 10)) (ref r16))) (right (expression (span (offset 1030) (line 56) (column 18) (len 39)) (binary (operator "|") (left (expression (span (offset 1030) (line 56) (column 18) (len 22)) (ref r17))) (right (expression (span (offset 1059) (line 57) (column 4) (len 10)) (ref r18))))))))) (right (expression (span (offset 1073) (line 57) (column 18) (len 22)) (ref r19))))))))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "vehicleConfigA") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (clause (relationship (kind subsets) (implied false) (targets (ref r20))) (value none))) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r21)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1177) (line 63) (column 25) (len 22)) (ref r22))))) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r23)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1225) (line 64) (column 25) (len 22)) (ref r24))))) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r25)))) (references none) (crosses none) (intersects none) (value none) (body brace (perform (target (action (name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r26)))) (references none) (crosses none) (intersects none))) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1302) (line 66) (column 33) (len 3)) (ref r27))))) (body semicolon)))))))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "VehicleConfigB") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (clause (relationship (kind subsets) (implied false) (targets (ref r28))) (value none))) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r29)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1388) (line 72) (column 25) (len 22)) (ref r30))))) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r31)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1436) (line 73) (column 25) (len 22)) (ref r32))))) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r33)))) (references none) (crosses none) (intersects none) (value none) (body brace (perform (target (action (name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r34)))) (references none) (crosses none) (intersects none))) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1513) (line 75) (column 33) (len 3)) (ref r35))))) (body semicolon)))))))))))
)
~~~

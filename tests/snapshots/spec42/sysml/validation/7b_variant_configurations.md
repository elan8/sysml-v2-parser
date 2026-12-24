# META
~~~sexpr
(snapshot (type semantic) (description "SysML Validation (07-Variant Configuration): 7b-Variant Configurations"))
~~~
# SOURCE
~~~sysml
package '7b-Variant Configurations' {
	private import RequirementsModel::*;
	private import DesignModel::*;
	private import VariantDefinitions::*;
	private import ControlFunctions::forAll;
	
	package RequirementsModel {
		requirement def EnginePerformanceRequirement;
		requirement highPerformanceRequirement : EnginePerformanceRequirement;
		requirement normalPerformanceRequirement : EnginePerformanceRequirement;
	}
	
	package DesignModel {
		part def Vehicle;
		part def Engine;
		part def Transmission;
		part def Clutch;
		part def Driveshaft;
		part def RearAxleAssembly;
		part def Wheel;
		
		port def FuelCmdPort;
		port def ClutchPort;
		port def ShaftPort_b;
		port def ShaftPort_c;
		port def ShaftPort_d;
		port def VehicleToRoadPort;
		port def WheelToRoadPort;
		
		part vehicle : Vehicle {
			port fuelCmdPort;
			
			bind fuelCmdPort = engine.fuelCmdPort;
			
			part engine : Engine[1] {
				port fuelCmdPort : FuelCmdPort;
			}
			
			part transmission : Transmission[1] {
				part clutch: Clutch[1] {
					port clutchPort : ClutchPort;
				}
			}
			
			part driveshaft : Driveshaft[1] {
				port shaftPort_b : ShaftPort_b;
				port shaftPort_c : ShaftPort_c;
			}
			
			part rearAxleAssembly : RearAxleAssembly {
				part rearWheels : Wheel[2] {
					port wheelToRoadPort : WheelToRoadPort;
				}
			}
			
			port vehicleToRoadPort : VehicleToRoadPort {
				port wheelToRoadPort : WheelToRoadPort[2];
			}
		}
	}
	
	package VariantDefinitions {
		part def '4CylEngine' :> Engine;
		part def '6CylEngine' :> Engine;
		
		part def ManualTransmission :> Transmission;
		part def AutomaticTransmission :> Transmission;
		
		part def ManualClutch :> Clutch;
		part def AutomaticClutch :> Clutch;
		
		port def ManualClutchPort :> ClutchPort;
		port def AutomaticClutchPort :> ClutchPort;
		
		part def NarrowRimWheel :> Wheel;
		part def WideRimWheel :> Wheel;		
	}
	
	package VariabilityModel {
		part anyVehicleConfig :> vehicle {
			
			variation requirement engineRqtChoice : EnginePerformanceRequirement {
				variant highPerformanceRequirement;
				variant normalPerformanceRequirement;
			}
			
			variation part engineChoice :>> engine {
				variant part '4cylEngine' : '4CylEngine';
				variant part '6cylEngine' : '6CylEngine';
			}
			
			satisfy engineRqtChoice by engineChoice;
			
			assert constraint 'engine choice constraint' {
				if engineRqtChoice == engineRqtChoice::highPerformanceRequirement? 
					engineChoice == engineChoice::'6cylEngine' 
				else
					engineChoice == engineChoice::'4cylEngine'
			}
			
			variation part transmissionChoice :>> transmission {
				variant part manualTransmission : ManualTransmission {
					part :>> clutch : ManualClutch {
						port :>> clutchPort : ManualClutchPort;
					}
				}
				variant part automaticTransmission : AutomaticTransmission {
					part :>> clutch : AutomaticClutch {
						port :>> clutchPort : AutomaticClutchPort;
					}
				}
			}
			
			assert constraint 'engine-transmission selection constraint' {
				(engineChoice == engineChoice::'4cylEngine' and transmissionChoice == transmissionChoice::manualTransmission) xor
				(engineChoice == engineChoice::'6cylEngine' and transmissionChoice == transmissionChoice::automaticTransmission)
			}
			
			part :>> rearAxleAssembly {
				variation part rearWheelChoice :>> rearWheels {
					variant part narrowRimWheel : NarrowRimWheel;
					variant part wideRimWheel : WideRimWheel;
				}
			
    			assert constraint 'engine-wheel selection constraint' {
    				(engineChoice == engineChoice::'4cylEngine' and 
    					rearWheelChoice->forAll {in ref w; w == rearWheelChoice::narrowRimWheel}) xor
    				(engineChoice == engineChoice::'6cylEngine' and 
    					rearWheelChoice->forAll {in ref w; w == rearWheelChoice::wideRimWheel})
    			}
            }
			
		}
		
		variation part vehicleChoice :> anyVehicleConfig {
			variant part vehicle_c1;
			variant part vehicle_c2;
		}	
	}
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "7b_variant_configurations.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package '7b-Variant Configurations' {
    private import RequirementsModel::*;
    private import DesignModel::*;
    private import VariantDefinitions::*;
    private import ControlFunctions::forAll;
    package RequirementsModel {
        requirement def EnginePerformanceRequirement;
        requirement highPerformanceRequirement : EnginePerformanceRequirement;
        requirement normalPerformanceRequirement : EnginePerformanceRequirement;
    }
    package DesignModel {
        part def Vehicle;
        part def Engine;
        part def Transmission;
        part def Clutch;
        part def Driveshaft;
        part def RearAxleAssembly;
        part def Wheel;
        port def FuelCmdPort;
        port def ClutchPort;
        port def ShaftPort_b;
        port def ShaftPort_c;
        port def ShaftPort_d;
        port def VehicleToRoadPort;
        port def WheelToRoadPort;
        part vehicle : Vehicle {
            port fuelCmdPort;
            bind fuelCmdPort = engine.fuelCmdPort;
            part engine : Engine[1] {
                port fuelCmdPort : FuelCmdPort;
            }
            part transmission : Transmission[1] {
                part clutch : Clutch[1] {
                    port clutchPort : ClutchPort;
                }
            }
            part driveshaft : Driveshaft[1] {
                port shaftPort_b : ShaftPort_b;
                port shaftPort_c : ShaftPort_c;
            }
            part rearAxleAssembly : RearAxleAssembly {
                part rearWheels : Wheel[2] {
                    port wheelToRoadPort : WheelToRoadPort;
                }
            }
            port vehicleToRoadPort : VehicleToRoadPort {
                port wheelToRoadPort : WheelToRoadPort[2];
            }
        }
    }
    package VariantDefinitions {
        part def '4CylEngine' :> Engine;
        part def '6CylEngine' :> Engine;
        part def ManualTransmission :> Transmission;
        part def AutomaticTransmission :> Transmission;
        part def ManualClutch :> Clutch;
        part def AutomaticClutch :> Clutch;
        port def ManualClutchPort :> ClutchPort;
        port def AutomaticClutchPort :> ClutchPort;
        part def NarrowRimWheel :> Wheel;
        part def WideRimWheel :> Wheel;
    }
    package VariabilityModel {
        part anyVehicleConfig :> vehicle {
            variation requirement engineRqtChoice : EnginePerformanceRequirement {
                variant highPerformanceRequirement;
                variant normalPerformanceRequirement;
            }
            variation part engineChoice :>> engine {
                variant part '4cylEngine' : '4CylEngine';
                variant part '6cylEngine' : '6CylEngine';
            }
            satisfy engineRqtChoice by engineChoice;
            assert constraint 'engine choice constraint' {
                if engineRqtChoice == engineRqtChoice::highPerformanceRequirement ? engineChoice == engineChoice::'6cylEngine' else engineChoice == engineChoice::'4cylEngine'
            }
            variation part transmissionChoice :>> transmission {
                variant part manualTransmission : ManualTransmission {
                    part :>> clutch : ManualClutch {
                        port :>> clutchPort : ManualClutchPort;
                    }
                }
                variant part automaticTransmission : AutomaticTransmission {
                    part :>> clutch : AutomaticClutch {
                        port :>> clutchPort : AutomaticClutchPort;
                    }
                }
            }
            assert constraint 'engine-transmission selection constraint' {
                (engineChoice == engineChoice::'4cylEngine' && transmissionChoice == transmissionChoice::manualTransmission) xor (engineChoice == engineChoice::'6cylEngine' && transmissionChoice == transmissionChoice::automaticTransmission)
            }
            part :>> rearAxleAssembly {
                variation part rearWheelChoice :>> rearWheels {
                    variant part narrowRimWheel : NarrowRimWheel;
                    variant part wideRimWheel : WideRimWheel;
                }
                assert constraint 'engine-wheel selection constraint' {
                    (engineChoice == engineChoice::'4cylEngine' && rearWheelChoice->forAll { in ref w; w == rearWheelChoice::narrowRimWheel }) xor (engineChoice == engineChoice::'6cylEngine' && rearWheelChoice->forAll { in ref w; w == rearWheelChoice::wideRimWheel })
                }
            }
        }
        variation part vehicleChoice :> anyVehicleConfig {
            variant part vehicle_c1;
            variant part vehicle_c2;
        }
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 54) (line 2) (column 17) (len 17)) (segments (segment 0 (token "RequirementsModel") (name "RequirementsModel") (separator none) (span (offset 54) (line 2) (column 17) (len 17)))))
    (reference r1 (scope relative) (span (offset 92) (line 3) (column 17) (len 11)) (segments (segment 0 (token "DesignModel") (name "DesignModel") (separator none) (span (offset 92) (line 3) (column 17) (len 11)))))
    (reference r2 (scope relative) (span (offset 124) (line 4) (column 17) (len 18)) (segments (segment 0 (token "VariantDefinitions") (name "VariantDefinitions") (separator none) (span (offset 124) (line 4) (column 17) (len 18)))))
    (reference r3 (scope relative) (span (offset 163) (line 5) (column 17) (len 24)) (segments (segment 0 (token "ControlFunctions") (name "ControlFunctions") (separator none) (span (offset 163) (line 5) (column 17) (len 16))) (segment 1 (token "forAll") (name "forAll") (separator colon-colon) (span (offset 181) (line 5) (column 35) (len 6)))))
    (reference r4 (scope relative) (span (offset 311) (line 9) (column 44) (len 28)) (segments (segment 0 (token "EnginePerformanceRequirement") (name "EnginePerformanceRequirement") (separator none) (span (offset 311) (line 9) (column 44) (len 28)))))
    (reference r5 (scope relative) (span (offset 386) (line 10) (column 46) (len 28)) (segments (segment 0 (token "EnginePerformanceRequirement") (name "EnginePerformanceRequirement") (separator none) (span (offset 386) (line 10) (column 46) (len 28)))))
    (reference r6 (scope relative) (span (offset 797) (line 30) (column 18) (len 7)) (segments (segment 0 (token "Vehicle") (name "Vehicle") (separator none) (span (offset 797) (line 30) (column 18) (len 7)))))
    (reference r7 (scope relative) (span (offset 895) (line 35) (column 18) (len 6)) (segments (segment 0 (token "Engine") (name "Engine") (separator none) (span (offset 895) (line 35) (column 18) (len 6)))))
    (reference r8 (scope relative) (span (offset 930) (line 36) (column 24) (len 11)) (segments (segment 0 (token "FuelCmdPort") (name "FuelCmdPort") (separator none) (span (offset 930) (line 36) (column 24) (len 11)))))
    (reference r9 (scope relative) (span (offset 975) (line 39) (column 24) (len 12)) (segments (segment 0 (token "Transmission") (name "Transmission") (separator none) (span (offset 975) (line 39) (column 24) (len 12)))))
    (reference r10 (scope relative) (span (offset 1010) (line 40) (column 18) (len 6)) (segments (segment 0 (token "Clutch") (name "Clutch") (separator none) (span (offset 1010) (line 40) (column 18) (len 6)))))
    (reference r11 (scope relative) (span (offset 1045) (line 41) (column 24) (len 10)) (segments (segment 0 (token "ClutchPort") (name "ClutchPort") (separator none) (span (offset 1045) (line 41) (column 24) (len 10)))))
    (reference r12 (scope relative) (span (offset 1093) (line 45) (column 22) (len 10)) (segments (segment 0 (token "Driveshaft") (name "Driveshaft") (separator none) (span (offset 1093) (line 45) (column 22) (len 10)))))
    (reference r13 (scope relative) (span (offset 1132) (line 46) (column 24) (len 11)) (segments (segment 0 (token "ShaftPort_b") (name "ShaftPort_b") (separator none) (span (offset 1132) (line 46) (column 24) (len 11)))))
    (reference r14 (scope relative) (span (offset 1168) (line 47) (column 24) (len 11)) (segments (segment 0 (token "ShaftPort_c") (name "ShaftPort_c") (separator none) (span (offset 1168) (line 47) (column 24) (len 11)))))
    (reference r15 (scope relative) (span (offset 1217) (line 50) (column 28) (len 16)) (segments (segment 0 (token "RearAxleAssembly") (name "RearAxleAssembly") (separator none) (span (offset 1217) (line 50) (column 28) (len 16)))))
    (reference r16 (scope relative) (span (offset 1258) (line 51) (column 23) (len 5)) (segments (segment 0 (token "Wheel") (name "Wheel") (separator none) (span (offset 1258) (line 51) (column 23) (len 5)))))
    (reference r17 (scope relative) (span (offset 1297) (line 52) (column 29) (len 15)) (segments (segment 0 (token "WheelToRoadPort") (name "WheelToRoadPort") (separator none) (span (offset 1297) (line 52) (column 29) (len 15)))))
    (reference r18 (scope relative) (span (offset 1357) (line 56) (column 29) (len 17)) (segments (segment 0 (token "VehicleToRoadPort") (name "VehicleToRoadPort") (separator none) (span (offset 1357) (line 56) (column 29) (len 17)))))
    (reference r19 (scope relative) (span (offset 1404) (line 57) (column 28) (len 15)) (segments (segment 0 (token "WheelToRoadPort") (name "WheelToRoadPort") (separator none) (span (offset 1404) (line 57) (column 28) (len 15)))))
    (reference r20 (scope relative) (span (offset 1748) (line 72) (column 32) (len 10)) (segments (segment 0 (token "ClutchPort") (name "ClutchPort") (separator none) (span (offset 1748) (line 72) (column 32) (len 10)))))
    (reference r21 (scope relative) (span (offset 1794) (line 73) (column 35) (len 10)) (segments (segment 0 (token "ClutchPort") (name "ClutchPort") (separator none) (span (offset 1794) (line 73) (column 35) (len 10)))))
    (reference r22 (scope relative) (span (offset 1941) (line 80) (column 28) (len 7)) (segments (segment 0 (token "vehicle") (name "vehicle") (separator none) (span (offset 1941) (line 80) (column 28) (len 7)))))
    (reference r23 (scope relative) (span (offset 1998) (line 82) (column 44) (len 28)) (segments (segment 0 (token "EnginePerformanceRequirement") (name "EnginePerformanceRequirement") (separator none) (span (offset 1998) (line 82) (column 44) (len 28)))))
    (reference r24 (scope relative) (span (offset 2041) (line 83) (column 13) (len 26)) (segments (segment 0 (token "highPerformanceRequirement") (name "highPerformanceRequirement") (separator none) (span (offset 2041) (line 83) (column 13) (len 26)))))
    (reference r25 (scope relative) (span (offset 2081) (line 84) (column 13) (len 28)) (segments (segment 0 (token "normalPerformanceRequirement") (name "normalPerformanceRequirement") (separator none) (span (offset 2081) (line 84) (column 13) (len 28)))))
    (reference r26 (scope relative) (span (offset 2155) (line 87) (column 36) (len 6)) (segments (segment 0 (token "engine") (name "engine") (separator none) (span (offset 2155) (line 87) (column 36) (len 6)))))
    (reference r27 (scope relative) (span (offset 2196) (line 88) (column 33) (len 12)) (segments (segment 0 (token "'4CylEngine'") (name "4CylEngine") (separator none) (span (offset 2196) (line 88) (column 33) (len 12)))))
    (reference r28 (scope relative) (span (offset 2242) (line 89) (column 33) (len 12)) (segments (segment 0 (token "'6CylEngine'") (name "6CylEngine") (separator none) (span (offset 2242) (line 89) (column 33) (len 12)))))
    (reference r29 (scope relative) (span (offset 2276) (line 92) (column 12) (len 15)) (segments (segment 0 (token "engineRqtChoice") (name "engineRqtChoice") (separator none) (span (offset 2276) (line 92) (column 12) (len 15)))))
    (reference r30 (scope relative) (span (offset 2295) (line 92) (column 31) (len 12)) (segments (segment 0 (token "engineChoice") (name "engineChoice") (separator none) (span (offset 2295) (line 92) (column 31) (len 12)))))
    (reference r31 (scope relative) (span (offset 2370) (line 95) (column 8) (len 15)) (segments (segment 0 (token "engineRqtChoice") (name "engineRqtChoice") (separator none) (span (offset 2370) (line 95) (column 8) (len 15)))))
    (reference r32 (scope relative) (span (offset 2389) (line 95) (column 27) (len 43)) (segments (segment 0 (token "engineRqtChoice") (name "engineRqtChoice") (separator none) (span (offset 2389) (line 95) (column 27) (len 15))) (segment 1 (token "highPerformanceRequirement") (name "highPerformanceRequirement") (separator colon-colon) (span (offset 2406) (line 95) (column 44) (len 26)))))
    (reference r33 (scope relative) (span (offset 2440) (line 96) (column 6) (len 12)) (segments (segment 0 (token "engineChoice") (name "engineChoice") (separator none) (span (offset 2440) (line 96) (column 6) (len 12)))))
    (reference r34 (scope relative) (span (offset 2456) (line 96) (column 22) (len 26)) (segments (segment 0 (token "engineChoice") (name "engineChoice") (separator none) (span (offset 2456) (line 96) (column 22) (len 12))) (segment 1 (token "'6cylEngine'") (name "6cylEngine") (separator colon-colon) (span (offset 2470) (line 96) (column 36) (len 12)))))
    (reference r35 (scope relative) (span (offset 2498) (line 98) (column 6) (len 12)) (segments (segment 0 (token "engineChoice") (name "engineChoice") (separator none) (span (offset 2498) (line 98) (column 6) (len 12)))))
    (reference r36 (scope relative) (span (offset 2514) (line 98) (column 22) (len 26)) (segments (segment 0 (token "engineChoice") (name "engineChoice") (separator none) (span (offset 2514) (line 98) (column 22) (len 12))) (segment 1 (token "'4cylEngine'") (name "4cylEngine") (separator colon-colon) (span (offset 2528) (line 98) (column 36) (len 12)))))
    (reference r37 (scope relative) (span (offset 2591) (line 101) (column 42) (len 12)) (segments (segment 0 (token "transmission") (name "transmission") (separator none) (span (offset 2591) (line 101) (column 42) (len 12)))))
    (reference r38 (scope relative) (span (offset 2644) (line 102) (column 39) (len 18)) (segments (segment 0 (token "ManualTransmission") (name "ManualTransmission") (separator none) (span (offset 2644) (line 102) (column 39) (len 18)))))
    (reference r39 (scope relative) (span (offset 2688) (line 103) (column 24) (len 12)) (segments (segment 0 (token "ManualClutch") (name "ManualClutch") (separator none) (span (offset 2688) (line 103) (column 24) (len 12)))))
    (reference r40 (scope relative) (span (offset 2679) (line 103) (column 15) (len 6)) (segments (segment 0 (token "clutch") (name "clutch") (separator none) (span (offset 2679) (line 103) (column 15) (len 6)))))
    (reference r41 (scope relative) (span (offset 2731) (line 104) (column 29) (len 16)) (segments (segment 0 (token "ManualClutchPort") (name "ManualClutchPort") (separator none) (span (offset 2731) (line 104) (column 29) (len 16)))))
    (reference r42 (scope relative) (span (offset 2718) (line 104) (column 16) (len 10)) (segments (segment 0 (token "clutchPort") (name "clutchPort") (separator none) (span (offset 2718) (line 104) (column 16) (len 10)))))
    (reference r43 (scope relative) (span (offset 2803) (line 107) (column 42) (len 21)) (segments (segment 0 (token "AutomaticTransmission") (name "AutomaticTransmission") (separator none) (span (offset 2803) (line 107) (column 42) (len 21)))))
    (reference r44 (scope relative) (span (offset 2850) (line 108) (column 24) (len 15)) (segments (segment 0 (token "AutomaticClutch") (name "AutomaticClutch") (separator none) (span (offset 2850) (line 108) (column 24) (len 15)))))
    (reference r45 (scope relative) (span (offset 2841) (line 108) (column 15) (len 6)) (segments (segment 0 (token "clutch") (name "clutch") (separator none) (span (offset 2841) (line 108) (column 15) (len 6)))))
    (reference r46 (scope relative) (span (offset 2896) (line 109) (column 29) (len 19)) (segments (segment 0 (token "AutomaticClutchPort") (name "AutomaticClutchPort") (separator none) (span (offset 2896) (line 109) (column 29) (len 19)))))
    (reference r47 (scope relative) (span (offset 2883) (line 109) (column 16) (len 10)) (segments (segment 0 (token "clutchPort") (name "clutchPort") (separator none) (span (offset 2883) (line 109) (column 16) (len 10)))))
    (reference r48 (scope relative) (span (offset 3010) (line 115) (column 6) (len 12)) (segments (segment 0 (token "engineChoice") (name "engineChoice") (separator none) (span (offset 3010) (line 115) (column 6) (len 12)))))
    (reference r49 (scope relative) (span (offset 3026) (line 115) (column 22) (len 26)) (segments (segment 0 (token "engineChoice") (name "engineChoice") (separator none) (span (offset 3026) (line 115) (column 22) (len 12))) (segment 1 (token "'4cylEngine'") (name "4cylEngine") (separator colon-colon) (span (offset 3040) (line 115) (column 36) (len 12)))))
    (reference r50 (scope relative) (span (offset 3057) (line 115) (column 53) (len 18)) (segments (segment 0 (token "transmissionChoice") (name "transmissionChoice") (separator none) (span (offset 3057) (line 115) (column 53) (len 18)))))
    (reference r51 (scope relative) (span (offset 3079) (line 115) (column 75) (len 38)) (segments (segment 0 (token "transmissionChoice") (name "transmissionChoice") (separator none) (span (offset 3079) (line 115) (column 75) (len 18))) (segment 1 (token "manualTransmission") (name "manualTransmission") (separator colon-colon) (span (offset 3099) (line 115) (column 95) (len 18)))))
    (reference r52 (scope relative) (span (offset 3128) (line 116) (column 6) (len 12)) (segments (segment 0 (token "engineChoice") (name "engineChoice") (separator none) (span (offset 3128) (line 116) (column 6) (len 12)))))
    (reference r53 (scope relative) (span (offset 3144) (line 116) (column 22) (len 26)) (segments (segment 0 (token "engineChoice") (name "engineChoice") (separator none) (span (offset 3144) (line 116) (column 22) (len 12))) (segment 1 (token "'6cylEngine'") (name "6cylEngine") (separator colon-colon) (span (offset 3158) (line 116) (column 36) (len 12)))))
    (reference r54 (scope relative) (span (offset 3175) (line 116) (column 53) (len 18)) (segments (segment 0 (token "transmissionChoice") (name "transmissionChoice") (separator none) (span (offset 3175) (line 116) (column 53) (len 18)))))
    (reference r55 (scope relative) (span (offset 3197) (line 116) (column 75) (len 41)) (segments (segment 0 (token "transmissionChoice") (name "transmissionChoice") (separator none) (span (offset 3197) (line 116) (column 75) (len 18))) (segment 1 (token "automaticTransmission") (name "automaticTransmission") (separator colon-colon) (span (offset 3217) (line 116) (column 95) (len 21)))))
    (reference r56 (scope relative) (span (offset 3261) (line 119) (column 13) (len 16)) (segments (segment 0 (token "rearAxleAssembly") (name "rearAxleAssembly") (separator none) (span (offset 3261) (line 119) (column 13) (len 16)))))
    (reference r57 (scope relative) (span (offset 3319) (line 120) (column 40) (len 10)) (segments (segment 0 (token "rearWheels") (name "rearWheels") (separator none) (span (offset 3319) (line 120) (column 40) (len 10)))))
    (reference r58 (scope relative) (span (offset 3367) (line 121) (column 36) (len 14)) (segments (segment 0 (token "NarrowRimWheel") (name "NarrowRimWheel") (separator none) (span (offset 3367) (line 121) (column 36) (len 14)))))
    (reference r59 (scope relative) (span (offset 3416) (line 122) (column 34) (len 12)) (segments (segment 0 (token "WideRimWheel") (name "WideRimWheel") (separator none) (span (offset 3416) (line 122) (column 34) (len 12)))))
    (reference r60 (scope relative) (span (offset 3512) (line 126) (column 10) (len 12)) (segments (segment 0 (token "engineChoice") (name "engineChoice") (separator none) (span (offset 3512) (line 126) (column 10) (len 12)))))
    (reference r61 (scope relative) (span (offset 3528) (line 126) (column 26) (len 26)) (segments (segment 0 (token "engineChoice") (name "engineChoice") (separator none) (span (offset 3528) (line 126) (column 26) (len 12))) (segment 1 (token "'4cylEngine'") (name "4cylEngine") (separator colon-colon) (span (offset 3542) (line 126) (column 40) (len 12)))))
    (reference r62 (scope relative) (span (offset 3569) (line 127) (column 10) (len 15)) (segments (segment 0 (token "rearWheelChoice") (name "rearWheelChoice") (separator none) (span (offset 3569) (line 127) (column 10) (len 15)))))
    (reference r63 (scope relative) (span (offset 3604) (line 127) (column 45) (len 1)) (segments (segment 0 (token "w") (name "w") (separator none) (span (offset 3604) (line 127) (column 45) (len 1)))))
    (reference r64 (scope relative) (span (offset 3609) (line 127) (column 50) (len 31)) (segments (segment 0 (token "rearWheelChoice") (name "rearWheelChoice") (separator none) (span (offset 3609) (line 127) (column 50) (len 15))) (segment 1 (token "narrowRimWheel") (name "narrowRimWheel") (separator colon-colon) (span (offset 3626) (line 127) (column 67) (len 14)))))
    (reference r65 (scope relative) (span (offset 3656) (line 128) (column 10) (len 12)) (segments (segment 0 (token "engineChoice") (name "engineChoice") (separator none) (span (offset 3656) (line 128) (column 10) (len 12)))))
    (reference r66 (scope relative) (span (offset 3672) (line 128) (column 26) (len 26)) (segments (segment 0 (token "engineChoice") (name "engineChoice") (separator none) (span (offset 3672) (line 128) (column 26) (len 12))) (segment 1 (token "'6cylEngine'") (name "6cylEngine") (separator colon-colon) (span (offset 3686) (line 128) (column 40) (len 12)))))
    (reference r67 (scope relative) (span (offset 3713) (line 129) (column 10) (len 15)) (segments (segment 0 (token "rearWheelChoice") (name "rearWheelChoice") (separator none) (span (offset 3713) (line 129) (column 10) (len 15)))))
    (reference r68 (scope relative) (span (offset 3748) (line 129) (column 45) (len 1)) (segments (segment 0 (token "w") (name "w") (separator none) (span (offset 3748) (line 129) (column 45) (len 1)))))
    (reference r69 (scope relative) (span (offset 3753) (line 129) (column 50) (len 29)) (segments (segment 0 (token "rearWheelChoice") (name "rearWheelChoice") (separator none) (span (offset 3753) (line 129) (column 50) (len 15))) (segment 1 (token "wideRimWheel") (name "wideRimWheel") (separator colon-colon) (span (offset 3770) (line 129) (column 67) (len 12)))))
    (reference r70 (scope relative) (span (offset 3853) (line 135) (column 35) (len 16)) (segments (segment 0 (token "anyVehicleConfig") (name "anyVehicleConfig") (separator none) (span (offset 3853) (line 135) (column 35) (len 16)))))
  )
  (root (package (visibility none) (name "7b-Variant Configurations") (body brace (import (visibility private) (target (span (span (offset 54) (line 2) (column 17) (len 20))) (all none) (ref r0) (shape (namespace (wildcard-suffix (span (span (offset 71) (line 2) (column 34) (len 3))) (separator (span (offset 71) (line 2) (column 34) (len 2))) (marker (span (offset 73) (line 2) (column 36) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 92) (line 3) (column 17) (len 14))) (all none) (ref r1) (shape (namespace (wildcard-suffix (span (span (offset 103) (line 3) (column 28) (len 3))) (separator (span (offset 103) (line 3) (column 28) (len 2))) (marker (span (offset 105) (line 3) (column 30) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 124) (line 4) (column 17) (len 21))) (all none) (ref r2) (shape (namespace (wildcard-suffix (span (span (offset 142) (line 4) (column 35) (len 3))) (separator (span (offset 142) (line 4) (column 35) (len 2))) (marker (span (offset 144) (line 4) (column 37) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 163) (line 5) (column 17) (len 24))) (all none) (ref r3) (shape (membership (recursive-suffix none)))) (body semicolon)) (package (visibility none) (name "RequirementsModel") (body brace (requirement-def (name "EnginePerformanceRequirement") (modifiers) (body semicolon)) (requirement-usage (name "highPerformanceRequirement") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (abstract false) (variation false) none (subsets none) (redefines none) (references none) (body semicolon)) (requirement-usage (name "normalPerformanceRequirement") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r5)))) (abstract false) (variation false) none (subsets none) (redefines none) (references none) (body semicolon)))) (package (visibility none) (name "DesignModel") (body brace (part-def (name "Vehicle") (modifiers) (body semicolon)) (part-def (name "Engine") (modifiers) (body semicolon)) (part-def (name "Transmission") (modifiers) (body semicolon)) (part-def (name "Clutch") (modifiers) (body semicolon)) (part-def (name "Driveshaft") (modifiers) (body semicolon)) (part-def (name "RearAxleAssembly") (modifiers) (body semicolon)) (part-def (name "Wheel") (modifiers) (body semicolon)) (port-def (name "FuelCmdPort") (modifiers) (specializes none) (body semicolon)) (port-def (name "ClutchPort") (modifiers) (specializes none) (body semicolon)) (port-def (name "ShaftPort_b") (modifiers) (specializes none) (body semicolon)) (port-def (name "ShaftPort_c") (modifiers) (specializes none) (body semicolon)) (port-def (name "ShaftPort_d") (modifiers) (specializes none) (body semicolon)) (port-def (name "VehicleToRoadPort") (modifiers) (specializes none) (body semicolon)) (port-def (name "WheelToRoadPort") (modifiers) (specializes none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "vehicle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r6)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "fuelCmdPort") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (bind) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "engine") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r7)))) (multiplicity (lower none) (upper (expression (span (offset 902) (line 35) (column 25) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "fuelCmdPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r8)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "transmission") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r9)))) (multiplicity (lower none) (upper (expression (span (offset 988) (line 39) (column 37) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "clutch") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r10)))) (multiplicity (lower none) (upper (expression (span (offset 1017) (line 40) (column 25) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "clutchPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r11)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "driveshaft") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r12)))) (multiplicity (lower none) (upper (expression (span (offset 1104) (line 45) (column 33) (len 1)) (integer 1)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "shaftPort_b") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r13)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "shaftPort_c") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r14)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "rearAxleAssembly") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r15)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "rearWheels") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r16)))) (multiplicity (lower none) (upper (expression (span (offset 1264) (line 51) (column 29) (len 1)) (integer 2)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "wheelToRoadPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r17)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "vehicleToRoadPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r18)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "wheelToRoadPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r19)))) (multiplicity (lower none) (upper (expression (span (offset 1420) (line 57) (column 44) (len 1)) (integer 2)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))))) (package (visibility none) (name "VariantDefinitions") (body brace (part-def (name "4CylEngine") (modifiers) (body semicolon)) (part-def (name "6CylEngine") (modifiers) (body semicolon)) (part-def (name "ManualTransmission") (modifiers) (body semicolon)) (part-def (name "AutomaticTransmission") (modifiers) (body semicolon)) (part-def (name "ManualClutch") (modifiers) (body semicolon)) (part-def (name "AutomaticClutch") (modifiers) (body semicolon)) (port-def (name "ManualClutchPort") (modifiers) (specializes (typing (kind subclassification) (conjugated false) (implied false) (targets (ref r20)))) (body semicolon)) (port-def (name "AutomaticClutchPort") (modifiers) (specializes (typing (kind subclassification) (conjugated false) (implied false) (targets (ref r21)))) (body semicolon)) (part-def (name "NarrowRimWheel") (modifiers) (body semicolon)) (part-def (name "WideRimWheel") (modifiers) (body semicolon)))) (package (visibility none) (name "VariabilityModel") (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "anyVehicleConfig") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (clause (relationship (kind subsets) (implied false) (targets (ref r22))) (value none))) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (requirement-usage (name "engineRqtChoice") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r23)))) (abstract false) (variation true) none (subsets none) (redefines none) (references none) (body brace (variant-usage (target (ref r24)) (usage none) (body absent)) (variant-usage (target (ref r25)) (usage none) (body absent)))) (part-usage (then false) (prefix (direction none) (derived false) (variance variation) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "engineChoice") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r26)))) (references none) (crosses none) (intersects none) (value none) (body brace (variant-usage (target none) (usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "4cylEngine") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r27)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon))) (body absent)) (variant-usage (target none) (usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "6cylEngine") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r28)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon))) (body absent)))) (satisfy (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (visibility none) (assert false) (negated false) (requirement (reference (ref r29))) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (references none) (redefines none) (crosses none) (value none) (by (ref r30)) (body semicolon)) (assert-constraint (visibility none) (negated false) (target none) (declaration "engine choice constraint") (short-name none) (type none) (body brace (expression (span (offset 2367) (line 95) (column 5) (len 173)) (conditional (test (expression (span (offset 2370) (line 95) (column 8) (len 62)) (binary (operator "==") (left (expression (span (offset 2370) (line 95) (column 8) (len 15)) (ref r31))) (right (expression (span (offset 2389) (line 95) (column 27) (len 43)) (ref r32)))))) (then (expression (span (offset 2440) (line 96) (column 6) (len 42)) (binary (operator "==") (left (expression (span (offset 2440) (line 96) (column 6) (len 12)) (ref r33))) (right (expression (span (offset 2456) (line 96) (column 22) (len 26)) (ref r34)))))) (else (expression (span (offset 2498) (line 98) (column 6) (len 42)) (binary (operator "==") (left (expression (span (offset 2498) (line 98) (column 6) (len 12)) (ref r35))) (right (expression (span (offset 2514) (line 98) (column 22) (len 26)) (ref r36)))))))))) (part-usage (then false) (prefix (direction none) (derived false) (variance variation) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "transmissionChoice") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r37)))) (references none) (crosses none) (intersects none) (value none) (body brace (variant-usage (target none) (usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "manualTransmission") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r38)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r39)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r40)))) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r41)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r42)))) (references none) (crosses none) (intersects none) (value none) (body semicolon))))))) (body absent)) (variant-usage (target none) (usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "automaticTransmission") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r43)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r44)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r45)))) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r46)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r47)))) (references none) (crosses none) (intersects none) (value none) (body semicolon))))))) (body absent)))) (assert-constraint (visibility none) (negated false) (target none) (declaration "engine-transmission selection constraint") (short-name none) (type none) (body brace (expression (span (offset 3009) (line 115) (column 5) (len 230)) (binary (operator "xor") (left (expression (span (offset 3009) (line 115) (column 5) (len 109)) (sequence (sequence-list (element first (expression (span (offset 3010) (line 115) (column 6) (len 107)) (binary (operator "&&") (left (expression (span (offset 3010) (line 115) (column 6) (len 42)) (binary (operator "==") (left (expression (span (offset 3010) (line 115) (column 6) (len 12)) (ref r48))) (right (expression (span (offset 3026) (line 115) (column 22) (len 26)) (ref r49)))))) (right (expression (span (offset 3057) (line 115) (column 53) (len 60)) (binary (operator "==") (left (expression (span (offset 3057) (line 115) (column 53) (len 18)) (ref r50))) (right (expression (span (offset 3079) (line 115) (column 75) (len 38)) (ref r51))))))))))))) (right (expression (span (offset 3127) (line 116) (column 5) (len 112)) (sequence (sequence-list (element first (expression (span (offset 3128) (line 116) (column 6) (len 110)) (binary (operator "&&") (left (expression (span (offset 3128) (line 116) (column 6) (len 42)) (binary (operator "==") (left (expression (span (offset 3128) (line 116) (column 6) (len 12)) (ref r52))) (right (expression (span (offset 3144) (line 116) (column 22) (len 26)) (ref r53)))))) (right (expression (span (offset 3175) (line 116) (column 53) (len 63)) (binary (operator "==") (left (expression (span (offset 3175) (line 116) (column 53) (len 18)) (ref r54))) (right (expression (span (offset 3197) (line 116) (column 75) (len 41)) (ref r55))))))))))))))))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r56)))) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance variation) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "rearWheelChoice") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r57)))) (references none) (crosses none) (intersects none) (value none) (body brace (variant-usage (target none) (usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "narrowRimWheel") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r58)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon))) (body absent)) (variant-usage (target none) (usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "wideRimWheel") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r59)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon))) (body absent)))) (assert-constraint (visibility none) (negated false) (target none) (declaration "engine-wheel selection constraint") (short-name none) (type none) (body brace (expression (span (offset 3511) (line 126) (column 9) (len 273)) (binary (operator "xor") (left (expression (span (offset 3511) (line 126) (column 9) (len 131)) (sequence (sequence-list (element first (expression (span (offset 3512) (line 126) (column 10) (len 129)) (binary (operator "&&") (left (expression (span (offset 3512) (line 126) (column 10) (len 42)) (binary (operator "==") (left (expression (span (offset 3512) (line 126) (column 10) (len 12)) (ref r60))) (right (expression (span (offset 3528) (line 126) (column 26) (len 26)) (ref r61)))))) (right (expression (span (offset 3569) (line 127) (column 10) (len 72)) (collection-op (operator "forAll") (base (expression (span (offset 3569) (line 127) (column 10) (len 15)) (ref r62))) (arguments) (brace-body (body (span (offset 3593) (line 127) (column 34) (len 48)) (open-brace (span (offset 3593) (line 127) (column 34) (len 1))) (parameters (parameter (span (offset 3594) (line 127) (column 35) (len 9)) (direction in (span (offset 3594) (line 127) (column 35) (len 2))) (reference-keyword (span (offset 3597) (line 127) (column 38) (len 3))) (declaration (name "w") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (terminator (semicolon (span (offset 3602) (line 127) (column 43) (len 1)))))) (result (expression (span (offset 3604) (line 127) (column 45) (len 36)) (binary (operator "==") (left (expression (span (offset 3604) (line 127) (column 45) (len 1)) (ref r63))) (right (expression (span (offset 3609) (line 127) (column 50) (len 31)) (ref r64)))))) (close-brace (span (offset 3640) (line 127) (column 81) (len 1))))))))))))))) (right (expression (span (offset 3655) (line 128) (column 9) (len 129)) (sequence (sequence-list (element first (expression (span (offset 3656) (line 128) (column 10) (len 127)) (binary (operator "&&") (left (expression (span (offset 3656) (line 128) (column 10) (len 42)) (binary (operator "==") (left (expression (span (offset 3656) (line 128) (column 10) (len 12)) (ref r65))) (right (expression (span (offset 3672) (line 128) (column 26) (len 26)) (ref r66)))))) (right (expression (span (offset 3713) (line 129) (column 10) (len 70)) (collection-op (operator "forAll") (base (expression (span (offset 3713) (line 129) (column 10) (len 15)) (ref r67))) (arguments) (brace-body (body (span (offset 3737) (line 129) (column 34) (len 46)) (open-brace (span (offset 3737) (line 129) (column 34) (len 1))) (parameters (parameter (span (offset 3738) (line 129) (column 35) (len 9)) (direction in (span (offset 3738) (line 129) (column 35) (len 2))) (reference-keyword (span (offset 3741) (line 129) (column 38) (len 3))) (declaration (name "w") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (terminator (semicolon (span (offset 3746) (line 129) (column 43) (len 1)))))) (result (expression (span (offset 3748) (line 129) (column 45) (len 34)) (binary (operator "==") (left (expression (span (offset 3748) (line 129) (column 45) (len 1)) (ref r68))) (right (expression (span (offset 3753) (line 129) (column 50) (len 29)) (ref r69)))))) (close-brace (span (offset 3782) (line 129) (column 79) (len 1))))))))))))))))))))))) (part-usage (then false) (prefix (direction none) (derived false) (variance variation) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "vehicleChoice") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (clause (relationship (kind subsets) (implied false) (targets (ref r70))) (value none))) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (variant-usage (target none) (usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "vehicle_c1") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon))) (body absent)) (variant-usage (target none) (usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "vehicle_c2") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon))) (body absent)))))))))
)
~~~

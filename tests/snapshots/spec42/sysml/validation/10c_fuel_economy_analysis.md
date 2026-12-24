# META
~~~sexpr
(snapshot (type semantic) (description "SysML Validation (10-Analysis and Trades): 10c-Fuel Economy Analysis"))
~~~
# SOURCE
~~~sysml
package '10c-Fuel Economy Analysis' {
	private import ScalarValues::*;
	private import Quantities::*;
	private import MeasurementReferences::*;
	private import ISQ::*;
	private import USCustomaryUnits::*;
	
	attribute distancePerVolume : ScalarQuantityValue = length / volume;	
	attribute gallon : MeasurementUnit = 231.0 * 'in'^3;
	
	package FuelEconomyRequirementsModel {
		
		requirement def FuelEconomyRequirement {
			attribute actualFuelEconomy :> distancePerVolume;
			attribute requiredFuelEconomy :> distancePerVolume;
			
			require constraint { actualFuelEconomy >= requiredFuelEconomy }
		}
		
		requirement cityFuelEconomyRequirement : FuelEconomyRequirement {
			:>> requiredFuelEconomy = 25 [mi/gallon];
		}
		
		requirement highwayFuelEconomyRequirement : FuelEconomyRequirement {
			:>> requiredFuelEconomy = 30 [mi/gallon];
		}
		
	}
		
	package VehicleDesignModel {
		
		part def Vehicle {
			attribute fuelEconomy_city :> distancePerVolume;
			attribute fuelEconomy_highway :> distancePerVolume;
			
			attribute cargoWeight : MassValue;
		}
		
		part def Engine;
		part def Transmission;
		
		part vehicle1_c1 : Vehicle {
			part engine : Engine;
			part transmission : Transmission {
				exhibit state transmissionState {
					entry; then '1stGear';
					state '1stGear';
					then '2ndGear';
					state '2ndGear';
					then '3rdGear';
					state '3rdGear';
					then '4thGear';
					state '4thGear';
				}
			}
		}
		
	}
	
	package FuelEconomyAnalysisModel {
		private import VehicleDesignModel::*;
		private import FuelEconomyRequirementsModel::*;
		
		attribute def ScenarioState {
			position : LengthValue;
			velocity : SpeedValue;
			acceleration : AccelerationValue;
			inclineAngle : AngularMeasureValue;
		}
		
		abstract calc def NominalScenario { 
			in t : TimeValue; 
			return : ScenarioState;
		}
		calc cityScenario : NominalScenario;
		calc highwayScenario : NominalScenario;
		
		analysis def FuelEconomyAnalysis {
			subject vehicle : Vehicle;
			in calc scenario : NominalScenario;
			in requirement fuelEconomyRequirement : FuelEconomyRequirement;
			return calculatedFuelEconomy : ScalarQuantityValue;
			
			objective fuelEconomyAnalysisObjective {
				doc /*
				     * The objective of this analysis is to determine whether the
				     * current vehicle design configuration can satisfy the fuel
				     * economy requirement.
				     */
				 
				 assume constraint {
				 	doc /* wheelDiameter == 33 inches
				 	     * drive train efficiency == 0.4
				 	     */
				 }
				 
				 require fuelEconomyRequirement {
				 	:>> actualFuelEconomy = calculatedFuelEconomy;
				 }
			}
			
			action dynamicsAnalysis {
				/*
				 * Solve for the required engine power as a function of time
				 * to support the nominal scenarios.
				 * 
				 * Note: Vehicle force = power/speed
				 * Note: EngineRPM * EngineGearRatio/WheelRPM = constant
				 */
			}
			
			action fuelConsumptionAnalysis {
				/*
				 * Solve the engine equations to determine how much fuel is
				 * consumed. The engine RPM is a function of the speed of the
				 * vehicle and the gear state.
				 */
			}
		}
		
		requirement vehicleFuelEconomyRequirementsGroup {
			subject vehicle : Vehicle;
			requirement vehicleFuelEconomyRequirement_city :> cityFuelEconomyRequirement {
				doc /* The vehicle shall provide a fuel economy that is greater than or equal to
				     * 25 miles per gallon for the nominal city driving scenarios.
				     */
				 
				:>> actualFuelEconomy = vehicle.fuelEconomy_city;
				
				assume constraint { vehicle.cargoWeight == 1000 [lb] }
			}

			requirement vehicleFuelEconomyRequirement_highway :> highwayFuelEconomyRequirement {
				doc /* The vehicle shall provide a fuel economy that is greater than or equal to
				     * 30 miles per gallon for the nominal highway driving scenarios.
				     */
				
				:>> actualFuelEconomy = vehicle.fuelEconomy_highway;
				
				assume constraint { vehicle.cargoWeight == 1000 [lb] }
			}

		}

		part analysisContext {
			
			analysis cityFuelEconomyAnalysis : FuelEconomyAnalysis {
				subject vehicle = vehicle1_c1;
				in calc scenario = cityScenario;
				in requirement fuelEconomyRequirement = cityFuelEconomyRequirement;
			} 
			
			analysis highwayFuelEconomyAnalysis : FuelEconomyAnalysis {
				subject vehicle = vehicle1_c1;
				in calc scenario = highwayScenario;
				in requirement fuelEconomyRequirement = highwayFuelEconomyRequirement;
			}
			
			part vehicle1_c1_analysized :> vehicle1_c1 {
				:>> fuelEconomy_city = cityFuelEconomyAnalysis.calculatedFuelEconomy;
				:>> fuelEconomy_highway = highwayFuelEconomyAnalysis.calculatedFuelEconomy;
			}		
			
			satisfy vehicleFuelEconomyRequirementsGroup by vehicle1_c1_analysized;
		}
		
	}
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "10c_fuel_economy_analysis.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package '10c-Fuel Economy Analysis' {
    private import ScalarValues::*;
    private import Quantities::*;
    private import MeasurementReferences::*;
    private import ISQ::*;
    private import USCustomaryUnits::*;
    attribute distancePerVolume : ScalarQuantityValue = length / volume;
    attribute gallon : MeasurementUnit = 231.0 * 'in' ^ 3;
    package FuelEconomyRequirementsModel {
        requirement def FuelEconomyRequirement {
            attribute actualFuelEconomy :> distancePerVolume;
            attribute requiredFuelEconomy :> distancePerVolume;
            require constraint {
                actualFuelEconomy >= requiredFuelEconomy
            }
        }
        requirement cityFuelEconomyRequirement : FuelEconomyRequirement {
            :>> requiredFuelEconomy = 25[mi / gallon];
        }
        requirement highwayFuelEconomyRequirement : FuelEconomyRequirement {
            :>> requiredFuelEconomy = 30[mi / gallon];
        }
    }
    package VehicleDesignModel {
        part def Vehicle {
            attribute fuelEconomy_city :> distancePerVolume;
            attribute fuelEconomy_highway :> distancePerVolume;
            attribute cargoWeight : MassValue;
        }
        part def Engine;
        part def Transmission;
        part vehicle1_c1 : Vehicle {
            part engine : Engine;
            part transmission : Transmission {
                state transmissionState {
                    entry;
                    then '1stGear';
                    state '1stGear';
                    then '2ndGear';
                    state '2ndGear';
                    then '3rdGear';
                    state '3rdGear';
                    then '4thGear';
                    state '4thGear';
                }
            }
        }
    }
    package FuelEconomyAnalysisModel {
        private import VehicleDesignModel::*;
        private import FuelEconomyRequirementsModel::*;
        attribute def ScenarioState {
            position : LengthValue;
            velocity : SpeedValue;
            acceleration : AccelerationValue;
            inclineAngle : AngularMeasureValue;
        }
        abstract calc def NominalScenario {
            in t : TimeValue;
            return : ScenarioState;
        }
        calc cityScenario : NominalScenario;
        calc highwayScenario : NominalScenario;
        analysis def FuelEconomyAnalysis {
            subject vehicle : Vehicle;
            in calc scenario : NominalScenario;
            in requirement fuelEconomyRequirement : FuelEconomyRequirement;
            return calculatedFuelEconomy : ScalarQuantityValue;
            objective fuelEconomyAnalysisObjective {
                doc
                /*
				     * The objective of this analysis is to determine whether the
				     * current vehicle design configuration can satisfy the fuel
				     * economy requirement.
				     */
                assume constraint {
                    doc
                    /* wheelDiameter == 33 inches
				 	     * drive train efficiency == 0.4
				 	     */
                }
                require fuelEconomyRequirement {
                    :>> actualFuelEconomy = calculatedFuelEconomy;
                }
            }
            action dynamicsAnalysis {
                /*
				 * Solve for the required engine power as a function of time
				 * to support the nominal scenarios.
				 * 
				 * Note: Vehicle force = power/speed
				 * Note: EngineRPM * EngineGearRatio/WheelRPM = constant
				 */
            }
            action fuelConsumptionAnalysis {
                /*
				 * Solve the engine equations to determine how much fuel is
				 * consumed. The engine RPM is a function of the speed of the
				 * vehicle and the gear state.
				 */
            }
        }
        requirement vehicleFuelEconomyRequirementsGroup {
            subject vehicle : Vehicle;
            requirement vehicleFuelEconomyRequirement_city :> cityFuelEconomyRequirement {
                doc
                /* The vehicle shall provide a fuel economy that is greater than or equal to
				     * 25 miles per gallon for the nominal city driving scenarios.
				     */
                :>> actualFuelEconomy = vehicle.fuelEconomy_city;
                assume constraint {
                    vehicle.cargoWeight == 1000[lb]
                }
            }
            requirement vehicleFuelEconomyRequirement_highway :> highwayFuelEconomyRequirement {
                doc
                /* The vehicle shall provide a fuel economy that is greater than or equal to
				     * 30 miles per gallon for the nominal highway driving scenarios.
				     */
                :>> actualFuelEconomy = vehicle.fuelEconomy_highway;
                assume constraint {
                    vehicle.cargoWeight == 1000[lb]
                }
            }
        }
        part analysisContext {
            analysis cityFuelEconomyAnalysis : FuelEconomyAnalysis {
                subject vehicle = vehicle1_c1;
                in calc scenario = cityScenario;
                in requirement fuelEconomyRequirement = cityFuelEconomyRequirement;
            }
            analysis highwayFuelEconomyAnalysis : FuelEconomyAnalysis {
                subject vehicle = vehicle1_c1;
                in calc scenario = highwayScenario;
                in requirement fuelEconomyRequirement = highwayFuelEconomyRequirement;
            }
            part vehicle1_c1_analysized :> vehicle1_c1 {
                attribute :>> fuelEconomy_city = cityFuelEconomyAnalysis.calculatedFuelEconomy;
                attribute :>> fuelEconomy_highway = highwayFuelEconomyAnalysis.calculatedFuelEconomy;
            }
            satisfy vehicleFuelEconomyRequirementsGroup by vehicle1_c1_analysized;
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
    (reference r1 (scope relative) (span (offset 87) (line 3) (column 17) (len 10)) (segments (segment 0 (token "Quantities") (name "Quantities") (separator none) (span (offset 87) (line 3) (column 17) (len 10)))))
    (reference r2 (scope relative) (span (offset 118) (line 4) (column 17) (len 21)) (segments (segment 0 (token "MeasurementReferences") (name "MeasurementReferences") (separator none) (span (offset 118) (line 4) (column 17) (len 21)))))
    (reference r3 (scope relative) (span (offset 160) (line 5) (column 17) (len 3)) (segments (segment 0 (token "ISQ") (name "ISQ") (separator none) (span (offset 160) (line 5) (column 17) (len 3)))))
    (reference r4 (scope relative) (span (offset 184) (line 6) (column 17) (len 16)) (segments (segment 0 (token "USCustomaryUnits") (name "USCustomaryUnits") (separator none) (span (offset 184) (line 6) (column 17) (len 16)))))
    (reference r5 (scope relative) (span (offset 556) (line 17) (column 25) (len 17)) (segments (segment 0 (token "actualFuelEconomy") (name "actualFuelEconomy") (separator none) (span (offset 556) (line 17) (column 25) (len 17)))))
    (reference r6 (scope relative) (span (offset 577) (line 17) (column 46) (len 19)) (segments (segment 0 (token "requiredFuelEconomy") (name "requiredFuelEconomy") (separator none) (span (offset 577) (line 17) (column 46) (len 19)))))
    (reference r7 (scope relative) (span (offset 649) (line 20) (column 44) (len 22)) (segments (segment 0 (token "FuelEconomyRequirement") (name "FuelEconomyRequirement") (separator none) (span (offset 649) (line 20) (column 44) (len 22)))))
    (reference r8 (scope relative) (span (offset 772) (line 24) (column 47) (len 22)) (segments (segment 0 (token "FuelEconomyRequirement") (name "FuelEconomyRequirement") (separator none) (span (offset 772) (line 24) (column 47) (len 22)))))
    (reference r9 (scope relative) (span (offset 942) (line 33) (column 34) (len 17)) (segments (segment 0 (token "distancePerVolume") (name "distancePerVolume") (separator none) (span (offset 942) (line 33) (column 34) (len 17)))))
    (reference r10 (scope relative) (span (offset 997) (line 34) (column 37) (len 17)) (segments (segment 0 (token "distancePerVolume") (name "distancePerVolume") (separator none) (span (offset 997) (line 34) (column 37) (len 17)))))
    (reference r11 (scope relative) (span (offset 1047) (line 36) (column 28) (len 9)) (segments (segment 0 (token "MassValue") (name "MassValue") (separator none) (span (offset 1047) (line 36) (column 28) (len 9)))))
    (reference r12 (scope relative) (span (offset 1133) (line 42) (column 22) (len 7)) (segments (segment 0 (token "Vehicle") (name "Vehicle") (separator none) (span (offset 1133) (line 42) (column 22) (len 7)))))
    (reference r13 (scope relative) (span (offset 1160) (line 43) (column 18) (len 6)) (segments (segment 0 (token "Engine") (name "Engine") (separator none) (span (offset 1160) (line 43) (column 18) (len 6)))))
    (reference r14 (scope relative) (span (offset 1191) (line 44) (column 24) (len 12)) (segments (segment 0 (token "Transmission") (name "Transmission") (separator none) (span (offset 1191) (line 44) (column 24) (len 12)))))
    (reference r15 (scope relative) (span (offset 1499) (line 61) (column 18) (len 18)) (segments (segment 0 (token "VehicleDesignModel") (name "VehicleDesignModel") (separator none) (span (offset 1499) (line 61) (column 18) (len 18)))))
    (reference r16 (scope relative) (span (offset 1539) (line 62) (column 18) (len 28)) (segments (segment 0 (token "FuelEconomyRequirementsModel") (name "FuelEconomyRequirementsModel") (separator none) (span (offset 1539) (line 62) (column 18) (len 28)))))
    (reference r17 (scope relative) (span (offset 1621) (line 65) (column 15) (len 11)) (segments (segment 0 (token "LengthValue") (name "LengthValue") (separator none) (span (offset 1621) (line 65) (column 15) (len 11)))))
    (reference r18 (scope relative) (span (offset 1648) (line 66) (column 15) (len 10)) (segments (segment 0 (token "SpeedValue") (name "SpeedValue") (separator none) (span (offset 1648) (line 66) (column 15) (len 10)))))
    (reference r19 (scope relative) (span (offset 1678) (line 67) (column 19) (len 17)) (segments (segment 0 (token "AccelerationValue") (name "AccelerationValue") (separator none) (span (offset 1678) (line 67) (column 19) (len 17)))))
    (reference r20 (scope relative) (span (offset 1715) (line 68) (column 19) (len 19)) (segments (segment 0 (token "AngularMeasureValue") (name "AngularMeasureValue") (separator none) (span (offset 1715) (line 68) (column 19) (len 19)))))
    (reference r21 (scope relative) (span (offset 1792) (line 72) (column 11) (len 9)) (segments (segment 0 (token "TimeValue") (name "TimeValue") (separator none) (span (offset 1792) (line 72) (column 11) (len 9)))))
    (reference r22 (scope relative) (span (offset 1857) (line 75) (column 23) (len 15)) (segments (segment 0 (token "NominalScenario") (name "NominalScenario") (separator none) (span (offset 1857) (line 75) (column 23) (len 15)))))
    (reference r23 (scope relative) (span (offset 1899) (line 76) (column 26) (len 15)) (segments (segment 0 (token "NominalScenario") (name "NominalScenario") (separator none) (span (offset 1899) (line 76) (column 26) (len 15)))))
    (reference r24 (scope relative) (span (offset 1977) (line 79) (column 22) (len 7)) (segments (segment 0 (token "Vehicle") (name "Vehicle") (separator none) (span (offset 1977) (line 79) (column 22) (len 7)))))
    (reference r25 (scope relative) (span (offset 2008) (line 80) (column 23) (len 15)) (segments (segment 0 (token "NominalScenario") (name "NominalScenario") (separator none) (span (offset 2008) (line 80) (column 23) (len 15)))))
    (reference r26 (scope relative) (span (offset 2068) (line 81) (column 44) (len 22)) (segments (segment 0 (token "FuelEconomyRequirement") (name "FuelEconomyRequirement") (separator none) (span (offset 2068) (line 81) (column 44) (len 22)))))
    (reference r27 (scope relative) (span (offset 2126) (line 82) (column 35) (len 19)) (segments (segment 0 (token "ScalarQuantityValue") (name "ScalarQuantityValue") (separator none) (span (offset 2126) (line 82) (column 35) (len 19)))))
    (reference r28 (scope relative) (span (offset 2543) (line 97) (column 14) (len 22)) (segments (segment 0 (token "fuelEconomyRequirement") (name "fuelEconomyRequirement") (separator none) (span (offset 2543) (line 97) (column 14) (len 22)))))
    (reference r29 (scope relative) (span (offset 2578) (line 98) (column 11) (len 17)) (segments (segment 0 (token "actualFuelEconomy") (name "actualFuelEconomy") (separator none) (span (offset 2578) (line 98) (column 11) (len 17)))))
    (reference r30 (scope relative) (span (offset 2598) (line 98) (column 31) (len 21)) (segments (segment 0 (token "calculatedFuelEconomy") (name "calculatedFuelEconomy") (separator none) (span (offset 2598) (line 98) (column 31) (len 21)))))
    (reference r31 (scope relative) (span (offset 3207) (line 122) (column 22) (len 7)) (segments (segment 0 (token "Vehicle") (name "Vehicle") (separator none) (span (offset 3207) (line 122) (column 22) (len 7)))))
    (reference r32 (scope relative) (span (offset 3269) (line 123) (column 54) (len 26)) (segments (segment 0 (token "cityFuelEconomyRequirement") (name "cityFuelEconomyRequirement") (separator none) (span (offset 3269) (line 123) (column 54) (len 26)))))
    (reference r33 (scope relative) (span (offset 3555) (line 130) (column 25) (len 7)) (segments (segment 0 (token "vehicle") (name "vehicle") (separator none) (span (offset 3555) (line 130) (column 25) (len 7)))))
    (reference r34 (scope relative) (span (offset 3563) (line 130) (column 33) (len 11)) (segments (segment 0 (token "cargoWeight") (name "cargoWeight") (separator none) (span (offset 3563) (line 130) (column 33) (len 11)))))
    (reference r35 (scope relative) (span (offset 3584) (line 130) (column 54) (len 2)) (segments (segment 0 (token "lb") (name "lb") (separator none) (span (offset 3584) (line 130) (column 54) (len 2)))))
    (reference r36 (scope relative) (span (offset 3652) (line 133) (column 57) (len 29)) (segments (segment 0 (token "highwayFuelEconomyRequirement") (name "highwayFuelEconomyRequirement") (separator none) (span (offset 3652) (line 133) (column 57) (len 29)))))
    (reference r37 (scope relative) (span (offset 3946) (line 140) (column 25) (len 7)) (segments (segment 0 (token "vehicle") (name "vehicle") (separator none) (span (offset 3946) (line 140) (column 25) (len 7)))))
    (reference r38 (scope relative) (span (offset 3954) (line 140) (column 33) (len 11)) (segments (segment 0 (token "cargoWeight") (name "cargoWeight") (separator none) (span (offset 3954) (line 140) (column 33) (len 11)))))
    (reference r39 (scope relative) (span (offset 3975) (line 140) (column 54) (len 2)) (segments (segment 0 (token "lb") (name "lb") (separator none) (span (offset 3975) (line 140) (column 54) (len 2)))))
    (reference r40 (scope relative) (span (offset 4059) (line 147) (column 39) (len 19)) (segments (segment 0 (token "FuelEconomyAnalysis") (name "FuelEconomyAnalysis") (separator none) (span (offset 4059) (line 147) (column 39) (len 19)))))
    (reference r41 (scope relative) (span (offset 4103) (line 148) (column 23) (len 11)) (segments (segment 0 (token "vehicle1_c1") (name "vehicle1_c1") (separator none) (span (offset 4103) (line 148) (column 23) (len 11)))))
    (reference r42 (scope relative) (span (offset 4139) (line 149) (column 24) (len 12)) (segments (segment 0 (token "cityScenario") (name "cityScenario") (separator none) (span (offset 4139) (line 149) (column 24) (len 12)))))
    (reference r43 (scope relative) (span (offset 4276) (line 153) (column 42) (len 19)) (segments (segment 0 (token "FuelEconomyAnalysis") (name "FuelEconomyAnalysis") (separator none) (span (offset 4276) (line 153) (column 42) (len 19)))))
    (reference r44 (scope relative) (span (offset 4320) (line 154) (column 23) (len 11)) (segments (segment 0 (token "vehicle1_c1") (name "vehicle1_c1") (separator none) (span (offset 4320) (line 154) (column 23) (len 11)))))
    (reference r45 (scope relative) (span (offset 4356) (line 155) (column 24) (len 15)) (segments (segment 0 (token "highwayScenario") (name "highwayScenario") (separator none) (span (offset 4356) (line 155) (column 24) (len 15)))))
    (reference r46 (scope relative) (span (offset 4491) (line 159) (column 35) (len 11)) (segments (segment 0 (token "vehicle1_c1") (name "vehicle1_c1") (separator none) (span (offset 4491) (line 159) (column 35) (len 11)))))
    (reference r47 (scope relative) (span (offset 4513) (line 160) (column 9) (len 16)) (segments (segment 0 (token "fuelEconomy_city") (name "fuelEconomy_city") (separator none) (span (offset 4513) (line 160) (column 9) (len 16)))))
    (reference r48 (scope relative) (span (offset 4532) (line 160) (column 28) (len 23)) (segments (segment 0 (token "cityFuelEconomyAnalysis") (name "cityFuelEconomyAnalysis") (separator none) (span (offset 4532) (line 160) (column 28) (len 23)))))
    (reference r49 (scope relative) (span (offset 4556) (line 160) (column 52) (len 21)) (segments (segment 0 (token "calculatedFuelEconomy") (name "calculatedFuelEconomy") (separator none) (span (offset 4556) (line 160) (column 52) (len 21)))))
    (reference r50 (scope relative) (span (offset 4587) (line 161) (column 9) (len 19)) (segments (segment 0 (token "fuelEconomy_highway") (name "fuelEconomy_highway") (separator none) (span (offset 4587) (line 161) (column 9) (len 19)))))
    (reference r51 (scope relative) (span (offset 4609) (line 161) (column 31) (len 26)) (segments (segment 0 (token "highwayFuelEconomyAnalysis") (name "highwayFuelEconomyAnalysis") (separator none) (span (offset 4609) (line 161) (column 31) (len 26)))))
    (reference r52 (scope relative) (span (offset 4636) (line 161) (column 58) (len 21)) (segments (segment 0 (token "calculatedFuelEconomy") (name "calculatedFuelEconomy") (separator none) (span (offset 4636) (line 161) (column 58) (len 21)))))
    (reference r53 (scope relative) (span (offset 4681) (line 164) (column 12) (len 35)) (segments (segment 0 (token "vehicleFuelEconomyRequirementsGroup") (name "vehicleFuelEconomyRequirementsGroup") (separator none) (span (offset 4681) (line 164) (column 12) (len 35)))))
    (reference r54 (scope relative) (span (offset 4720) (line 164) (column 51) (len 22)) (segments (segment 0 (token "vehicle1_c1_analysized") (name "vehicle1_c1_analysized") (separator none) (span (offset 4720) (line 164) (column 51) (len 22)))))
  )
  (root (package (visibility none) (name "10c-Fuel Economy Analysis") (body brace (import (visibility private) (target (span (span (offset 54) (line 2) (column 17) (len 15))) (all none) (ref r0) (shape (namespace (wildcard-suffix (span (span (offset 66) (line 2) (column 29) (len 3))) (separator (span (offset 66) (line 2) (column 29) (len 2))) (marker (span (offset 68) (line 2) (column 31) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 87) (line 3) (column 17) (len 13))) (all none) (ref r1) (shape (namespace (wildcard-suffix (span (span (offset 97) (line 3) (column 27) (len 3))) (separator (span (offset 97) (line 3) (column 27) (len 2))) (marker (span (offset 99) (line 3) (column 29) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 118) (line 4) (column 17) (len 24))) (all none) (ref r2) (shape (namespace (wildcard-suffix (span (span (offset 139) (line 4) (column 38) (len 3))) (separator (span (offset 139) (line 4) (column 38) (len 2))) (marker (span (offset 141) (line 4) (column 40) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 160) (line 5) (column 17) (len 6))) (all none) (ref r3) (shape (namespace (wildcard-suffix (span (span (offset 163) (line 5) (column 20) (len 3))) (separator (span (offset 163) (line 5) (column 20) (len 2))) (marker (span (offset 165) (line 5) (column 22) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 184) (line 6) (column 17) (len 19))) (all none) (ref r4) (shape (namespace (wildcard-suffix (span (span (offset 200) (line 6) (column 33) (len 3))) (separator (span (offset 200) (line 6) (column 33) (len 2))) (marker (span (offset 202) (line 6) (column 35) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (attribute-usage) (attribute-usage) (package (visibility none) (name "FuelEconomyRequirementsModel") (body brace (requirement-def (name "FuelEconomyRequirement") (modifiers) (body brace (attribute-usage) (attribute-usage) (require-constraint (kind require) (constraint-keyword true) (name none) (target none) (specializations) (value none) (body brace (expression (span (offset 556) (line 17) (column 25) (len 40)) (binary (operator ">=") (left (expression (span (offset 556) (line 17) (column 25) (len 17)) (ref r5))) (right (expression (span (offset 577) (line 17) (column 46) (len 19)) (ref r6))))))))) (requirement-usage (name "cityFuelEconomyRequirement") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r7)))) (abstract false) (variation false) none (subsets none) (redefines none) (references none) (body brace (attribute-usage))) (requirement-usage (name "highwayFuelEconomyRequirement") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r8)))) (abstract false) (variation false) none (subsets none) (redefines none) (references none) (body brace (attribute-usage))))) (package (visibility none) (name "VehicleDesignModel") (body brace (part-def (name "Vehicle") (modifiers) (body brace (attribute-usage (declaration-name "fuelEconomy_city") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets (relationship (kind subsets) (implied false) (targets (ref r9)))) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (attribute-usage (declaration-name "fuelEconomy_highway") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets (relationship (kind subsets) (implied false) (targets (ref r10)))) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (attribute-usage (declaration-name "cargoWeight") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r11)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-def (name "Engine") (modifiers) (body semicolon)) (part-def (name "Transmission") (modifiers) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "vehicle1_c1") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r12)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "engine") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r13)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "transmission") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r14)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (state-usage))))))) (package (visibility none) (name "FuelEconomyAnalysisModel") (body brace (import (visibility private) (target (span (span (offset 1499) (line 61) (column 18) (len 21))) (all none) (ref r15) (shape (namespace (wildcard-suffix (span (span (offset 1517) (line 61) (column 36) (len 3))) (separator (span (offset 1517) (line 61) (column 36) (len 2))) (marker (span (offset 1519) (line 61) (column 38) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 1539) (line 62) (column 18) (len 31))) (all none) (ref r16) (shape (namespace (wildcard-suffix (span (span (offset 1567) (line 62) (column 46) (len 3))) (separator (span (offset 1567) (line 62) (column 46) (len 2))) (marker (span (offset 1569) (line 62) (column 48) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (attribute-def (declaration-name "ScenarioState") (short-name none) (modifiers) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (value none) (body brace (default-reference-usage (prefix (direction none) (derived false) (variance none) (constant false)) (declaration-name "position") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r17)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (default-reference-usage (prefix (direction none) (derived false) (variance none) (constant false)) (declaration-name "velocity") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r18)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (default-reference-usage (prefix (direction none) (derived false) (variance none) (constant false)) (declaration-name "acceleration") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r19)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (default-reference-usage (prefix (direction none) (derived false) (variance none) (constant false)) (declaration-name "inclineAngle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r20)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (calc-def (name "NominalScenario") (modifiers (abstract (span (offset 1745) (line 71) (column 3) (len 8)))) (body brace (in-out (direction in) (kind none) (reference false) (declaration "t") (short-name none) (subsets none) (type (ref r21)) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (redefines none) (value none) (span (offset 1785) (line 72) (column 4) (len 17))) (return-declaration (name none) (short-name none)))) (calc-usage (name "cityScenario") (short-name none) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r22)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body semicolon)) (calc-usage (name "highwayScenario") (short-name none) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r23)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body semicolon)) (analysis-case-def (name "FuelEconomyAnalysis") (modifiers) (body brace (subject (name "vehicle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r24)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (calc-usage (name "scenario") (short-name none) (prefix (direction in) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r25)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body semicolon)) (requirement-usage (name "fuelEconomyRequirement") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r26)))) (abstract false) (variation false) none (subsets none) (redefines none) (references none) (body semicolon)) (case-return (declaration "calculatedFuelEconomy") (target none) (type (ref r27)) (redefines none) (feature-kind none) (subsetting false) (value none)) (objective (visibility none) (name "fuelEconomyAnalysisObjective") (type none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 2205) (line 85) (column 11) (len 181)) (normalized "The objective of this analysis is to determine whether the\ncurrent vehicle design configuration can satisfy the fuel\neconomy requirement.\n"))) (require-constraint (kind assume) (constraint-keyword true) (name none) (target none) (specializations) (value none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 2432) (line 92) (column 13) (len 82)) (normalized "wheelDiameter == 33 inches\ndrive train efficiency == 0.4\n"))))) (require-constraint (kind require) (constraint-keyword false) (name none) (target (ref r28)) (specializations) (value none) (body brace (attribute-usage (declaration-name none) (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r29)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 2598) (line 98) (column 31) (len 21)) (ref r30))))) (body semicolon)))))) (action-usage) (action-usage))) (requirement-usage (name "vehicleFuelEconomyRequirementsGroup") (short-name none) (typing none) (abstract false) (variation false) none (subsets none) (redefines none) (references none) (body brace (subject (name "vehicle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r31)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (requirement-usage (name "vehicleFuelEconomyRequirement_city") (short-name none) (typing none) (abstract false) (variation false) none (subsets (relationship (kind subsets) (implied false) (targets (ref r32)))) (redefines none) (references none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 3308) (line 124) (column 11) (len 155)) (normalized "The vehicle shall provide a fuel economy that is greater than or equal to\n25 miles per gallon for the nominal city driving scenarios.\n"))) (attribute-usage) (require-constraint (kind assume) (constraint-keyword true) (name none) (target none) (specializations) (value none) (body brace (expression (span (offset 3555) (line 130) (column 25) (len 32)) (binary (operator "==") (left (expression (span (offset 3555) (line 130) (column 25) (len 19)) (member-access (base (expression (span (offset 3555) (line 130) (column 25) (len 7)) (ref r33))) (separator dot) (member (ref r34))))) (right (expression (span (offset 3578) (line 130) (column 48) (len 9)) (bracket (base (expression (span (offset 3578) (line 130) (column 48) (len 4)) (integer 1000))) (operands (sequence-list (element first (expression (span (offset 3584) (line 130) (column 54) (len 2)) (ref r35)))))))))))))) (requirement-usage (name "vehicleFuelEconomyRequirement_highway") (short-name none) (typing none) (abstract false) (variation false) none (subsets (relationship (kind subsets) (implied false) (targets (ref r36)))) (redefines none) (references none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 3694) (line 134) (column 11) (len 158)) (normalized "The vehicle shall provide a fuel economy that is greater than or equal to\n30 miles per gallon for the nominal highway driving scenarios.\n"))) (attribute-usage) (require-constraint (kind assume) (constraint-keyword true) (name none) (target none) (specializations) (value none) (body brace (expression (span (offset 3946) (line 140) (column 25) (len 32)) (binary (operator "==") (left (expression (span (offset 3946) (line 140) (column 25) (len 19)) (member-access (base (expression (span (offset 3946) (line 140) (column 25) (len 7)) (ref r37))) (separator dot) (member (ref r38))))) (right (expression (span (offset 3969) (line 140) (column 48) (len 9)) (bracket (base (expression (span (offset 3969) (line 140) (column 48) (len 4)) (integer 1000))) (operands (sequence-list (element first (expression (span (offset 3975) (line 140) (column 54) (len 2)) (ref r39)))))))))))))))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "analysisContext") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (analysis-case-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "cityFuelEconomyAnalysis") (short-name none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r40)))) (subsets none) (redefines none) (body brace (subject (name "vehicle") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 4103) (line 148) (column 23) (len 11)) (ref r41))))) (body semicolon)) (calc-usage (name "scenario") (short-name none) (prefix (direction in) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 4139) (line 149) (column 24) (len 12)) (ref r42))))) (body semicolon)) (requirement-usage (name "fuelEconomyRequirement") (short-name none) (typing none) (abstract false) (variation false) none (subsets none) (redefines none) (references none) (body semicolon)))) (analysis-case-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "highwayFuelEconomyAnalysis") (short-name none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r43)))) (subsets none) (redefines none) (body brace (subject (name "vehicle") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 4320) (line 154) (column 23) (len 11)) (ref r44))))) (body semicolon)) (calc-usage (name "scenario") (short-name none) (prefix (direction in) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 4356) (line 155) (column 24) (len 15)) (ref r45))))) (body semicolon)) (requirement-usage (name "fuelEconomyRequirement") (short-name none) (typing none) (abstract false) (variation false) none (subsets none) (redefines none) (references none) (body semicolon)))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "vehicle1_c1_analysized") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (clause (relationship (kind subsets) (implied false) (targets (ref r46))) (value none))) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (attribute-usage (declaration-name none) (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r47)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 4532) (line 160) (column 28) (len 45)) (member-access (base (expression (span (offset 4532) (line 160) (column 28) (len 23)) (ref r48))) (separator dot) (member (ref r49))))))) (body semicolon)) (attribute-usage (declaration-name none) (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r50)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 4609) (line 161) (column 31) (len 48)) (member-access (base (expression (span (offset 4609) (line 161) (column 31) (len 26)) (ref r51))) (separator dot) (member (ref r52))))))) (body semicolon)))) (satisfy (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (visibility none) (assert false) (negated false) (requirement (reference (ref r53))) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (references none) (redefines none) (crosses none) (value none) (by (ref r54)) (body semicolon)))))))))
)
~~~

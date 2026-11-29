# META
~~~sexpr
(snapshot (type semantic) (description "SysML Validation (02-Parts Interconnection): 2a-Parts Interconnection"))
~~~
# SOURCE
~~~sysml
package '2a-Parts Interconnection' {
	public import Definitions::*;
	public import Usages::*;

	package Definitions {		
		// Port Definitions
		
		port def FuelCmdPort;
		
		port def DrivePwrPort;
		port def ClutchPort;
		
		port def ShaftPort_a;
		port def ShaftPort_b;
		port def ShaftPort_c;
		port def ShaftPort_d;
		
		port def DiffPort;
		port def AxlePort;
		port def AxleToWheelPort;
		port def WheelToAxlePort;
		port def WheelToRoadPort;
		
		port def VehicleToRoadPort {
			/*
			 * A port definition can have nested ports.
			 */
		 
			port wheelToRoadPort: WheelToRoadPort[2];
		}
	
		// Blocks
	
		part def VehicleA { 
			port fuelCmdPort: FuelCmdPort;
			port vehicleToRoadPort: VehicleToRoadPort;
		}
		
		part def AxleAssembly;		
		part def RearAxleAssembly :> AxleAssembly { 
			port shaftPort_d: ShaftPort_d;
		}
		
		part def Axle;
		part def RearAxle :> Axle;
		
		part def HalfAxle { 
			port axleToDiffPort: AxlePort;
			port axleToWheelPort: AxleToWheelPort;
		}
		
		part def Engine { 
			port fuelCmdPort: FuelCmdPort;
			port drivePwrPort: DrivePwrPort;
		}
	
		part def Transmission { 
			port clutchPort: ClutchPort;
			port shaftPort_a: ShaftPort_a;
		}
		
		part def Driveshaft { 
			port shaftPort_b: ShaftPort_b;
			port shaftPort_c: ShaftPort_c;
		}	
		
		part def Differential {
			/*
			 * Ports do not have to be defined on part defs.
			 * They can be added directly to their usages.
			 */
		}
		part def Wheel;
		
		// Interface Definitions
		
		interface def EngineToTransmissionInterface {
			/*
			 * The ends of an interface definition are always ports.
			 */
		
			end drivePwrPort: DrivePwrPort;
			end clutchPort: ClutchPort;
		}
		
		interface def DriveshaftInterface {
			end shaftPort_a: ShaftPort_a;
			end shaftPort_d: ShaftPort_d;
			
			ref driveshaft: Driveshaft {
				/*
				 * 'driveshaft' is a reference to the driveshaft that will
				 * act as the "interface medium" for this interface.
				 */
			}
			
			connect shaftPort_a to driveshaft.shaftPort_b {
				/*
				 * The two ends of 'DriveShaftInterface' are always connected
				 * via the referenced 'driveshaft'.
				 */
			}
			connect driveshaft.shaftPort_c to shaftPort_d;
		}
		
	}
	
	package Usages {
	
		part vehicle1_c1: VehicleA {
						
			bind fuelCmdPort = engine.fuelCmdPort;
			
			part engine: Engine;
			
			interface :EngineToTransmissionInterface
				connect engine.drivePwrPort to transmission.clutchPort {
				/*
				 * A usage of an interface definition connects two ports relative to 
				 * a containing context.
				 */
			}
				
			part transmission: Transmission;
			
			part driveshaft: Driveshaft {
				/*
				 * This 'driveshaft' is the part of 'vehicle1_c1' that will act as the
				 * interface medium in the following 'DriveshaftInterface' usage.
				 */
			}
			
			interface :DriveshaftInterface
				connect transmission.shaftPort_a to rearAxleAssembly.shaftPort_d {
					ref :>> driveshaft = vehicle1_c1.driveshaft {
						/*
						 * The reference property from 'DriveshaftInterface' is redefined
						 * in order to bind it to the appropriate part of 'vehicle1_c1'.
						 */
					}
				}
	
			part rearAxleAssembly: RearAxleAssembly {
				bind shaftPort_d = differential.shaftPort_d;
				
				part differential: Differential {
					port shaftPort_d: ShaftPort_d {
						/*
						 * If the part def has no ports, then they can be defined directly in
						 * a usage of the part def.
						 */
					}
					port leftDiffPort: DiffPort;
					port rightDiffPort: DiffPort;
				}
				
				interface differential.leftDiffPort to rearAxle.leftHalfAxle.axleToDiffPort {
					/*
					 * A connection can be to a port that is arbitrarily deeply nested, on either end. 
					 */
				}
				interface differential.rightDiffPort to rearAxle.rightHalfAxle.axleToDiffPort;
		
				part rearAxle: RearAxle {
					part leftHalfAxle: HalfAxle;
					part rightHalfAxle: HalfAxle;
				}
				
				connect rearAxle.leftHalfAxle.axleToWheelPort to leftWheel.wheelToAxlePort;
				connect rearAxle.rightHalfAxle.axleToWheelPort to rightWheel.wheelToAxlePort;
	
				part rearWheel: Wheel[2] ordered;
				
				/* The two rear wheels of 'rearAxleAssembly' must be given
				 * their own names in order to be referenced in connections.
				 * 
				 * (":>" is a shorthand here for "subsets".)
				 */
				part leftWheel :> rearWheel = rearWheel#(1) {
					port wheelToAxlePort: WheelToAxlePort;
					port wheelToRoadPort: WheelToRoadPort;
				}
				
				part rightWheel :> rearWheel = rearWheel#(2) {
					port wheelToAxlePort: WheelToAxlePort;
					port wheelToRoadPort: WheelToRoadPort;
				}
				
			}
			
			bind rearAxleAssembly.leftWheel.wheelToRoadPort = 
				 vehicleToRoadPort.leftWheelToRoadPort;
				 
			bind rearAxleAssembly.rightWheel.wheelToRoadPort = 
				 vehicleToRoadPort.rightWheelToRoadPort;
				
			port vehicleToRoadPort redefines VehicleA::vehicleToRoadPort {
				port leftWheelToRoadPort :> wheelToRoadPort = wheelToRoadPort#(1);
				port rightWheelToRoadPort :> wheelToRoadPort = wheelToRoadPort#(2);
			}
			
		}
	
	}
	
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "2a_parts_interconnection.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package '2a-Parts Interconnection' {
    public import Definitions::*;
    public import Usages::*;
    package Definitions {
        port def FuelCmdPort;
        port def DrivePwrPort;
        port def ClutchPort;
        port def ShaftPort_a;
        port def ShaftPort_b;
        port def ShaftPort_c;
        port def ShaftPort_d;
        port def DiffPort;
        port def AxlePort;
        port def AxleToWheelPort;
        port def WheelToAxlePort;
        port def WheelToRoadPort;
        port def VehicleToRoadPort {
            /*
			 * A port definition can have nested ports.
			 */
            port wheelToRoadPort : WheelToRoadPort[2];
        }
        part def VehicleA {
            port fuelCmdPort : FuelCmdPort;
            port vehicleToRoadPort : VehicleToRoadPort;
        }
        part def AxleAssembly;
        part def RearAxleAssembly :> AxleAssembly {
            port shaftPort_d : ShaftPort_d;
        }
        part def Axle;
        part def RearAxle :> Axle;
        part def HalfAxle {
            port axleToDiffPort : AxlePort;
            port axleToWheelPort : AxleToWheelPort;
        }
        part def Engine {
            port fuelCmdPort : FuelCmdPort;
            port drivePwrPort : DrivePwrPort;
        }
        part def Transmission {
            port clutchPort : ClutchPort;
            port shaftPort_a : ShaftPort_a;
        }
        part def Driveshaft {
            port shaftPort_b : ShaftPort_b;
            port shaftPort_c : ShaftPort_c;
        }
        part def Differential {
            /*
			 * Ports do not have to be defined on part defs.
			 * They can be added directly to their usages.
			 */
        }
        part def Wheel;
        interface def EngineToTransmissionInterface {
            /*
			 * The ends of an interface definition are always ports.
			 */
            end drivePwrPort : DrivePwrPort;
            end clutchPort : ClutchPort;
        }
        interface def DriveshaftInterface {
            end shaftPort_a : ShaftPort_a;
            end shaftPort_d : ShaftPort_d;
            ref driveshaft : Driveshaft {
                /*
				 * 'driveshaft' is a reference to the driveshaft that will
				 * act as the "interface medium" for this interface.
				 */
            }
            connect shaftPort_a to driveshaft.shaftPort_b {
                /*
				 * The two ends of 'DriveShaftInterface' are always connected
				 * via the referenced 'driveshaft'.
				 */
            }
            connect driveshaft.shaftPort_c to shaftPort_d;
        }
    }
    package Usages {
        part vehicle1_c1 : VehicleA {
            bind fuelCmdPort = engine.fuelCmdPort;
            part engine : Engine;
            interface : EngineToTransmissionInterface connect engine.drivePwrPort to transmission.clutchPort {
                /*
				 * A usage of an interface definition connects two ports relative to 
				 * a containing context.
				 */
            }
            part transmission : Transmission;
            part driveshaft : Driveshaft {
                /*
				 * This 'driveshaft' is the part of 'vehicle1_c1' that will act as the
				 * interface medium in the following 'DriveshaftInterface' usage.
				 */
            }
            interface : DriveshaftInterface connect transmission.shaftPort_a to rearAxleAssembly.shaftPort_d {
                ref :>> driveshaft = vehicle1_c1.driveshaft {
                    /*
						 * The reference property from 'DriveshaftInterface' is redefined
						 * in order to bind it to the appropriate part of 'vehicle1_c1'.
						 */
                }
            }
            part rearAxleAssembly : RearAxleAssembly {
                bind shaftPort_d = differential.shaftPort_d;
                part differential : Differential {
                    port shaftPort_d : ShaftPort_d {
                        /*
						 * If the part def has no ports, then they can be defined directly in
						 * a usage of the part def.
						 */
                    }
                    port leftDiffPort : DiffPort;
                    port rightDiffPort : DiffPort;
                }
                interface differential.leftDiffPort to rearAxle.leftHalfAxle.axleToDiffPort {
                    /*
					 * A connection can be to a port that is arbitrarily deeply nested, on either end. 
					 */
                }
                interface differential.rightDiffPort to rearAxle.rightHalfAxle.axleToDiffPort;
                part rearAxle : RearAxle {
                    part leftHalfAxle : HalfAxle;
                    part rightHalfAxle : HalfAxle;
                }
                connect rearAxle.leftHalfAxle.axleToWheelPort to leftWheel.wheelToAxlePort;
                connect rearAxle.rightHalfAxle.axleToWheelPort to rightWheel.wheelToAxlePort;
                part rearWheel : Wheel[2] ordered;
                /* The two rear wheels of 'rearAxleAssembly' must be given
				 * their own names in order to be referenced in connections.
				 * 
				 * (":>" is a shorthand here for "subsets".)
				 */
                part leftWheel :> rearWheel = rearWheel#(1) {
                    port wheelToAxlePort : WheelToAxlePort;
                    port wheelToRoadPort : WheelToRoadPort;
                }
                part rightWheel :> rearWheel = rearWheel#(2) {
                    port wheelToAxlePort : WheelToAxlePort;
                    port wheelToRoadPort : WheelToRoadPort;
                }
            }
            bind rearAxleAssembly.leftWheel.wheelToRoadPort = vehicleToRoadPort.leftWheelToRoadPort;
            bind rearAxleAssembly.rightWheel.wheelToRoadPort = vehicleToRoadPort.rightWheelToRoadPort;
            port vehicleToRoadPort redefines VehicleA::vehicleToRoadPort {
                port leftWheelToRoadPort :> wheelToRoadPort = wheelToRoadPort#(1);
                port rightWheelToRoadPort :> wheelToRoadPort = wheelToRoadPort#(2);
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
    (reference r0 (scope relative) (span (offset 52) (line 2) (column 16) (len 11)) (segments (segment 0 (token "Definitions") (name "Definitions") (separator none) (span (offset 52) (line 2) (column 16) (len 11)))))
    (reference r1 (scope relative) (span (offset 83) (line 3) (column 16) (len 6)) (segments (segment 0 (token "Usages") (name "Usages") (separator none) (span (offset 83) (line 3) (column 16) (len 6)))))
    (reference r2 (scope relative) (span (offset 571) (line 29) (column 26) (len 15)) (segments (segment 0 (token "WheelToRoadPort") (name "WheelToRoadPort") (separator none) (span (offset 571) (line 29) (column 26) (len 15)))))
    (reference r3 (scope relative) (span (offset 655) (line 35) (column 22) (len 11)) (segments (segment 0 (token "FuelCmdPort") (name "FuelCmdPort") (separator none) (span (offset 655) (line 35) (column 22) (len 11)))))
    (reference r4 (scope relative) (span (offset 695) (line 36) (column 28) (len 17)) (segments (segment 0 (token "VehicleToRoadPort") (name "VehicleToRoadPort") (separator none) (span (offset 695) (line 36) (column 28) (len 17)))))
    (reference r5 (scope relative) (span (offset 816) (line 41) (column 22) (len 11)) (segments (segment 0 (token "ShaftPort_d") (name "ShaftPort_d") (separator none) (span (offset 816) (line 41) (column 22) (len 11)))))
    (reference r6 (scope relative) (span (offset 932) (line 48) (column 25) (len 8)) (segments (segment 0 (token "AxlePort") (name "AxlePort") (separator none) (span (offset 932) (line 48) (column 25) (len 8)))))
    (reference r7 (scope relative) (span (offset 967) (line 49) (column 26) (len 15)) (segments (segment 0 (token "AxleToWheelPort") (name "AxleToWheelPort") (separator none) (span (offset 967) (line 49) (column 26) (len 15)))))
    (reference r8 (scope relative) (span (offset 1033) (line 53) (column 22) (len 11)) (segments (segment 0 (token "FuelCmdPort") (name "FuelCmdPort") (separator none) (span (offset 1033) (line 53) (column 22) (len 11)))))
    (reference r9 (scope relative) (span (offset 1068) (line 54) (column 23) (len 12)) (segments (segment 0 (token "DrivePwrPort") (name "DrivePwrPort") (separator none) (span (offset 1068) (line 54) (column 23) (len 12)))))
    (reference r10 (scope relative) (span (offset 1135) (line 58) (column 21) (len 10)) (segments (segment 0 (token "ClutchPort") (name "ClutchPort") (separator none) (span (offset 1135) (line 58) (column 21) (len 10)))))
    (reference r11 (scope relative) (span (offset 1168) (line 59) (column 22) (len 11)) (segments (segment 0 (token "ShaftPort_a") (name "ShaftPort_a") (separator none) (span (offset 1168) (line 59) (column 22) (len 11)))))
    (reference r12 (scope relative) (span (offset 1234) (line 63) (column 22) (len 11)) (segments (segment 0 (token "ShaftPort_b") (name "ShaftPort_b") (separator none) (span (offset 1234) (line 63) (column 22) (len 11)))))
    (reference r13 (scope relative) (span (offset 1268) (line 64) (column 22) (len 11)) (segments (segment 0 (token "ShaftPort_c") (name "ShaftPort_c") (separator none) (span (offset 1268) (line 64) (column 22) (len 11)))))
    (reference r14 (scope relative) (span (offset 1630) (line 82) (column 22) (len 12)) (segments (segment 0 (token "DrivePwrPort") (name "DrivePwrPort") (separator none) (span (offset 1630) (line 82) (column 22) (len 12)))))
    (reference r15 (scope relative) (span (offset 1663) (line 83) (column 20) (len 10)) (segments (segment 0 (token "ClutchPort") (name "ClutchPort") (separator none) (span (offset 1663) (line 83) (column 20) (len 10)))))
    (reference r16 (scope relative) (span (offset 1740) (line 87) (column 21) (len 11)) (segments (segment 0 (token "ShaftPort_a") (name "ShaftPort_a") (separator none) (span (offset 1740) (line 87) (column 21) (len 11)))))
    (reference r17 (scope relative) (span (offset 1773) (line 88) (column 21) (len 11)) (segments (segment 0 (token "ShaftPort_d") (name "ShaftPort_d") (separator none) (span (offset 1773) (line 88) (column 21) (len 11)))))
    (reference r18 (scope relative) (span (offset 1809) (line 90) (column 20) (len 10)) (segments (segment 0 (token "Driveshaft") (name "Driveshaft") (separator none) (span (offset 1809) (line 90) (column 20) (len 10)))))
    (reference r19 (scope relative) (span (offset 1977) (line 97) (column 12) (len 11)) (segments (segment 0 (token "shaftPort_a") (name "shaftPort_a") (separator none) (span (offset 1977) (line 97) (column 12) (len 11)))))
    (reference r20 (scope relative) (span (offset 1992) (line 97) (column 27) (len 22)) (segments (segment 0 (token "driveshaft") (name "driveshaft") (separator none) (span (offset 1992) (line 97) (column 27) (len 10))) (segment 1 (token "shaftPort_b") (name "shaftPort_b") (separator dot) (span (offset 2003) (line 97) (column 38) (len 11)))))
    (reference r21 (scope relative) (span (offset 2154) (line 103) (column 12) (len 22)) (segments (segment 0 (token "driveshaft") (name "driveshaft") (separator none) (span (offset 2154) (line 103) (column 12) (len 10))) (segment 1 (token "shaftPort_c") (name "shaftPort_c") (separator dot) (span (offset 2165) (line 103) (column 23) (len 11)))))
    (reference r22 (scope relative) (span (offset 2180) (line 103) (column 38) (len 11)) (segments (segment 0 (token "shaftPort_d") (name "shaftPort_d") (separator none) (span (offset 2180) (line 103) (column 38) (len 11)))))
    (reference r23 (scope relative) (span (offset 2245) (line 110) (column 21) (len 8)) (segments (segment 0 (token "VehicleA") (name "VehicleA") (separator none) (span (offset 2245) (line 110) (column 21) (len 8)))))
    (reference r24 (scope relative) (span (offset 2325) (line 114) (column 17) (len 6)) (segments (segment 0 (token "Engine") (name "Engine") (separator none) (span (offset 2325) (line 114) (column 17) (len 6)))))
    (reference r25 (scope relative) (span (offset 2351) (line 116) (column 15) (len 29)) (segments (segment 0 (token "EngineToTransmissionInterface") (name "EngineToTransmissionInterface") (separator none) (span (offset 2351) (line 116) (column 15) (len 29)))))
    (reference r26 (scope relative) (span (offset 2393) (line 117) (column 13) (len 19)) (segments (segment 0 (token "engine") (name "engine") (separator none) (span (offset 2393) (line 117) (column 13) (len 6))) (segment 1 (token "drivePwrPort") (name "drivePwrPort") (separator dot) (span (offset 2400) (line 117) (column 20) (len 12)))))
    (reference r27 (scope relative) (span (offset 2416) (line 117) (column 36) (len 23)) (segments (segment 0 (token "transmission") (name "transmission") (separator none) (span (offset 2416) (line 117) (column 36) (len 12))) (segment 1 (token "clutchPort") (name "clutchPort") (separator dot) (span (offset 2429) (line 117) (column 49) (len 10)))))
    (reference r28 (scope relative) (span (offset 2592) (line 124) (column 23) (len 12)) (segments (segment 0 (token "Transmission") (name "Transmission") (separator none) (span (offset 2592) (line 124) (column 23) (len 12)))))
    (reference r29 (scope relative) (span (offset 2630) (line 126) (column 21) (len 10)) (segments (segment 0 (token "Driveshaft") (name "Driveshaft") (separator none) (span (offset 2630) (line 126) (column 21) (len 10)))))
    (reference r30 (scope relative) (span (offset 2826) (line 133) (column 15) (len 19)) (segments (segment 0 (token "DriveshaftInterface") (name "DriveshaftInterface") (separator none) (span (offset 2826) (line 133) (column 15) (len 19)))))
    (reference r31 (scope relative) (span (offset 2858) (line 134) (column 13) (len 24)) (segments (segment 0 (token "transmission") (name "transmission") (separator none) (span (offset 2858) (line 134) (column 13) (len 12))) (segment 1 (token "shaftPort_a") (name "shaftPort_a") (separator dot) (span (offset 2871) (line 134) (column 26) (len 11)))))
    (reference r32 (scope relative) (span (offset 2886) (line 134) (column 41) (len 28)) (segments (segment 0 (token "rearAxleAssembly") (name "rearAxleAssembly") (separator none) (span (offset 2886) (line 134) (column 41) (len 16))) (segment 1 (token "shaftPort_d") (name "shaftPort_d") (separator dot) (span (offset 2903) (line 134) (column 58) (len 11)))))
    (reference r33 (scope relative) (span (offset 2930) (line 135) (column 14) (len 10)) (segments (segment 0 (token "driveshaft") (name "driveshaft") (separator none) (span (offset 2930) (line 135) (column 14) (len 10)))))
    (reference r34 (scope relative) (span (offset 2943) (line 135) (column 27) (len 11)) (segments (segment 0 (token "vehicle1_c1") (name "vehicle1_c1") (separator none) (span (offset 2943) (line 135) (column 27) (len 11)))))
    (reference r35 (scope relative) (span (offset 2955) (line 135) (column 39) (len 10)) (segments (segment 0 (token "driveshaft") (name "driveshaft") (separator none) (span (offset 2955) (line 135) (column 39) (len 10)))))
    (reference r36 (scope relative) (span (offset 3171) (line 143) (column 27) (len 16)) (segments (segment 0 (token "RearAxleAssembly") (name "RearAxleAssembly") (separator none) (span (offset 3171) (line 143) (column 27) (len 16)))))
    (reference r37 (scope relative) (span (offset 3267) (line 146) (column 24) (len 12)) (segments (segment 0 (token "Differential") (name "Differential") (separator none) (span (offset 3267) (line 146) (column 24) (len 12)))))
    (reference r38 (scope relative) (span (offset 3305) (line 147) (column 24) (len 11)) (segments (segment 0 (token "ShaftPort_d") (name "ShaftPort_d") (separator none) (span (offset 3305) (line 147) (column 24) (len 11)))))
    (reference r39 (scope relative) (span (offset 3479) (line 153) (column 25) (len 8)) (segments (segment 0 (token "DiffPort") (name "DiffPort") (separator none) (span (offset 3479) (line 153) (column 25) (len 8)))))
    (reference r40 (scope relative) (span (offset 3514) (line 154) (column 26) (len 8)) (segments (segment 0 (token "DiffPort") (name "DiffPort") (separator none) (span (offset 3514) (line 154) (column 26) (len 8)))))
    (reference r41 (scope relative) (span (offset 3549) (line 157) (column 15) (len 25)) (segments (segment 0 (token "differential") (name "differential") (separator none) (span (offset 3549) (line 157) (column 15) (len 12))) (segment 1 (token "leftDiffPort") (name "leftDiffPort") (separator dot) (span (offset 3562) (line 157) (column 28) (len 12)))))
    (reference r42 (scope relative) (span (offset 3578) (line 157) (column 44) (len 36)) (segments (segment 0 (token "rearAxle") (name "rearAxle") (separator none) (span (offset 3578) (line 157) (column 44) (len 8))) (segment 1 (token "leftHalfAxle") (name "leftHalfAxle") (separator dot) (span (offset 3587) (line 157) (column 53) (len 12))) (segment 2 (token "axleToDiffPort") (name "axleToDiffPort") (separator dot) (span (offset 3600) (line 157) (column 66) (len 14)))))
    (reference r43 (scope relative) (span (offset 3743) (line 162) (column 15) (len 26)) (segments (segment 0 (token "differential") (name "differential") (separator none) (span (offset 3743) (line 162) (column 15) (len 12))) (segment 1 (token "rightDiffPort") (name "rightDiffPort") (separator dot) (span (offset 3756) (line 162) (column 28) (len 13)))))
    (reference r44 (scope relative) (span (offset 3773) (line 162) (column 45) (len 37)) (segments (segment 0 (token "rearAxle") (name "rearAxle") (separator none) (span (offset 3773) (line 162) (column 45) (len 8))) (segment 1 (token "rightHalfAxle") (name "rightHalfAxle") (separator dot) (span (offset 3782) (line 162) (column 54) (len 13))) (segment 2 (token "axleToDiffPort") (name "axleToDiffPort") (separator dot) (span (offset 3796) (line 162) (column 68) (len 14)))))
    (reference r45 (scope relative) (span (offset 3834) (line 164) (column 20) (len 8)) (segments (segment 0 (token "RearAxle") (name "RearAxle") (separator none) (span (offset 3834) (line 164) (column 20) (len 8)))))
    (reference r46 (scope relative) (span (offset 3869) (line 165) (column 25) (len 8)) (segments (segment 0 (token "HalfAxle") (name "HalfAxle") (separator none) (span (offset 3869) (line 165) (column 25) (len 8)))))
    (reference r47 (scope relative) (span (offset 3904) (line 166) (column 26) (len 8)) (segments (segment 0 (token "HalfAxle") (name "HalfAxle") (separator none) (span (offset 3904) (line 166) (column 26) (len 8)))))
    (reference r48 (scope relative) (span (offset 4109) (line 172) (column 21) (len 5)) (segments (segment 0 (token "Wheel") (name "Wheel") (separator none) (span (offset 4109) (line 172) (column 21) (len 5)))))
    (reference r49 (scope relative) (span (offset 4347) (line 179) (column 23) (len 9)) (segments (segment 0 (token "rearWheel") (name "rearWheel") (separator none) (span (offset 4347) (line 179) (column 23) (len 9)))))
    (reference r50 (scope relative) (span (offset 4359) (line 179) (column 35) (len 9)) (segments (segment 0 (token "rearWheel") (name "rearWheel") (separator none) (span (offset 4359) (line 179) (column 35) (len 9)))))
    (reference r51 (scope relative) (span (offset 4402) (line 180) (column 28) (len 15)) (segments (segment 0 (token "WheelToAxlePort") (name "WheelToAxlePort") (separator none) (span (offset 4402) (line 180) (column 28) (len 15)))))
    (reference r52 (scope relative) (span (offset 4446) (line 181) (column 28) (len 15)) (segments (segment 0 (token "WheelToRoadPort") (name "WheelToRoadPort") (separator none) (span (offset 4446) (line 181) (column 28) (len 15)))))
    (reference r53 (scope relative) (span (offset 4497) (line 184) (column 24) (len 9)) (segments (segment 0 (token "rearWheel") (name "rearWheel") (separator none) (span (offset 4497) (line 184) (column 24) (len 9)))))
    (reference r54 (scope relative) (span (offset 4509) (line 184) (column 36) (len 9)) (segments (segment 0 (token "rearWheel") (name "rearWheel") (separator none) (span (offset 4509) (line 184) (column 36) (len 9)))))
    (reference r55 (scope relative) (span (offset 4552) (line 185) (column 28) (len 15)) (segments (segment 0 (token "WheelToAxlePort") (name "WheelToAxlePort") (separator none) (span (offset 4552) (line 185) (column 28) (len 15)))))
    (reference r56 (scope relative) (span (offset 4596) (line 186) (column 28) (len 15)) (segments (segment 0 (token "WheelToRoadPort") (name "WheelToRoadPort") (separator none) (span (offset 4596) (line 186) (column 28) (len 15)))))
    (reference r57 (scope relative) (span (offset 4878) (line 197) (column 37) (len 27)) (segments (segment 0 (token "VehicleA") (name "VehicleA") (separator none) (span (offset 4878) (line 197) (column 37) (len 8))) (segment 1 (token "vehicleToRoadPort") (name "vehicleToRoadPort") (separator colon-colon) (span (offset 4888) (line 197) (column 47) (len 17)))))
    (reference r58 (scope relative) (span (offset 4940) (line 198) (column 33) (len 15)) (segments (segment 0 (token "wheelToRoadPort") (name "wheelToRoadPort") (separator none) (span (offset 4940) (line 198) (column 33) (len 15)))))
    (reference r59 (scope relative) (span (offset 4958) (line 198) (column 51) (len 15)) (segments (segment 0 (token "wheelToRoadPort") (name "wheelToRoadPort") (separator none) (span (offset 4958) (line 198) (column 51) (len 15)))))
    (reference r60 (scope relative) (span (offset 5012) (line 199) (column 34) (len 15)) (segments (segment 0 (token "wheelToRoadPort") (name "wheelToRoadPort") (separator none) (span (offset 5012) (line 199) (column 34) (len 15)))))
    (reference r61 (scope relative) (span (offset 5030) (line 199) (column 52) (len 15)) (segments (segment 0 (token "wheelToRoadPort") (name "wheelToRoadPort") (separator none) (span (offset 5030) (line 199) (column 52) (len 15)))))
  )
  (root (package (visibility none) (name "2a-Parts Interconnection") (body brace (import (visibility public) (target (span (span (offset 52) (line 2) (column 16) (len 14))) (all none) (ref r0) (shape (namespace (wildcard-suffix (span (span (offset 63) (line 2) (column 27) (len 3))) (separator (span (offset 63) (line 2) (column 27) (len 2))) (marker (span (offset 65) (line 2) (column 29) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (import (visibility public) (target (span (span (offset 83) (line 3) (column 16) (len 9))) (all none) (ref r1) (shape (namespace (wildcard-suffix (span (span (offset 89) (line 3) (column 22) (len 3))) (separator (span (offset 89) (line 3) (column 22) (len 2))) (marker (span (offset 91) (line 3) (column 24) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (package (visibility none) (name "Definitions") (body brace (port-def (name "FuelCmdPort") (modifiers) (specializes none) (body semicolon)) (port-def (name "DrivePwrPort") (modifiers) (specializes none) (body semicolon)) (port-def (name "ClutchPort") (modifiers) (specializes none) (body semicolon)) (port-def (name "ShaftPort_a") (modifiers) (specializes none) (body semicolon)) (port-def (name "ShaftPort_b") (modifiers) (specializes none) (body semicolon)) (port-def (name "ShaftPort_c") (modifiers) (specializes none) (body semicolon)) (port-def (name "ShaftPort_d") (modifiers) (specializes none) (body semicolon)) (port-def (name "DiffPort") (modifiers) (specializes none) (body semicolon)) (port-def (name "AxlePort") (modifiers) (specializes none) (body semicolon)) (port-def (name "AxleToWheelPort") (modifiers) (specializes none) (body semicolon)) (port-def (name "WheelToAxlePort") (modifiers) (specializes none) (body semicolon)) (port-def (name "WheelToRoadPort") (modifiers) (specializes none) (body semicolon)) (port-def (name "VehicleToRoadPort") (modifiers) (specializes none) (body brace (comment (keyword none) (name none) (about) (locale none) (body (span (offset 487) (line 25) (column 6) (len 52)) (normalized "A port definition can have nested ports.\n"))) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "wheelToRoadPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (multiplicity (lower none) (upper (expression (span (offset 587) (line 29) (column 42) (len 1)) (integer 2)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-def (name "VehicleA") (modifiers) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "fuelCmdPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "vehicleToRoadPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-def (name "AxleAssembly") (modifiers) (body semicolon)) (part-def (name "RearAxleAssembly") (modifiers) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "shaftPort_d") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r5)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-def (name "Axle") (modifiers) (body semicolon)) (part-def (name "RearAxle") (modifiers) (body semicolon)) (part-def (name "HalfAxle") (modifiers) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "axleToDiffPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r6)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "axleToWheelPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r7)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-def (name "Engine") (modifiers) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "fuelCmdPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r8)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "drivePwrPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r9)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-def (name "Transmission") (modifiers) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "clutchPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r10)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "shaftPort_a") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r11)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-def (name "Driveshaft") (modifiers) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "shaftPort_b") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r12)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "shaftPort_c") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r13)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-def (name "Differential") (modifiers) (body brace (comment (keyword none) (name none) (about) (locale none) (body (span (offset 1320) (line 68) (column 6) (len 107)) (normalized "Ports do not have to be defined on part defs.\nThey can be added directly to their usages.\n"))))) (part-def (name "Wheel") (modifiers) (body semicolon)) (interface-def (name "EngineToTransmissionInterface") (modifiers) (specializes none) (body brace (comment (keyword none) (name none) (about) (locale none) (body (span (offset 1538) (line 78) (column 6) (len 65)) (normalized "The ends of an interface definition are always ports.\n"))) (end (prefix (direction none) (derived false) (constant false) (variance none)) (introducer bare) (extensions) (short-name none) (identity (declaration (name "drivePwrPort") (span (offset 1616) (line 82) (column 8) (len 12)))) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r14)))) (references none) (multiplicity none) (redefines none) (crosses none)) (end (prefix (direction none) (derived false) (constant false) (variance none)) (introducer bare) (extensions) (short-name none) (identity (declaration (name "clutchPort") (span (offset 1651) (line 83) (column 8) (len 10)))) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r15)))) (references none) (multiplicity none) (redefines none) (crosses none)))) (interface-def (name "DriveshaftInterface") (modifiers) (specializes none) (body brace (end (prefix (direction none) (derived false) (constant false) (variance none)) (introducer bare) (extensions) (short-name none) (identity (declaration (name "shaftPort_a") (span (offset 1727) (line 87) (column 8) (len 11)))) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r16)))) (references none) (multiplicity none) (redefines none) (crosses none)) (end (prefix (direction none) (derived false) (constant false) (variance none)) (introducer bare) (extensions) (short-name none) (identity (declaration (name "shaftPort_d") (span (offset 1760) (line 88) (column 8) (len 11)))) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r17)))) (references none) (multiplicity none) (redefines none) (crosses none)) (ref (name "driveshaft") (short-name none) (prefix (direction none) (derived false) (usage-prefix none) (constant false)) (extensions) (kind none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r18)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (value none) (redefines none) (subsets none) (body brace (comment (keyword none) (name none) (about) (locale none) (body (span (offset 1828) (line 91) (column 7) (len 126)) (normalized "'driveshaft' is a reference to the driveshaft that will\nact as the \"interface medium\" for this interface.\n"))))) (connect (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (visibility none) (binary (from (expression (span (offset 1977) (line 97) (column 12) (len 11)) (ref r19))) (to (expression (span (offset 1992) (line 97) (column 27) (len 22)) (ref r20)))) (body brace (comment (keyword none) (name none) (about) (locale none) (body (span (offset 2023) (line 98) (column 7) (len 112)) (normalized "The two ends of 'DriveShaftInterface' are always connected\nvia the referenced 'driveshaft'.\n"))))) (connect (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (visibility none) (binary (from (expression (span (offset 2154) (line 103) (column 12) (len 22)) (ref r21))) (to (expression (span (offset 2180) (line 103) (column 38) (len 11)) (ref r22)))) (body semicolon)))))) (package (visibility none) (name "Usages") (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "vehicle1_c1") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r23)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (bind) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "engine") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r24)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (interface-usage (form typed-connect) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name none) (short-name none) (type (ref r25)) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (part (binary (from (interface-end (multiplicity none) (target (ref r26)))) (to (interface-end (multiplicity none) (target (ref r27)))))) (body brace (comment (keyword none) (name none) (about) (locale none) (body (span (offset 2448) (line 118) (column 7) (len 109)) (normalized "A usage of an interface definition connects two ports relative to \na containing context.\n"))))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "transmission") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r28)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "driveshaft") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r29)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (comment (keyword none) (name none) (about) (locale none) (body (span (offset 2649) (line 127) (column 7) (len 151)) (normalized "This 'driveshaft' is the part of 'vehicle1_c1' that will act as the\ninterface medium in the following 'DriveshaftInterface' usage.\n"))))) (interface-usage (form typed-connect) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name none) (short-name none) (type (ref r30)) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (part (binary (from (interface-end (multiplicity none) (target (ref r31)))) (to (interface-end (multiplicity none) (target (ref r32)))))) (body brace (ref-redef (target (ref r33)) (value (expression (span (offset 2943) (line 135) (column 27) (len 22)) (member-access (base (expression (span (offset 2943) (line 135) (column 27) (len 11)) (ref r34))) (separator dot) (member (ref r35))))) (body brace (comment (keyword none) (name none) (about) (locale none) (body (span (offset 2976) (line 136) (column 9) (len 151)) (normalized "The reference property from 'DriveshaftInterface' is redefined\nin order to bind it to the appropriate part of 'vehicle1_c1'.\n"))))))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "rearAxleAssembly") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r36)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (bind) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "differential") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r37)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "shaftPort_d") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r38)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (comment (keyword none) (name none) (about) (locale none) (body (span (offset 3327) (line 148) (column 9) (len 118)) (normalized "If the part def has no ports, then they can be defined directly in\na usage of the part def.\n"))))) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "leftDiffPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r39)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "rightDiffPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r40)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (interface-usage (form connection) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (part (binary (from (interface-end (multiplicity none) (target (ref r41)))) (to (interface-end (multiplicity none) (target (ref r42)))))) (body brace (comment (keyword none) (name none) (about) (locale none) (body (span (offset 3624) (line 158) (column 8) (len 96)) (normalized "A connection can be to a port that is arbitrarily deeply nested, on either end. \n"))))) (interface-usage (form connection) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (part (binary (from (interface-end (multiplicity none) (target (ref r43)))) (to (interface-end (multiplicity none) (target (ref r44)))))) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "rearAxle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r45)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "leftHalfAxle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r46)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "rightHalfAxle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r47)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (connect) (connect) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "rearWheel") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r48)))) (multiplicity (lower none) (upper (expression (span (offset 4115) (line 172) (column 27) (len 1)) (integer 2)))) (multiplicity-modifiers (ordering ordered) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (comment (keyword none) (name none) (about) (locale none) (body (span (offset 4138) (line 174) (column 7) (len 184)) (normalized "The two rear wheels of 'rearAxleAssembly' must be given\ntheir own names in order to be referenced in connections.\n\n(\":>\" is a shorthand here for \"subsets\".)\n"))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "leftWheel") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (clause (relationship (kind subsets) (implied false) (targets (ref r49))) (value (expression (span (offset 4359) (line 179) (column 35) (len 13)) (index (base (expression (span (offset 4359) (line 179) (column 35) (len 9)) (ref r50))) (operands (sequence-list (element first (expression (span (offset 4370) (line 179) (column 46) (len 1)) (integer 1)))))))))) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "wheelToAxlePort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r51)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "wheelToRoadPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r52)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "rightWheel") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (clause (relationship (kind subsets) (implied false) (targets (ref r53))) (value (expression (span (offset 4509) (line 184) (column 36) (len 13)) (index (base (expression (span (offset 4509) (line 184) (column 36) (len 9)) (ref r54))) (operands (sequence-list (element first (expression (span (offset 4520) (line 184) (column 47) (len 1)) (integer 2)))))))))) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "wheelToAxlePort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r55)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "wheelToRoadPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r56)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))) (bind) (bind) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "vehicleToRoadPort") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r57)))) (references none) (crosses none) (intersects none) (value none) (body brace (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "leftWheelToRoadPort") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (clause (relationship (kind subsets) (implied false) (targets (ref r58))) (value (expression (span (offset 4958) (line 198) (column 51) (len 19)) (index (base (expression (span (offset 4958) (line 198) (column 51) (len 15)) (ref r59))) (operands (sequence-list (element first (expression (span (offset 4975) (line 198) (column 68) (len 1)) (integer 1)))))))))) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "rightWheelToRoadPort") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets (clause (relationship (kind subsets) (implied false) (targets (ref r60))) (value (expression (span (offset 5030) (line 199) (column 52) (len 19)) (index (base (expression (span (offset 5030) (line 199) (column 52) (len 15)) (ref r61))) (operands (sequence-list (element first (expression (span (offset 5047) (line 199) (column 69) (len 1)) (integer 2)))))))))) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))))))))
)
~~~

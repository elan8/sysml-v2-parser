# META
~~~sexpr
(snapshot (type semantic) (description "SysML Training 41 (Language Extension): User Keyword Example"))
~~~
# SOURCE
~~~sysml
package 'User Keyword Example' {
	private import ScalarValues::Real;
	private import 'Semantic Metadata Example'::*;
	private import RiskMetadata::LevelEnum;
	
	part def Device {
		part battery {
			attribute power : Real;
		}
	}
	
	#scenario def DeviceFailure {
		ref device : Device;
		attribute minPower : Real;
		
		#cause 'battery old' {
			:>> probability = 0.01;			
		}
		
		#causation connect 'battery old' to 'power low';
		
		#situation 'power low' {
			constraint { device.battery.power < minPower }			
		}
		
		#causation connect 'power low' to 'device shutoff';
		
		#failure 'device shutoff' {
			:>> severity = LevelEnum::high;
		}
	}
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "41_user_keyword_example.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package 'User Keyword Example' {
    private import ScalarValues::Real;
    private import 'Semantic Metadata Example'::*;
    private import RiskMetadata::LevelEnum;
    part def Device {
        part battery {
            attribute power : Real;
        }
    }
    #scenario def DeviceFailure {
        ref device : Device;
        attribute minPower : Real;
        #cause 'battery old' {
            attribute :>> probability = 0.01;
        }
        #causation connect 'battery old' to 'power low';
        #situation 'power low' {
            constraint {
                device.battery.power < minPower
            }
        }
        #causation connect 'power low' to 'device shutoff';
        #failure 'device shutoff' {
            attribute :>> severity = LevelEnum::high;
        }
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 49) (line 2) (column 17) (len 18)) (segments (segment 0 (token "ScalarValues") (name "ScalarValues") (separator none) (span (offset 49) (line 2) (column 17) (len 12))) (segment 1 (token "Real") (name "Real") (separator colon-colon) (span (offset 63) (line 2) (column 31) (len 4)))))
    (reference r1 (scope relative) (span (offset 85) (line 3) (column 17) (len 27)) (segments (segment 0 (token "'Semantic Metadata Example'") (name "Semantic Metadata Example") (separator none) (span (offset 85) (line 3) (column 17) (len 27)))))
    (reference r2 (scope relative) (span (offset 133) (line 4) (column 17) (len 23)) (segments (segment 0 (token "RiskMetadata") (name "RiskMetadata") (separator none) (span (offset 133) (line 4) (column 17) (len 12))) (segment 1 (token "LevelEnum") (name "LevelEnum") (separator colon-colon) (span (offset 147) (line 4) (column 31) (len 9)))))
    (reference r3 (scope relative) (span (offset 217) (line 8) (column 22) (len 4)) (segments (segment 0 (token "Real") (name "Real") (separator none) (span (offset 217) (line 8) (column 22) (len 4)))))
    (reference r4 (scope relative) (span (offset 234) (line 12) (column 3) (len 8)) (segments (segment 0 (token "scenario") (name "scenario") (separator none) (span (offset 234) (line 12) (column 3) (len 8)))))
    (reference r5 (scope relative) (span (offset 278) (line 13) (column 16) (len 6)) (segments (segment 0 (token "Device") (name "Device") (separator none) (span (offset 278) (line 13) (column 16) (len 6)))))
    (reference r6 (scope relative) (span (offset 321) (line 16) (column 4) (len 5)) (segments (segment 0 (token "cause") (name "cause") (separator none) (span (offset 321) (line 16) (column 4) (len 5)))))
    (reference r7 (scope relative) (span (offset 350) (line 17) (column 8) (len 11)) (segments (segment 0 (token "probability") (name "probability") (separator none) (span (offset 350) (line 17) (column 8) (len 11)))))
    (reference r8 (scope relative) (span (offset 383) (line 20) (column 4) (len 9)) (segments (segment 0 (token "causation") (name "causation") (separator none) (span (offset 383) (line 20) (column 4) (len 9)))))
    (reference r9 (scope relative) (span (offset 401) (line 20) (column 22) (len 13)) (segments (segment 0 (token "'battery old'") (name "battery old") (separator none) (span (offset 401) (line 20) (column 22) (len 13)))))
    (reference r10 (scope relative) (span (offset 418) (line 20) (column 39) (len 11)) (segments (segment 0 (token "'power low'") (name "power low") (separator none) (span (offset 418) (line 20) (column 39) (len 11)))))
    (reference r11 (scope relative) (span (offset 437) (line 22) (column 4) (len 9)) (segments (segment 0 (token "situation") (name "situation") (separator none) (span (offset 437) (line 22) (column 4) (len 9)))))
    (reference r12 (scope relative) (span (offset 477) (line 23) (column 17) (len 6)) (segments (segment 0 (token "device") (name "device") (separator none) (span (offset 477) (line 23) (column 17) (len 6)))))
    (reference r13 (scope relative) (span (offset 484) (line 23) (column 24) (len 7)) (segments (segment 0 (token "battery") (name "battery") (separator none) (span (offset 484) (line 23) (column 24) (len 7)))))
    (reference r14 (scope relative) (span (offset 492) (line 23) (column 32) (len 5)) (segments (segment 0 (token "power") (name "power") (separator none) (span (offset 492) (line 23) (column 32) (len 5)))))
    (reference r15 (scope relative) (span (offset 500) (line 23) (column 40) (len 8)) (segments (segment 0 (token "minPower") (name "minPower") (separator none) (span (offset 500) (line 23) (column 40) (len 8)))))
    (reference r16 (scope relative) (span (offset 524) (line 26) (column 4) (len 9)) (segments (segment 0 (token "causation") (name "causation") (separator none) (span (offset 524) (line 26) (column 4) (len 9)))))
    (reference r17 (scope relative) (span (offset 542) (line 26) (column 22) (len 11)) (segments (segment 0 (token "'power low'") (name "power low") (separator none) (span (offset 542) (line 26) (column 22) (len 11)))))
    (reference r18 (scope relative) (span (offset 557) (line 26) (column 37) (len 16)) (segments (segment 0 (token "'device shutoff'") (name "device shutoff") (separator none) (span (offset 557) (line 26) (column 37) (len 16)))))
    (reference r19 (scope relative) (span (offset 581) (line 28) (column 4) (len 7)) (segments (segment 0 (token "failure") (name "failure") (separator none) (span (offset 581) (line 28) (column 4) (len 7)))))
    (reference r20 (scope relative) (span (offset 615) (line 29) (column 8) (len 8)) (segments (segment 0 (token "severity") (name "severity") (separator none) (span (offset 615) (line 29) (column 8) (len 8)))))
    (reference r21 (scope relative) (span (offset 626) (line 29) (column 19) (len 15)) (segments (segment 0 (token "LevelEnum") (name "LevelEnum") (separator none) (span (offset 626) (line 29) (column 19) (len 9))) (segment 1 (token "high") (name "high") (separator colon-colon) (span (offset 637) (line 29) (column 30) (len 4)))))
  )
  (root (package (visibility none) (name "User Keyword Example") (body brace (import (visibility private) (target (span (span (offset 49) (line 2) (column 17) (len 18))) (all none) (ref r0) (shape (membership (recursive-suffix none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 85) (line 3) (column 17) (len 30))) (all none) (ref r1) (shape (namespace (wildcard-suffix (span (span (offset 112) (line 3) (column 44) (len 3))) (separator (span (offset 112) (line 3) (column 44) (len 2))) (marker (span (offset 114) (line 3) (column 46) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 133) (line 4) (column 17) (len 23))) (all none) (ref r2) (shape (membership (recursive-suffix none)))) (body semicolon)) (part-def (name "Device") (modifiers) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "battery") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (attribute-usage (declaration-name "power") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))) (extended-def (prefix-keywords ((ref r4))) (definition-prefix none) (name "DeviceFailure") (short-name none) (visibility none) (specializes none) (body brace (ref (name "device") (short-name none) (prefix (direction none) (derived false) (usage-prefix none) (constant false)) (extensions) (kind none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r5)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (value none) (redefines none) (subsets none) (body semicolon)) (attribute-usage) (extended-usage (visibility none) (prefix (direction none) (derived false) (variance none) (constant false) (reference false)) (extensions (ref r6)) (declaration (name "battery old") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (value none) (body brace (attribute-usage (declaration-name none) (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r7)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 364) (line 17) (column 22) (len 4)) (real "0.01"))))) (body semicolon)))) (connect (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions (ref r8))) (visibility none) (binary (from (expression (span (offset 401) (line 20) (column 22) (len 13)) (ref r9))) (to (expression (span (offset 418) (line 20) (column 39) (len 11)) (ref r10)))) (body semicolon) (subsets none) (redefines none)) (extended-usage (visibility none) (prefix (direction none) (derived false) (variance none) (constant false) (reference false)) (extensions (ref r11)) (declaration (name "power low") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (value none) (body brace (constraint-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (type none) (multiplicity none) (subsets none) (redefines none) (body brace (expression (span (offset 477) (line 23) (column 17) (len 31)) (binary (operator "<") (left (expression (span (offset 477) (line 23) (column 17) (len 20)) (member-access (base (expression (span (offset 477) (line 23) (column 17) (len 14)) (member-access (base (expression (span (offset 477) (line 23) (column 17) (len 6)) (ref r12))) (separator dot) (member (ref r13))))) (separator dot) (member (ref r14))))) (right (expression (span (offset 500) (line 23) (column 40) (len 8)) (ref r15))))))))) (connect (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions (ref r16))) (visibility none) (binary (from (expression (span (offset 542) (line 26) (column 22) (len 11)) (ref r17))) (to (expression (span (offset 557) (line 26) (column 37) (len 16)) (ref r18)))) (body semicolon) (subsets none) (redefines none)) (extended-usage (visibility none) (prefix (direction none) (derived false) (variance none) (constant false) (reference false)) (extensions (ref r19)) (declaration (name "device shutoff") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (value none) (body brace (attribute-usage (declaration-name none) (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r20)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 626) (line 29) (column 19) (len 15)) (ref r21))))) (body semicolon)))))))))
)
~~~

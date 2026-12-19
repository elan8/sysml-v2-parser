# META
~~~sexpr
(snapshot (type semantic) (description "Standard Library: Domain Libraries/Metadata/RiskMetadata"))
~~~
# SOURCE
~~~sysml
standard library package RiskMetadata {
	doc
	/*
	 * This package defines metadata for annotating model elements with assessments of risk.
	 */

	private import ScalarValues::Real;
	
	attribute def Level :> Real {
		doc
		/*
		 * A Level is a Real number in the interval 0.0 to 1.0, inclusive.
		 */
	
		assert constraint { that >= 0.0 and that <= 1.0 }
	}
	
	enum def LevelEnum :> Level {
		doc
		/*
		 * LevelEnum provides standard probability Levels for low, medium and high risks.
		 */
	
		low = 0.25;
		medium = 0.50;
		high = 0.75;
	}

	attribute def RiskLevel {
		doc
		/*
		 * RiskLevel gives the probability of a risk occurring and, optionally, the impact
		 * if the risk occurs.
		 */
	
		attribute probability : Level {
			doc
			/*
			 * The probability that a risk will occur.
			 */
		}
		
		attribute impact : Level [0..1] {
			doc
			/*
			 * The impact of the risk if it occurs (with 0.0 being no impact and 1.0 being 
			 * the most severe impact).
			 */
		}
	}
	
	enum def RiskLevelEnum :> RiskLevel {
		doc
		/*
		 * RiskLevelEnum enumerates standard RiskLevels for low, medium and high risks
		 * (without including impact).
		 */

		low = new RiskLevel(probability = LevelEnum::low);
		medium = new RiskLevel(probability = LevelEnum::medium);
		high = new RiskLevel(probability = LevelEnum::high);
	}
	
	metadata def Risk {
		doc
		/*
		 * Risk is used to annotate a model element with an assessment of the risk related to it
		 * in some typical risk areas.
		 */
	
		attribute totalRisk : RiskLevel [0..1] {
			doc
			/*
			 * The total risk associated with the annotated element.
			 */
		}
		
		attribute technicalRisk : RiskLevel [0..1] {
			doc
			/*
			 * The risk of unresolved technical issues regarding the annotated element.
			 */
		}
		
		attribute scheduleRisk : RiskLevel [0..1] {
			doc
			/*
			 * The risk that work on the annotated element will not be completed on schedule.
			 */
		}
		
		attribute costRisk : RiskLevel [0..1] {
			doc
			/*
			 * The risk that work on the annotated element will exceed its planned cost.
			 */
		}
	}
	
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "risk_metadata.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
standard library package RiskMetadata {
    doc
    /*
	 * This package defines metadata for annotating model elements with assessments of risk.
	 */
    private import ScalarValues::Real;
    attribute def Level :> Real {
        doc
        /*
		 * A Level is a Real number in the interval 0.0 to 1.0, inclusive.
		 */
        assert constraint {
            that >= 0.0 && that <= 1.0
        }
    }
    enum def LevelEnum :> Level {
        doc
        /*
		 * LevelEnum provides standard probability Levels for low, medium and high risks.
		 */
        low = 0.25;
        medium = 0.50;
        high = 0.75;
    }
    attribute def RiskLevel {
        doc
        /*
		 * RiskLevel gives the probability of a risk occurring and, optionally, the impact
		 * if the risk occurs.
		 */
        attribute probability : Level {
            doc
            /*
			 * The probability that a risk will occur.
			 */
        }
        attribute impact : Level[0..1] {
            doc
            /*
			 * The impact of the risk if it occurs (with 0.0 being no impact and 1.0 being 
			 * the most severe impact).
			 */
        }
    }
    enum def RiskLevelEnum :> RiskLevel {
        doc
        /*
		 * RiskLevelEnum enumerates standard RiskLevels for low, medium and high risks
		 * (without including impact).
		 */
        low = new RiskLevel(probability = LevelEnum::low);
        medium = new RiskLevel(probability = LevelEnum::medium);
        high = new RiskLevel(probability = LevelEnum::high);
    }
    metadata def Risk {
        doc
        /*
		 * Risk is used to annotate a model element with an assessment of the risk related to it
		 * in some typical risk areas.
		 */
        attribute totalRisk : RiskLevel[0..1] {
            doc
            /*
			 * The total risk associated with the annotated element.
			 */
        }
        attribute technicalRisk : RiskLevel[0..1] {
            doc
            /*
			 * The risk of unresolved technical issues regarding the annotated element.
			 */
        }
        attribute scheduleRisk : RiskLevel[0..1] {
            doc
            /*
			 * The risk that work on the annotated element will not be completed on schedule.
			 */
        }
        attribute costRisk : RiskLevel[0..1] {
            doc
            /*
			 * The risk that work on the annotated element will exceed its planned cost.
			 */
        }
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 161) (line 7) (column 17) (len 18)) (segments (segment 0 (token "ScalarValues") (name "ScalarValues") (separator none) (span (offset 161) (line 7) (column 17) (len 12))) (segment 1 (token "Real") (name "Real") (separator colon-colon) (span (offset 175) (line 7) (column 31) (len 4)))))
    (reference r1 (scope relative) (span (offset 207) (line 9) (column 25) (len 4)) (segments (segment 0 (token "Real") (name "Real") (separator none) (span (offset 207) (line 9) (column 25) (len 4)))))
    (reference r2 (scope relative) (span (offset 324) (line 15) (column 23) (len 4)) (segments (segment 0 (token "that") (name "that") (separator none) (span (offset 324) (line 15) (column 23) (len 4)))))
    (reference r3 (scope relative) (span (offset 340) (line 15) (column 39) (len 4)) (segments (segment 0 (token "that") (name "that") (separator none) (span (offset 340) (line 15) (column 39) (len 4)))))
    (reference r4 (scope relative) (span (offset 725) (line 36) (column 27) (len 5)) (segments (segment 0 (token "Level") (name "Level") (separator none) (span (offset 725) (line 36) (column 27) (len 5)))))
    (reference r5 (scope relative) (span (offset 827) (line 43) (column 22) (len 5)) (segments (segment 0 (token "Level") (name "Level") (separator none) (span (offset 827) (line 43) (column 22) (len 5)))))
    (reference r6 (scope relative) (span (offset 1168) (line 59) (column 13) (len 9)) (segments (segment 0 (token "RiskLevel") (name "RiskLevel") (separator none) (span (offset 1168) (line 59) (column 13) (len 9)))))
    (reference r7 (scope relative) (span (offset 1178) (line 59) (column 23) (len 11)) (segments (segment 0 (token "probability") (name "probability") (separator none) (span (offset 1178) (line 59) (column 23) (len 11)))))
    (reference r8 (scope relative) (span (offset 1192) (line 59) (column 37) (len 14)) (segments (segment 0 (token "LevelEnum") (name "LevelEnum") (separator none) (span (offset 1192) (line 59) (column 37) (len 9))) (segment 1 (token "low") (name "low") (separator colon-colon) (span (offset 1203) (line 59) (column 48) (len 3)))))
    (reference r9 (scope relative) (span (offset 1224) (line 60) (column 16) (len 9)) (segments (segment 0 (token "RiskLevel") (name "RiskLevel") (separator none) (span (offset 1224) (line 60) (column 16) (len 9)))))
    (reference r10 (scope relative) (span (offset 1234) (line 60) (column 26) (len 11)) (segments (segment 0 (token "probability") (name "probability") (separator none) (span (offset 1234) (line 60) (column 26) (len 11)))))
    (reference r11 (scope relative) (span (offset 1248) (line 60) (column 40) (len 17)) (segments (segment 0 (token "LevelEnum") (name "LevelEnum") (separator none) (span (offset 1248) (line 60) (column 40) (len 9))) (segment 1 (token "medium") (name "medium") (separator colon-colon) (span (offset 1259) (line 60) (column 51) (len 6)))))
    (reference r12 (scope relative) (span (offset 1281) (line 61) (column 14) (len 9)) (segments (segment 0 (token "RiskLevel") (name "RiskLevel") (separator none) (span (offset 1281) (line 61) (column 14) (len 9)))))
    (reference r13 (scope relative) (span (offset 1291) (line 61) (column 24) (len 11)) (segments (segment 0 (token "probability") (name "probability") (separator none) (span (offset 1291) (line 61) (column 24) (len 11)))))
    (reference r14 (scope relative) (span (offset 1305) (line 61) (column 38) (len 15)) (segments (segment 0 (token "LevelEnum") (name "LevelEnum") (separator none) (span (offset 1305) (line 61) (column 38) (len 9))) (segment 1 (token "high") (name "high") (separator colon-colon) (span (offset 1316) (line 61) (column 49) (len 4)))))
    (reference r15 (scope relative) (span (offset 1516) (line 71) (column 25) (len 9)) (segments (segment 0 (token "RiskLevel") (name "RiskLevel") (separator none) (span (offset 1516) (line 71) (column 25) (len 9)))))
    (reference r16 (scope relative) (span (offset 1650) (line 78) (column 29) (len 9)) (segments (segment 0 (token "RiskLevel") (name "RiskLevel") (separator none) (span (offset 1650) (line 78) (column 29) (len 9)))))
    (reference r17 (scope relative) (span (offset 1802) (line 85) (column 28) (len 9)) (segments (segment 0 (token "RiskLevel") (name "RiskLevel") (separator none) (span (offset 1802) (line 85) (column 28) (len 9)))))
    (reference r18 (scope relative) (span (offset 1956) (line 92) (column 24) (len 9)) (segments (segment 0 (token "RiskLevel") (name "RiskLevel") (separator none) (span (offset 1956) (line 92) (column 24) (len 9)))))
  )
  (root (library-package (visibility none) (name "RiskMetadata") (standard true) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 48) (line 3) (column 4) (len 93)) (normalized "This package defines metadata for annotating model elements with assessments of risk.\n"))) (import (visibility private) (target (span (span (offset 161) (line 7) (column 17) (len 18))) (all none) (ref r0) (shape (membership (recursive-suffix none)))) (body semicolon)) (attribute-def (declaration-name "Level") (short-name none) (modifiers) (typing (typing (kind subclassification) (conjugated false) (implied false) (targets (ref r1)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (value none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 224) (line 11) (column 5) (len 73)) (normalized "A Level is a Real number in the interval 0.0 to 1.0, inclusive.\n"))) (assert-constraint (visibility none) (negated false) (target none) (declaration none) (short-name none) (type none) (body brace (expression (span (offset 324) (line 15) (column 23) (len 27)) (binary (operator "&&") (left (expression (span (offset 324) (line 15) (column 23) (len 11)) (binary (operator ">=") (left (expression (span (offset 324) (line 15) (column 23) (len 4)) (ref r2))) (right (expression (span (offset 332) (line 15) (column 31) (len 3)) (real "0.0")))))) (right (expression (span (offset 340) (line 15) (column 39) (len 11)) (binary (operator "<=") (left (expression (span (offset 340) (line 15) (column 39) (len 4)) (ref r3))) (right (expression (span (offset 348) (line 15) (column 47) (len 3)) (real "1.0")))))))))))) (enum-def (name "LevelEnum") (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 400) (line 20) (column 5) (len 88)) (normalized "LevelEnum provides standard probability Levels for low, medium and high risks.\n"))) (enum-value (extensions) (enum-keyword none) (visibility none) (name "low") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 501) (line 24) (column 9) (len 4)) (real "0.25"))))) (body semicolon) (span (offset 495) (line 24) (column 3) (len 11))) (enum-value (extensions) (enum-keyword none) (visibility none) (name "medium") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 518) (line 25) (column 12) (len 4)) (real "0.50"))))) (body semicolon) (span (offset 509) (line 25) (column 3) (len 14))) (enum-value (extensions) (enum-keyword none) (visibility none) (name "high") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 533) (line 26) (column 10) (len 4)) (real "0.75"))))) (body semicolon) (span (offset 526) (line 26) (column 3) (len 12))))) (attribute-def (declaration-name "RiskLevel") (short-name none) (modifiers) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (value none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 580) (line 31) (column 5) (len 114)) (normalized "RiskLevel gives the probability of a risk occurring and, optionally, the impact\nif the risk occurs.\n"))) (attribute-usage (declaration-name "probability") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 745) (line 38) (column 6) (len 51)) (normalized "The probability that a risk will occur.\n"))))) (attribute-usage (declaration-name "impact") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r5)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 854) (line 45) (column 6) (len 119)) (normalized "The impact of the risk if it occurs (with 0.0 being no impact and 1.0 being \nthe most severe impact).\n"))))))) (enum-def (name "RiskLevelEnum") (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 1034) (line 54) (column 5) (len 118)) (normalized "RiskLevelEnum enumerates standard RiskLevels for low, medium and high risks\n(without including impact).\n"))) (enum-value (extensions) (enum-keyword none) (visibility none) (name "low") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1164) (line 59) (column 9) (len 43)) (constructor (type (ref r6)) (arguments (argument (parameter (ref r7)) (value (expression (span (offset 1192) (line 59) (column 37) (len 14)) (ref r8)))))))))) (body semicolon) (span (offset 1158) (line 59) (column 3) (len 50))) (enum-value (extensions) (enum-keyword none) (visibility none) (name "medium") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1220) (line 60) (column 12) (len 46)) (constructor (type (ref r9)) (arguments (argument (parameter (ref r10)) (value (expression (span (offset 1248) (line 60) (column 40) (len 17)) (ref r11)))))))))) (body semicolon) (span (offset 1211) (line 60) (column 3) (len 56))) (enum-value (extensions) (enum-keyword none) (visibility none) (name "high") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1277) (line 61) (column 10) (len 44)) (constructor (type (ref r12)) (arguments (argument (parameter (ref r13)) (value (expression (span (offset 1305) (line 61) (column 38) (len 15)) (ref r14)))))))))) (body semicolon) (span (offset 1270) (line 61) (column 3) (len 52))))) (metadata-def (name "Risk") (abstract false) (specializes none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 1359) (line 66) (column 5) (len 128)) (normalized "Risk is used to annotate a model element with an assessment of the risk related to it\nin some typical risk areas.\n"))) (attribute-usage (declaration-name "totalRisk") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r15)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 1547) (line 73) (column 6) (len 65)) (normalized "The total risk associated with the annotated element.\n"))))) (attribute-usage (declaration-name "technicalRisk") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r16)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 1681) (line 80) (column 6) (len 84)) (normalized "The risk of unresolved technical issues regarding the annotated element.\n"))))) (attribute-usage (declaration-name "scheduleRisk") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r17)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 1833) (line 87) (column 6) (len 90)) (normalized "The risk that work on the annotated element will not be completed on schedule.\n"))))) (attribute-usage (declaration-name "costRisk") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r18)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 1987) (line 94) (column 6) (len 85)) (normalized "The risk that work on the annotated element will exceed its planned cost.\n"))))))))))
)
~~~

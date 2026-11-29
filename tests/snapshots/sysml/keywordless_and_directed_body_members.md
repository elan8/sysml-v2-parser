# META
~~~sexpr
(snapshot (type semantic) (description "Keyword-less redefinitions and directed usage members retain their declared names, targets, types and values in the action, connection, occurrence and verification body grammars."))
~~~
# SOURCE
~~~sysml
package KeywordlessMembers {
    action move {
        :>> stateSpace : CartState;
    }
    connection def Selection {
        :>> info = info1;
    }
    individual part run {
        snapshot start {
            out :>> fuelEconomy = 35 [mph];
        }
    }
    verification def VehicleMassTest {
        in massActual :> ISQ::mass;
        action collectData {
            out massMeasured :> ISQ::mass;
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "keywordless_and_directed_body_members.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package KeywordlessMembers {
    action move {
        :>> stateSpace : CartState;
    }
    connection def Selection {
        :>> info = info1;
    }
    individual part run {
        snapshot start {
            out :>> fuelEconomy = 35[mph];
        }
    }
    verification def VehicleMassTest {
        in massActual :> ISQ::mass;
        action collectData {
            out massMeasured :> ISQ::mass;
        }
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 72) (line 3) (column 26) (len 9)) (segments (segment 0 (token "CartState") (name "CartState") (separator none) (span (offset 72) (line 3) (column 26) (len 9)))))
    (reference r1 (scope relative) (span (offset 59) (line 3) (column 13) (len 10)) (segments (segment 0 (token "stateSpace") (name "stateSpace") (separator none) (span (offset 59) (line 3) (column 13) (len 10)))))
    (reference r2 (scope relative) (span (offset 132) (line 6) (column 13) (len 4)) (segments (segment 0 (token "info") (name "info") (separator none) (span (offset 132) (line 6) (column 13) (len 4)))))
    (reference r3 (scope relative) (span (offset 139) (line 6) (column 20) (len 5)) (segments (segment 0 (token "info1") (name "info1") (separator none) (span (offset 139) (line 6) (column 20) (len 5)))))
    (reference r4 (scope relative) (span (offset 223) (line 10) (column 21) (len 11)) (segments (segment 0 (token "fuelEconomy") (name "fuelEconomy") (separator none) (span (offset 223) (line 10) (column 21) (len 11)))))
    (reference r5 (scope relative) (span (offset 241) (line 10) (column 39) (len 3)) (segments (segment 0 (token "mph") (name "mph") (separator none) (span (offset 241) (line 10) (column 39) (len 3)))))
  )
  (root (package (visibility none) (name "KeywordlessMembers") (body brace (action-usage (keyword action) (name "move") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (default-reference-usage (prefix (direction none) (derived false) (variance none) (constant false)) (declaration-name none) (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r1)))) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (connection-def (name "Selection") (modifiers) (extensions) (specializes none) (body brace (default-reference-usage (prefix (direction none) (derived false) (variance none) (constant false)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r2)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 139) (line 6) (column 20) (len 5)) (ref r3))))) (body semicolon)))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual true) (portion none) (extensions)) (declaration-name "run") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (occurrence (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion snapshot) (extensions)) (declaration "start") (short-name none) (target none) (body brace (default-reference-usage (prefix (direction out) (derived false) (variance none) (constant false)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r4)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 237) (line 10) (column 35) (len 8)) (bracket (base (expression (span (offset 237) (line 10) (column 35) (len 2)) (integer 35))) (operands (sequence-list (element first (expression (span (offset 241) (line 10) (column 39) (len 3)) (ref r5)))))))))) (body semicolon)))))) (verification-case-def (name "VehicleMassTest") (modifiers) (body brace (in-out) (action-usage))))))
)
~~~

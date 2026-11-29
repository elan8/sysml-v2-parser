# META
~~~sexpr
(snapshot (type semantic) (description "Connection end usage declarations retain distinct reference and ordinary subsettings across both spellings and a multiplicity. SysML v2 clauses 8.2.2.6.5 and 8.2.2.13.1."))
~~~
# SOURCE
~~~sysml
package ConnectorEndSpecialization {
    connection def C {
        part destination;
        part allowed;
        end ref symbolic ::> destination :> allowed;
        end ref words subsets allowed references destination;
        end ref qualified : Endpoint references Paths::ends.destination [1] :> allowed;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "connection_end_reference_and_subsetting.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package ConnectorEndSpecialization {
    connection def C {
        part destination;
        part allowed;
        end ref symbolic ::> destination :> allowed;
        end ref words references destination subsets allowed;
        end ref qualified : Endpoint references Paths::ends.destination :> allowed[1];
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 137) (line 5) (column 30) (len 11)) (segments (segment 0 (token "destination") (name "destination") (separator none) (span (offset 137) (line 5) (column 30) (len 11)))))
    (reference r1 (scope relative) (span (offset 152) (line 5) (column 45) (len 7)) (segments (segment 0 (token "allowed") (name "allowed") (separator none) (span (offset 152) (line 5) (column 45) (len 7)))))
    (reference r2 (scope relative) (span (offset 210) (line 6) (column 50) (len 11)) (segments (segment 0 (token "destination") (name "destination") (separator none) (span (offset 210) (line 6) (column 50) (len 11)))))
    (reference r3 (scope relative) (span (offset 191) (line 6) (column 31) (len 7)) (segments (segment 0 (token "allowed") (name "allowed") (separator none) (span (offset 191) (line 6) (column 31) (len 7)))))
    (reference r4 (scope relative) (span (offset 251) (line 7) (column 29) (len 8)) (segments (segment 0 (token "Endpoint") (name "Endpoint") (separator none) (span (offset 251) (line 7) (column 29) (len 8)))))
    (reference r5 (scope relative) (span (offset 271) (line 7) (column 49) (len 23)) (segments (segment 0 (token "Paths") (name "Paths") (separator none) (span (offset 271) (line 7) (column 49) (len 5))) (segment 1 (token "ends") (name "ends") (separator colon-colon) (span (offset 278) (line 7) (column 56) (len 4))) (segment 2 (token "destination") (name "destination") (separator dot) (span (offset 283) (line 7) (column 61) (len 11)))))
    (reference r6 (scope relative) (span (offset 302) (line 7) (column 80) (len 7)) (segments (segment 0 (token "allowed") (name "allowed") (separator none) (span (offset 302) (line 7) (column 80) (len 7)))))
  )
  (root (package (visibility none) (name "ConnectorEndSpecialization") (body brace (connection-def (name "C") (modifiers) (extensions) (specializes none) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "destination") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "allowed") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (end (prefix (direction none) (derived false) (constant false) (variance none)) (introducer (reference (span (offset 120) (line 5) (column 13) (len 3)))) (extensions) (short-name none) (identity (declaration (name "symbolic") (span (offset 124) (line 5) (column 17) (len 8)))) (typing none) (references (relationship (kind references) (spelling operator) (target (ref r0)))) (subsets (relationship (kind subsets) (implied false) (targets (ref r1)))) (multiplicity none) (redefines none) (crosses none)) (end (prefix (direction none) (derived false) (constant false) (variance none)) (introducer (reference (span (offset 173) (line 6) (column 13) (len 3)))) (extensions) (short-name none) (identity (declaration (name "words") (span (offset 177) (line 6) (column 17) (len 5)))) (typing none) (references (relationship (kind references) (spelling keyword) (target (ref r2)))) (subsets (relationship (kind subsets) (implied false) (targets (ref r3)))) (multiplicity none) (redefines none) (crosses none)) (end (prefix (direction none) (derived false) (constant false) (variance none)) (introducer (reference (span (offset 235) (line 7) (column 13) (len 3)))) (extensions) (short-name none) (identity (declaration (name "qualified") (span (offset 239) (line 7) (column 17) (len 9)))) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (references (relationship (kind references) (spelling keyword) (target (ref r5)))) (subsets (relationship (kind subsets) (implied false) (targets (ref r6)))) (multiplicity (lower none) (upper (expression (span (offset 296) (line 7) (column 74) (len 1)) (integer 1)))) (redefines none) (crosses none)))))))
)
~~~

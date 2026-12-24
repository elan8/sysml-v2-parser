# META
~~~sexpr
(snapshot (type semantic) (description "RequirementBody reaches DefinitionBodyItem, including nested requirement definitions, port usages, allocation usages, and anonymous requirement usages; later valid siblings remain intact."))
~~~
# SOURCE
~~~sysml
package RequirementDefinitionBodyMembers {
    requirement def Outer {
        frame concern vs : VehicleSafety;
        requirement def Nested;
        requirement;
        port evidence : EvidencePort;
        allocate source to target;
        attribute 'after' : Boolean;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "requirement_definition_body_members.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package RequirementDefinitionBodyMembers {
    requirement def Outer {
        frame concern vs : VehicleSafety;
        requirement def Nested;
        requirement ;
        port evidence : EvidencePort;
        allocate source to target;
        attribute 'after' : Boolean;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 98) (line 3) (column 28) (len 13)) (segments (segment 0 (token "VehicleSafety") (name "VehicleSafety") (separator none) (span (offset 98) (line 3) (column 28) (len 13)))))
    (reference r1 (scope relative) (span (offset 190) (line 6) (column 25) (len 12)) (segments (segment 0 (token "EvidencePort") (name "EvidencePort") (separator none) (span (offset 190) (line 6) (column 25) (len 12)))))
    (reference r2 (scope relative) (span (offset 221) (line 7) (column 18) (len 6)) (segments (segment 0 (token "source") (name "source") (separator none) (span (offset 221) (line 7) (column 18) (len 6)))))
    (reference r3 (scope relative) (span (offset 231) (line 7) (column 28) (len 6)) (segments (segment 0 (token "target") (name "target") (separator none) (span (offset 231) (line 7) (column 28) (len 6)))))
  )
  (root (package (visibility none) (name "RequirementDefinitionBodyMembers") (body brace (requirement-def (name "Outer") (modifiers) (body brace (frame (concern-keyword true) (name "vs") (short-name none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (multiplicity none) (subsets none) (redefines none) (value none) (body semicolon)) (requirement-def (name "Nested") (modifiers) (body semicolon)) (requirement-usage (name none) (short-name none) (typing none) (abstract false) (variation false) none (subsets none) (redefines none) (references none) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "evidence") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r1)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (allocation-usage (name none) (short-name none) (typing none) (ends (connector-end (multiplicity none) (target (ref r2))) (connector-end (multiplicity none) (target (ref r3)))) (body semicolon)) (attribute-usage))))))
)
~~~

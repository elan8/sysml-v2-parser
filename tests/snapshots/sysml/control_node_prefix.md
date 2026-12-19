# META
~~~sexpr
(snapshot (type semantic) (description "SysML ControlNodePrefix is RefPrefix plus individual and PortionKind and UsageExtensionKeyword*, ahead of merge, decide, join and fork. A direction makes the node referential (`in fork g;`), so every slot is retained on the control node, in action definition and action usage bodies and after `then`."))
~~~
# SOURCE
~~~sysml
package ControlNodePrefixes {
    action def Act {
        fork f;
        in fork g;
        out derived join j;
        inout abstract constant merge m;
        variation individual snapshot decide d;
        timeslice #Tag fork t;
        action start;
        then in merge afterwards;
    }
    action act {
        in decide d;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "control_node_prefix.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sexpr
(stable-idempotent)
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 222) (line 8) (column 20) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 222) (line 8) (column 20) (len 3)))))
  )
  (root (package (visibility none) (name "ControlNodePrefixes") (body brace (action-def (name "Act") (modifiers) (specializes none) (body brace (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "f") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 65) (line 3) (column 15) (len 1))))) (fork (prefix (direction in) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "g") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 84) (line 4) (column 18) (len 1))))) (join (prefix (direction out) (derived true) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "j") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 112) (line 5) (column 27) (len 1))))) (merge (prefix (direction inout) (derived false) (variance abstract) (constant true) (individual false) (portion none) (extensions)) (declaration (name "m") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 153) (line 6) (column 40) (len 1))))) (decide (prefix (direction none) (derived false) (variance variation) (constant false) (individual true) (portion snapshot) (extensions)) (declaration (name "d") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 201) (line 7) (column 47) (len 1))))) (fork (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion timeslice) (extensions (ref r0))) (declaration (name "t") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 232) (line 8) (column 30) (len 1))))) (action-usage (keyword action) (name "start") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (then-control (merge (prefix (direction in) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "afterwards") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 288) (line 10) (column 33) (len 1)))))))) (action-usage (keyword action) (name "act") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (decide (prefix (direction in) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration (name "d") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body semicolon (span (span (offset 332) (line 13) (column 20) (len 1))))))))))
)
~~~

# META
~~~sexpr
(snapshot (type semantic) (description "A named dependency is a typed Dependency member of an action usage body (`action a { ... }`) and of a perform action body (`perform action p { ... }`), which reuses the action usage body parser and projection. The perform body also owns a guarded succession with a `succession` UsageDeclaration (SysML textual BNF GuardedSuccession 1180-1185). Expected DIAGNOSTICS: none. Expected AST: action `a` owns dependency `d1` and perform action `p` owns dependency `d2`, each with client A and supplier B; the guarded succession inside `p` shows its declaration name `S`, its `first` source A1, its guard, its `then` target A2 and its body attribute `branch`, as a balanced S-expression whose declaration closes before the first source."))
~~~
# SOURCE
~~~sysml
package ActionDependencies {
    part def A;
    part def B;
    action a {
        dependency d1 from A to B;
    }
    part def P {
        attribute x = 1;
        perform action p {
            dependency d2 from A to B;
            action A1;
            action A2;
            succession S first A1 if x == 0 then A2 {
                attribute branch;
            }
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_in_action_and_perform_bodies.md"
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
    (reference r0 (scope relative) (span (offset 103) (line 5) (column 28) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 103) (line 5) (column 28) (len 1)))))
    (reference r1 (scope relative) (span (offset 108) (line 5) (column 33) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 108) (line 5) (column 33) (len 1)))))
    (reference r2 (scope relative) (span (offset 217) (line 10) (column 32) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 217) (line 10) (column 32) (len 1)))))
    (reference r3 (scope relative) (span (offset 222) (line 10) (column 37) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 222) (line 10) (column 37) (len 1)))))
    (reference r4 (scope relative) (span (offset 302) (line 13) (column 32) (len 2)) (segments (segment 0 (token "A1") (name "A1") (separator none) (span (offset 302) (line 13) (column 32) (len 2)))))
    (reference r5 (scope relative) (span (offset 308) (line 13) (column 38) (len 1)) (segments (segment 0 (token "x") (name "x") (separator none) (span (offset 308) (line 13) (column 38) (len 1)))))
    (reference r6 (scope relative) (span (offset 320) (line 13) (column 50) (len 2)) (segments (segment 0 (token "A2") (name "A2") (separator none) (span (offset 320) (line 13) (column 50) (len 2)))))
  )
  (root (package (visibility none) (name "ActionDependencies") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (action-usage (keyword action) (name "a") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (dependency (identification (short-name none) (name "d1")) (clients (ref r0)) (suppliers (ref r1)) (body semicolon)))) (part-def (name "P") (modifiers) (body brace (attribute-usage (declaration-name "x") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 156) (line 8) (column 23) (len 1)) (integer 1))))) (body semicolon)) (perform (target (action (name "p") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none))) (value none) (body brace (dependency (identification (short-name none) (name "d2")) (clients (ref r2)) (suppliers (ref r3)) (body semicolon)) (action-usage (keyword action) (name "A1") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (action-usage (keyword action) (name "A2") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (guarded-succession (succession (keyword (span (offset 283) (line 13) (column 13) (len 10))) (declaration (name "S") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none))) (first (ref r4)) (if (span (offset 305) (line 13) (column 35) (len 2))) (guard (expression (span (offset 308) (line 13) (column 38) (len 6)) (binary (operator "==") (left (expression (span (offset 308) (line 13) (column 38) (len 1)) (ref r5))) (right (expression (span (offset 313) (line 13) (column 43) (len 1)) (integer 0)))))) (then (span (offset 315) (line 13) (column 45) (len 4))) (target (connector-end (multiplicity none) (target (ref r6)))) (body brace (attribute-usage (declaration-name "branch") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))))))))
)
~~~

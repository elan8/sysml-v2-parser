# META
~~~sexpr
(snapshot (type semantic) (description "A state usage without a name whose specialization stands in for it (`state :>> logic`, `state redefines logic`) in a part definition body, as part and action usages already allow (elan8/spec42#619)."))
~~~
# SOURCE
~~~sysml
package Kinds {
    private import ScalarValues::*;
    part def Base {
        part body { attribute a : Real = 0; }
        action run { attribute a : Real = 0; }
        state logic { attribute a : Real = 0; entry; then idle; state idle; }
    }
    part def ViaPart :> Base { part :>> body { attribute added : Real = 1; } }
    part def ViaAction :> Base { action :>> run { attribute added : Real = 1; } }
    part def ViaState :> Base { state :>> logic { attribute added : Real = 1; } }
    part def ViaKeyword :> Base { state redefines logic { attribute added : Real = 1; } }
    part def ViaSubset :> Base { state :> logic; }
    part def Named :> Base { state redefinesX; }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "anonymous_state_redefinition.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package Kinds {
    private import ScalarValues::*;
    part def Base {
        part body {
            attribute a : Real = 0;
        }
        action run {
            attribute a : Real = 0;
        }
        state logic {
            attribute a : Real = 0;
            entry;
            then idle;
            state idle;
        }
    }
    part def ViaPart :> Base {
        part :>> body {
            attribute added : Real = 1;
        }
    }
    part def ViaAction :> Base {
        action :>> run {
            attribute added : Real = 1;
        }
    }
    part def ViaState :> Base {
        state :>> logic {
            attribute added : Real = 1;
        }
    }
    part def ViaKeyword :> Base {
        state redefines logic {
            attribute added : Real = 1;
        }
    }
    part def ViaSubset :> Base {
        state :> logic;
    }
    part def Named :> Base {
        state redefinesX;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 35) (line 2) (column 20) (len 12)) (segments (segment 0 (token "ScalarValues") (name "ScalarValues") (separator none) (span (offset 35) (line 2) (column 20) (len 12)))))
    (reference r1 (scope relative) (span (offset 106) (line 4) (column 35) (len 4)) (segments (segment 0 (token "Real") (name "Real") (separator none) (span (offset 106) (line 4) (column 35) (len 4)))))
    (reference r2 (scope relative) (span (offset 289) (line 8) (column 41) (len 4)) (segments (segment 0 (token "body") (name "body") (separator none) (span (offset 289) (line 8) (column 41) (len 4)))))
    (reference r3 (scope relative) (span (offset 314) (line 8) (column 66) (len 4)) (segments (segment 0 (token "Real") (name "Real") (separator none) (span (offset 314) (line 8) (column 66) (len 4)))))
  )
  (root (package (visibility none) (name "Kinds") (body brace (import (visibility private) (target (span (span (offset 35) (line 2) (column 20) (len 15))) (all none) (ref r0) (shape (namespace (wildcard-suffix (span (span (offset 47) (line 2) (column 32) (len 3))) (separator (span (offset 47) (line 2) (column 32) (len 2))) (marker (span (offset 49) (line 2) (column 34) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (part-def (name "Base") (modifiers) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "body") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (attribute-usage (declaration-name "a") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r1)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 113) (line 4) (column 42) (len 1)) (integer 0))))) (body semicolon)))) (action-usage) (state-usage))) (part-def (name "ViaPart") (modifiers) (body brace (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name none) (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r2)))) (references none) (crosses none) (intersects none) (value none) (body brace (attribute-usage (declaration-name "added") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 321) (line 8) (column 73) (len 1)) (integer 1))))) (body semicolon)))))) (part-def (name "ViaAction") (modifiers) (body brace (action-usage))) (part-def (name "ViaState") (modifiers) (body brace (state-usage))) (part-def (name "ViaKeyword") (modifiers) (body brace (state-usage))) (part-def (name "ViaSubset") (modifiers) (body brace (state-usage))) (part-def (name "Named") (modifiers) (body brace (state-usage))))))
)
~~~

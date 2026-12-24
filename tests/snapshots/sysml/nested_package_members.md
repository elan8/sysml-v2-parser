# META
~~~sexpr
(snapshot (type semantic) (description "Package and library package definition members retain visibility, identification, and typed contents in action, occurrence, state, requirement, and part usage bodies."))
~~~
# SOURCE
~~~sysml
package Container {
    action def Step {
        private package <'S'> Details {
            public item data : Types::Data;
        }
        protected standard library package StepLibrary;
    }
    action step {
        protected package Details;
        public library package StepLibrary;
    }
    occurrence def Event {
        public package Details;
        private standard library package EventLibrary;
    }
    occurrence eventRecord {
        private package Details;
        protected library package RecordLibrary;
    }
    state def Mode {
        protected package Details;
        private library package ModeLibrary;
    }
    state mode {
        private package Details;
        public standard library package ModeLibrary;
    }
    requirement def Design {
        public package Details;
        protected standard library package DesignLibrary;
    }
    requirement design {
        protected package Details;
        public library package DesignLibrary;
    }
    part component {
        private package Details;
        protected library package ComponentLibrary;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "nested_package_members.md"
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
    (reference r0 (scope relative) (span (offset 113) (line 4) (column 32) (len 11)) (segments (segment 0 (token "Types") (name "Types") (separator none) (span (offset 113) (line 4) (column 32) (len 5))) (segment 1 (token "Data") (name "Data") (separator colon-colon) (span (offset 120) (line 4) (column 39) (len 4)))))
  )
  (root (package (visibility none) (name "Container") (body brace (action-def (name "Step") (modifiers) (specializes none) (body brace (package (visibility private) (name "Details") (body brace (item-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration "data") (short-name none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body semicolon)))) (library-package (visibility protected) (name "StepLibrary") (standard true) (body semicolon)))) (action-usage (keyword action) (name "step") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (package (visibility protected) (name "Details") (body semicolon)) (library-package (visibility public) (name "StepLibrary") (standard false) (body semicolon)))) (occurrence-def (name "Event") (short-name none) (modifiers) (specializes none) (body brace (package (visibility public) (name "Details") (body semicolon)) (library-package (visibility private) (name "EventLibrary") (standard true) (body semicolon)))) (occurrence (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration "eventRecord") (short-name none) (target none) (body brace (package (visibility private) (name "Details") (body semicolon)) (library-package (visibility protected) (name "RecordLibrary") (standard false) (body semicolon)))) (state-def (name "Mode") (modifiers) (body brace (package (visibility protected) (name "Details") (body semicolon)) (library-package (visibility private) (name "ModeLibrary") (standard false) (body semicolon)))) (state-usage (name "mode") (short-name none) (prefix (direction none) (derived false) (abstract false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (package (visibility private) (name "Details") (body semicolon)) (library-package (visibility public) (name "ModeLibrary") (standard true) (body semicolon)))) (requirement-def (name "Design") (modifiers) (body brace (package (visibility public) (name "Details") (body semicolon)) (library-package (visibility protected) (name "DesignLibrary") (standard true) (body semicolon)))) (requirement-usage (name "design") (short-name none) (typing none) (abstract false) (variation false) none (subsets none) (redefines none) (references none) (body brace (package (visibility protected) (name "Details") (body semicolon)) (library-package (visibility public) (name "DesignLibrary") (standard false) (body semicolon)))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "component") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (package (visibility private) (name "Details") (body semicolon)) (library-package (visibility protected) (name "ComponentLibrary") (standard false) (body semicolon)))))))
)
~~~

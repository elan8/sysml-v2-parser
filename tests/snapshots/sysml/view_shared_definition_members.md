# META
~~~sexpr
(snapshot (type semantic) (description "Both view body scopes retain the shared SysML definition and usage alternatives, including imports, packages, and prefixed members."))
~~~
# SOURCE
~~~sysml
package Documents {
    view def DetailedDocument {
        private import Model::*;
        protected package Internal;
        port def Socket;
        part def Component;
        calc def Assessment;
        action build {
            doc /* Assemble the model report. */
        }
        constraint measurement : NumericConstraint;
        requirement design : RequiredShape;
        flow transfer of Data from origin to destination;
        connection link connect source to target;
        public port endpoint : Channel;
        then [1] protected port nextEndpoint : Channel;
    }
    variation view document : DetailedDocument {
        private import Model::*;
        protected library package Contents;
        part def Section;
        port external : Socket;
        action collect;
        then action publish;
        constraint included : NumericConstraint;
        requirement retained : RequiredShape;
        flow deliver of Data from origin to destination;
        connection secondary connect source to target;
        viewpoint conformance;
        variant part alternative;
        expose Model::items::*;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "view_shared_definition_members.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package Documents {
    view def DetailedDocument {
        private import Model::*;
        protected package Internal;
        port def Socket;
        part def Component;
        calc def Assessment;
        action build {
            doc
            /* Assemble the model report. */
        }
        constraint measurement : NumericConstraint;
        requirement design : RequiredShape;
        flow transfer of Data from origin to destination;
        connection link connect source to target;
        public port endpoint : Channel;
        then [1] protected port nextEndpoint : Channel;
    }
    variation view document : DetailedDocument {
        private import Model::*;
        protected library package Contents;
        part def Section;
        port external : Socket;
        action collect;
        then action publish;
        constraint included : NumericConstraint;
        requirement retained : RequiredShape;
        flow deliver of Data from origin to destination;
        connection secondary connect source to target;
        viewpoint conformance;
        variant part alternative;
        expose Model::items::*;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 75) (line 3) (column 24) (len 5)) (segments (segment 0 (token "Model") (name "Model") (separator none) (span (offset 75) (line 3) (column 24) (len 5)))))
    (reference r1 (scope relative) (span (offset 318) (line 11) (column 34) (len 17)) (segments (segment 0 (token "NumericConstraint") (name "NumericConstraint") (separator none) (span (offset 318) (line 11) (column 34) (len 17)))))
    (reference r2 (scope relative) (span (offset 366) (line 12) (column 30) (len 13)) (segments (segment 0 (token "RequiredShape") (name "RequiredShape") (separator none) (span (offset 366) (line 12) (column 30) (len 13)))))
    (reference r3 (scope relative) (span (offset 406) (line 13) (column 26) (len 4)) (segments (segment 0 (token "Data") (name "Data") (separator none) (span (offset 406) (line 13) (column 26) (len 4)))))
    (reference r4 (scope relative) (span (offset 416) (line 13) (column 36) (len 6)) (segments (segment 0 (token "origin") (name "origin") (separator none) (span (offset 416) (line 13) (column 36) (len 6)))))
    (reference r5 (scope relative) (span (offset 426) (line 13) (column 46) (len 11)) (segments (segment 0 (token "destination") (name "destination") (separator none) (span (offset 426) (line 13) (column 46) (len 11)))))
    (reference r6 (scope relative) (span (offset 471) (line 14) (column 33) (len 6)) (segments (segment 0 (token "source") (name "source") (separator none) (span (offset 471) (line 14) (column 33) (len 6)))))
    (reference r7 (scope relative) (span (offset 481) (line 14) (column 43) (len 6)) (segments (segment 0 (token "target") (name "target") (separator none) (span (offset 481) (line 14) (column 43) (len 6)))))
    (reference r8 (scope relative) (span (offset 520) (line 15) (column 32) (len 7)) (segments (segment 0 (token "Channel") (name "Channel") (separator none) (span (offset 520) (line 15) (column 32) (len 7)))))
    (reference r9 (scope relative) (span (offset 576) (line 16) (column 48) (len 7)) (segments (segment 0 (token "Channel") (name "Channel") (separator none) (span (offset 576) (line 16) (column 48) (len 7)))))
    (reference r10 (scope relative) (span (offset 621) (line 18) (column 31) (len 16)) (segments (segment 0 (token "DetailedDocument") (name "DetailedDocument") (separator none) (span (offset 621) (line 18) (column 31) (len 16)))))
    (reference r11 (scope relative) (span (offset 663) (line 19) (column 24) (len 5)) (segments (segment 0 (token "Model") (name "Model") (separator none) (span (offset 663) (line 19) (column 24) (len 5)))))
    (reference r12 (scope relative) (span (offset 767) (line 22) (column 25) (len 6)) (segments (segment 0 (token "Socket") (name "Socket") (separator none) (span (offset 767) (line 22) (column 25) (len 6)))))
    (reference r13 (scope relative) (span (offset 858) (line 25) (column 31) (len 17)) (segments (segment 0 (token "NumericConstraint") (name "NumericConstraint") (separator none) (span (offset 858) (line 25) (column 31) (len 17)))))
    (reference r14 (scope relative) (span (offset 908) (line 26) (column 32) (len 13)) (segments (segment 0 (token "RequiredShape") (name "RequiredShape") (separator none) (span (offset 908) (line 26) (column 32) (len 13)))))
    (reference r15 (scope relative) (span (offset 947) (line 27) (column 25) (len 4)) (segments (segment 0 (token "Data") (name "Data") (separator none) (span (offset 947) (line 27) (column 25) (len 4)))))
    (reference r16 (scope relative) (span (offset 957) (line 27) (column 35) (len 6)) (segments (segment 0 (token "origin") (name "origin") (separator none) (span (offset 957) (line 27) (column 35) (len 6)))))
    (reference r17 (scope relative) (span (offset 967) (line 27) (column 45) (len 11)) (segments (segment 0 (token "destination") (name "destination") (separator none) (span (offset 967) (line 27) (column 45) (len 11)))))
    (reference r18 (scope relative) (span (offset 1017) (line 28) (column 38) (len 6)) (segments (segment 0 (token "source") (name "source") (separator none) (span (offset 1017) (line 28) (column 38) (len 6)))))
    (reference r19 (scope relative) (span (offset 1027) (line 28) (column 48) (len 6)) (segments (segment 0 (token "target") (name "target") (separator none) (span (offset 1027) (line 28) (column 48) (len 6)))))
    (reference r20 (scope relative) (span (offset 1115) (line 31) (column 16) (len 12)) (segments (segment 0 (token "Model") (name "Model") (separator none) (span (offset 1115) (line 31) (column 16) (len 5))) (segment 1 (token "items") (name "items") (separator colon-colon) (span (offset 1122) (line 31) (column 23) (len 5)))))
  )
  (root (package (visibility none) (name "Documents") (body brace (view-def (name "DetailedDocument") (short-name none) (modifiers) (specializes none) (body brace (import (visibility private) (target (span (span (offset 75) (line 3) (column 24) (len 8))) (all none) (ref r0) (shape (namespace (wildcard-suffix (span (span (offset 80) (line 3) (column 29) (len 3))) (separator (span (offset 80) (line 3) (column 29) (len 2))) (marker (span (offset 82) (line 3) (column 31) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (package (visibility protected) (name "Internal") (body semicolon)) (port-def (name "Socket") (modifiers) (specializes none) (body semicolon)) (part-def (name "Component") (modifiers) (body semicolon)) (calc-def (name "Assessment") (modifiers) (body semicolon)) (action-usage (keyword action) (name "build") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 244) (line 9) (column 19) (len 28)) (normalized "Assemble the model report. "))))) (constraint-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "measurement") (short-name none) (type (ref r1)) (multiplicity none) (subsets none) (redefines none) (body semicolon)) (requirement-usage (name "design") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (abstract false) (variation false) none (subsets none) (redefines none) (references none) (body semicolon)) (flow-usage (kind flow) (visibility none) (declaration (declared (name "transfer") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (payloads (payload (of (span (offset 403) (line 13) (column 23) (len 2))) (feature (name none) (type (ref r3)) (conjugated false) (multiplicity none)))) (endpoints (from (connector-end (multiplicity none) (target (ref r4)))) (to (connector-end (multiplicity none) (target (ref r5))))))) (body (body semicolon))) (connection-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "link") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (connect (binary (from (expression (span (offset 471) (line 14) (column 33) (len 6)) (ref r6))) (to (expression (span (offset 481) (line 14) (column 43) (len 6)) (ref r7))))) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "endpoint") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r8)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (source-succession (multiplicity (lower none) (upper (expression (span (offset 543) (line 16) (column 15) (len 1)) (integer 1)))) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "nextEndpoint") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r9)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon))))) (view (prefix (direction none) (derived false) (variance variation) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "document") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r10)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (references none) (crosses none) (redefines none) (value none) (body brace (import (visibility private) (target (span (span (offset 663) (line 19) (column 24) (len 8))) (all none) (ref r11) (shape (namespace (wildcard-suffix (span (span (offset 668) (line 19) (column 29) (len 3))) (separator (span (offset 668) (line 19) (column 29) (len 2))) (marker (span (offset 670) (line 19) (column 31) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (library-package (visibility protected) (name "Contents") (standard false) (body semicolon)) (part-def (name "Section") (modifiers) (body semicolon)) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "external") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r12)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (action-usage (keyword action) (name "collect") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (source-succession (multiplicity none) (action-usage (keyword action) (name "publish") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon))) (constraint-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "included") (short-name none) (type (ref r13)) (multiplicity none) (subsets none) (redefines none) (body semicolon)) (requirement-usage (name "retained") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r14)))) (abstract false) (variation false) none (subsets none) (redefines none) (references none) (body semicolon)) (flow-usage (kind flow) (visibility none) (declaration (declared (name "deliver") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (payloads (payload (of (span (offset 944) (line 27) (column 22) (len 2))) (feature (name none) (type (ref r15)) (conjugated false) (multiplicity none)))) (endpoints (from (connector-end (multiplicity none) (target (ref r16)))) (to (connector-end (multiplicity none) (target (ref r17))))))) (body (body semicolon))) (connection-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "secondary") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (connect (binary (from (expression (span (offset 1017) (line 28) (column 38) (len 6)) (ref r18))) (to (expression (span (offset 1027) (line 28) (column 48) (len 6)) (ref r19))))) (body semicolon)) (viewpoint-usage (name "conformance") (short-name none) (typing none) (body semicolon)) (variant-usage (target none) (usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "alternative") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon))) (body absent)) (expose (target (span (span (offset 1115) (line 31) (column 16) (len 15))) (all none) (ref r20) (shape (namespace (wildcard-suffix (span (span (offset 1127) (line 31) (column 28) (len 3))) (separator (span (offset 1127) (line 31) (column 28) (len 2))) (marker (span (offset 1129) (line 31) (column 30) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)))))))
)
~~~

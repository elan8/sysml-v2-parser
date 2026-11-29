# META
~~~sexpr
(snapshot (type recovery) (description "An incomplete ordinary subsetting and a comma list on a reference subsetting recover without swallowing a following connector end. SysML v2 clauses 8.2.2.6.5 and 8.2.2.13.1."))
~~~
# SOURCE
~~~sysml
package ConnectorEndRecovery {
    connection def C {
        end ref incomplete ::> destination :>;
        end ref list ::> destination, other;
        end ref preserved ::> destination :> allowed;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "connection_end_reference_and_subsetting_recovery.md"
    (diagnostics
      (diagnostic (code "recovered_connection_def_body_element") (severity error) (category parseerror) (span (offset 62) (line 3) (column 9) (len 47)) (message "unexpected token in connection definition body"))
      (diagnostic (code "recovery_cascade_suppressed") (severity warning) (category parseerror) (span (offset 62) (line 3) (column 9) (len 47)) (message "suppressed 1 cascading recovered diagnostic after earlier recovery errors"))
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
    (reference r0 (scope relative) (span (offset 176) (line 5) (column 31) (len 11)) (segments (segment 0 (token "destination") (name "destination") (separator none) (span (offset 176) (line 5) (column 31) (len 11)))))
    (reference r1 (scope relative) (span (offset 191) (line 5) (column 46) (len 7)) (segments (segment 0 (token "allowed") (name "allowed") (separator none) (span (offset 191) (line 5) (column 46) (len 7)))))
  )
  (root (package (visibility none) (name "ConnectorEndRecovery") (body brace (connection-def (name "C") (modifiers) (extensions) (specializes none) (body brace (malformed (code "recovered_connection_def_body_element") (found "end ref incomplete ::> destination :>;") (span (offset 62) (line 3) (column 9) (len 47))) (malformed (code "recovered_connection_def_body_element") (found "end ref list ::> destination, other;") (span (offset 109) (line 4) (column 9) (len 45))) (end (prefix (direction none) (derived false) (constant false) (variance none)) (introducer (reference (span (offset 158) (line 5) (column 13) (len 3)))) (extensions) (short-name none) (identity (declaration (name "preserved") (span (offset 162) (line 5) (column 17) (len 9)))) (typing none) (references (relationship (kind references) (spelling operator) (target (ref r0)))) (subsets (relationship (kind subsets) (implied false) (targets (ref r1)))) (multiplicity none) (redefines none) (crosses none)))))))
)
~~~

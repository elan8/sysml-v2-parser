# META
~~~sexpr
(snapshot (type recovery) (description "A SysML RelationshipBody owns annotations only, so a KerML feature member inside a dependency body in a part usage is recovered, while the annotation after it, the dependency itself and the following attribute keep their typed shape. KerML documents still accept the feature member (kerml/dependency_bodies.md)."))
~~~
# SOURCE
~~~sysml
package DependencyBodyLanguage {
    part def A;
    part def B;
    part p {
        dependency A to B {
            feature e;
            doc /* kept */
        }
        attribute ok;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "dependency_body_rejects_kerml_feature.md"
    (diagnostics
      (diagnostic (code "recovered_relationship_body_element") (severity error) (category parseerror) (span (offset 118) (line 6) (column 13) (len 23)) (message "unexpected token in relationship body"))
    )
  )
)
~~~
# FORMAT
~~~sysml
package DependencyBodyLanguage {
    part def A;
    part def B;
    part p {
        dependency from A to B {
            feature e;
            doc
            /* kept */
        }
        attribute ok;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 97) (line 5) (column 20) (len 1)) (segments (segment 0 (token "A") (name "A") (separator none) (span (offset 97) (line 5) (column 20) (len 1)))))
    (reference r1 (scope relative) (span (offset 102) (line 5) (column 25) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 102) (line 5) (column 25) (len 1)))))
  )
  (root (package (visibility none) (name "DependencyBodyLanguage") (body brace (part-def (name "A") (modifiers) (body semicolon)) (part-def (name "B") (modifiers) (body semicolon)) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "p") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (dependency (identification none) (clients (ref r0)) (suppliers (ref r1)) (body brace (malformed (code "recovered_relationship_body_element") (found "feature e;") (span (offset 118) (line 6) (column 13) (len 23))) (doc (name none) (short-name none) (locale none) (body (span (offset 147) (line 7) (column 19) (len 6)) (normalized "kept "))))) (attribute-usage (declaration-name "ok") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))))))
)
~~~

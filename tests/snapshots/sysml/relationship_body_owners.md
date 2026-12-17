# META
~~~sexpr
(snapshot (type semantic) (description "`Expose = 'expose' ( MembershipExpose | NamespaceExpose ) RelationshipBody` and the view-body `satisfy` member take the same body a dependency does. All three held a `ConnectBody` marker -- two variants, no delimiter spans -- whose brace form was skipped wholesale, so an annotating member written inside `expose ... { ... }` was discarded with no node and no diagnostic and the body re-emitted as `{}`. A dependency additionally carried the members in a second field beside the marker. All three now hold one `Body<RelationshipBodyElement>`."))
~~~
# SOURCE
~~~sysml
package RelationshipBodyOwners {
    part def Subject;
    dependency client to supplier {
        doc /* a dependency body already kept its members */
    }
    view overview {
        expose Subject {
            doc /* an expose body used to be discarded */
            comment /* and so was this */
        }
        satisfy Concern {
            rep satisfyRep language "text" /* a view-body satisfy body too */
        }
        expose Subject;
        satisfy Concern {}
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "relationship_body_owners.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package RelationshipBodyOwners {
    part def Subject;
    dependency from client to supplier {
        doc
        /* a dependency body already kept its members */
    }
    view overview {
        expose Subject {
            doc
            /* an expose body used to be discarded */
            comment
            /* and so was this */
        }
        satisfy Concern {
            rep satisfyRep language "text"
            /* a view-body satisfy body too */
        }
        expose Subject;
        satisfy Concern {
        }
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 70) (line 3) (column 16) (len 6)) (segments (segment 0 (token "client") (name "client") (separator none) (span (offset 70) (line 3) (column 16) (len 6)))))
    (reference r1 (scope relative) (span (offset 80) (line 3) (column 26) (len 8)) (segments (segment 0 (token "supplier") (name "supplier") (separator none) (span (offset 80) (line 3) (column 26) (len 8)))))
    (reference r2 (scope relative) (span (offset 193) (line 7) (column 16) (len 7)) (segments (segment 0 (token "Subject") (name "Subject") (separator none) (span (offset 193) (line 7) (column 16) (len 7)))))
    (reference r3 (scope relative) (span (offset 329) (line 11) (column 17) (len 7)) (segments (segment 0 (token "Concern") (name "Concern") (separator none) (span (offset 329) (line 11) (column 17) (len 7)))))
    (reference r4 (scope relative) (span (offset 442) (line 14) (column 16) (len 7)) (segments (segment 0 (token "Subject") (name "Subject") (separator none) (span (offset 442) (line 14) (column 16) (len 7)))))
    (reference r5 (scope relative) (span (offset 467) (line 15) (column 17) (len 7)) (segments (segment 0 (token "Concern") (name "Concern") (separator none) (span (offset 467) (line 15) (column 17) (len 7)))))
  )
  (root (package (visibility none) (name "RelationshipBodyOwners") (body brace (part-def (name "Subject") (modifiers) (body semicolon)) (dependency (identification none) (clients (ref r0)) (suppliers (ref r1)) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 105) (line 4) (column 15) (len 44)) (normalized "a dependency body already kept its members "))))) (view (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "overview") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (references none) (crosses none) (redefines none) (value none) (body brace (expose (target (span (span (offset 193) (line 7) (column 16) (len 7))) (all none) (ref r2) (shape (membership (recursive-suffix none)))) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 221) (line 8) (column 19) (len 37)) (normalized "an expose body used to be discarded "))) (comment (keyword (span (offset 273) (line 9) (column 13) (len 7))) (name none) (about) (locale none) (body (span (offset 283) (line 9) (column 23) (len 17)) (normalized "and so was this "))))) (satisfy (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (visibility none) (assert false) (negated false) (requirement (reference (ref r3))) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (references none) (redefines none) (crosses none) (value none) (by none) (body brace (textual-rep (name "satisfyRep") (language "text") (body (span (offset 384) (line 12) (column 46) (len 30)) (normalized "a view-body satisfy body too "))))) (expose (target (span (span (offset 442) (line 14) (column 16) (len 7))) (all none) (ref r4) (shape (membership (recursive-suffix none)))) (body semicolon)) (satisfy (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (visibility none) (assert false) (negated false) (requirement (reference (ref r5))) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (references none) (redefines none) (crosses none) (value none) (by none) (body brace)))))))
)
~~~

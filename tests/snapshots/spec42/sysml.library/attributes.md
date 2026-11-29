# META
~~~sexpr
(snapshot (type semantic) (description "Standard Library: Systems Library/Attributes"))
~~~
# SOURCE
~~~sysml
standard library package Attributes {
    doc /*
 * This package defines the base types for attributes and related structural elements 
 * in the SysML language.
 */

    private import Base::DataValue;
    private import Base::dataValues;

    alias AttributeValue for DataValue {
        doc /*
		 * AttributeValue is the most general type of data values that represent qualities or characteristics 
		 * of a system or part of a system. AttributeValue is the base type of all AttributeDefinitions.
		 */
    }

    alias attributeValues for dataValues {
        doc /*
		 * attributeValues is the base feature for all AttributeUsages.
		 */
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "attributes.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
standard library package Attributes {
    doc
    /*
 * This package defines the base types for attributes and related structural elements 
 * in the SysML language.
 */
    private import Base::DataValue;
    private import Base::dataValues;
    alias AttributeValue for DataValue {
        doc
        /*
		 * AttributeValue is the most general type of data values that represent qualities or characteristics 
		 * of a system or part of a system. AttributeValue is the base type of all AttributeDefinitions.
		 */
    }
    alias attributeValues for dataValues {
        doc
        /*
		 * attributeValues is the base feature for all AttributeUsages.
		 */
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 186) (line 7) (column 20) (len 15)) (segments (segment 0 (token "Base") (name "Base") (separator none) (span (offset 186) (line 7) (column 20) (len 4))) (segment 1 (token "DataValue") (name "DataValue") (separator colon-colon) (span (offset 192) (line 7) (column 26) (len 9)))))
    (reference r1 (scope relative) (span (offset 222) (line 8) (column 20) (len 16)) (segments (segment 0 (token "Base") (name "Base") (separator none) (span (offset 222) (line 8) (column 20) (len 4))) (segment 1 (token "dataValues") (name "dataValues") (separator colon-colon) (span (offset 228) (line 8) (column 26) (len 10)))))
    (reference r2 (scope relative) (span (offset 270) (line 10) (column 30) (len 9)) (segments (segment 0 (token "DataValue") (name "DataValue") (separator none) (span (offset 270) (line 10) (column 30) (len 9)))))
    (reference r3 (scope relative) (span (offset 544) (line 17) (column 31) (len 10)) (segments (segment 0 (token "dataValues") (name "dataValues") (separator none) (span (offset 544) (line 17) (column 31) (len 10)))))
  )
  (root (library-package (visibility none) (name "Attributes") (standard true) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 48) (line 2) (column 11) (len 115)) (normalized "This package defines the base types for attributes and related structural elements \nin the SysML language.\n"))) (import (visibility private) (target (span (span (offset 186) (line 7) (column 20) (len 15))) (all none) (ref r0) (shape (membership (recursive-suffix none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 222) (line 8) (column 20) (len 16))) (all none) (ref r1) (shape (membership (recursive-suffix none)))) (body semicolon)) (alias (name "AttributeValue") (target (ref r2)) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 296) (line 11) (column 15) (len 208)) (normalized "AttributeValue is the most general type of data values that represent qualities or characteristics \nof a system or part of a system. AttributeValue is the base type of all AttributeDefinitions.\n"))))) (alias (name "attributeValues") (target (ref r3)) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 571) (line 18) (column 15) (len 70)) (normalized "attributeValues is the base feature for all AttributeUsages.\n"))))))))
)
~~~

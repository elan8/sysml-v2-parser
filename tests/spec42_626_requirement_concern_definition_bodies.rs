//! Spec42 #626: `requirement`, `concern` and `satisfy` members of `occurrence def` and `item def`
//! bodies. `DefinitionBody` is one production for every definition kind (SysML BNF), and a
//! `requirement` or `concern` usage is a `NonOccurrenceUsageElement` of it, so a body that
//! admits one for `part def` admits it for these too.

use sysml_v2_parser::ast::{
    AttributeBodyElement, DefinitionBody, DefinitionBodyElement, OccurrenceBodyElement,
    PackageBody, PackageBodyElement, RootElement,
};
use sysml_v2_parser::emit::emit_sysml;
use sysml_v2_parser::parse_with_diagnostics;

const OCCURRENCE: &str = r#"package Repro {
    part def Vehicle;
    part def Driver;
    concern def Safety {
        subject v : Vehicle;
        stakeholder d : Driver;
    }
    requirement def VehicleRequirements {
        subject v : Vehicle;
        requirement braking { doc /* The vehicle shall stop within 40 m from 100 km/h. */ }
    }
    occurrence def Mission {
        part vehicle : Vehicle;
        concern safety : Safety;
        requirement vehicleRequirements : VehicleRequirements;
        satisfy vehicleRequirements.braking by vehicle;
    }
}
"#;

fn package_elements(input: &str) -> Vec<PackageBodyElement> {
    let result = parse_with_diagnostics(input);
    assert!(
        result.errors.is_empty(),
        "unexpected diagnostics: {:?}",
        result.errors
    );
    let RootElement::Package(package) = &result.document.root.elements[0].value else {
        panic!("expected a package");
    };
    let PackageBody::Brace { elements, .. } = &package.value.body else {
        panic!("expected a brace body");
    };
    elements
        .iter()
        .map(|element| element.value.clone())
        .collect()
}

#[test]
fn an_occurrence_def_body_owns_requirement_concern_and_satisfy_usages() {
    let elements = package_elements(OCCURRENCE);
    let def = elements
        .iter()
        .find_map(|element| match element {
            PackageBodyElement::OccurrenceDef(def) => Some(&def.value),
            _ => None,
        })
        .expect("occurrence def");
    let DefinitionBody::Brace { elements, .. } = &def.body else {
        panic!("expected a brace body");
    };
    let members: Vec<_> = elements
        .iter()
        .filter_map(|element| match &element.value {
            DefinitionBodyElement::OccurrenceMember(member) => Some(&member.value),
            _ => None,
        })
        .collect();
    assert!(
        matches!(members[1], OccurrenceBodyElement::ConcernUsage(_)),
        "{:?}",
        members[1]
    );
    assert!(
        matches!(members[2], OccurrenceBodyElement::RequirementUsage(_)),
        "{:?}",
        members[2]
    );
    assert!(
        matches!(members[3], OccurrenceBodyElement::Satisfy(_)),
        "{:?}",
        members[3]
    );
}

#[test]
fn an_item_def_body_owns_requirement_concern_and_satisfy_usages() {
    let source = OCCURRENCE.replace("occurrence def Mission", "item def Mission");
    let elements = package_elements(&source);
    let def = elements
        .iter()
        .find_map(|element| match element {
            PackageBodyElement::ItemDef(def) => Some(&def.value),
            _ => None,
        })
        .expect("item def");
    let sysml_v2_parser::ast::AttributeBody::Brace { elements, .. } = &def.body else {
        panic!("expected a brace body");
    };
    let members: Vec<_> = elements.iter().map(|element| &element.value).collect();
    assert!(
        matches!(members[1], AttributeBodyElement::ConcernUsage(_)),
        "{:?}",
        members[1]
    );
    assert!(
        matches!(members[2], AttributeBodyElement::RequirementUsage(_)),
        "{:?}",
        members[2]
    );
    assert!(
        matches!(members[3], AttributeBodyElement::Satisfy(_)),
        "{:?}",
        members[3]
    );
}

#[test]
fn the_new_members_survive_emit_and_reparse() {
    for source in [
        OCCURRENCE.to_owned(),
        OCCURRENCE.replace("occurrence def Mission", "item def Mission"),
    ] {
        let first = parse_with_diagnostics(&source);
        assert!(first.errors.is_empty(), "{:?}", first.errors);
        let emitted = emit_sysml(&first.document).expect("emit");
        let second = parse_with_diagnostics(&emitted);
        assert!(
            second.errors.is_empty(),
            "reparse of:\n{emitted}\n{:?}",
            second.errors
        );
        let again = emit_sysml(&second.document).expect("emit again");
        assert_eq!(emitted, again, "emit is not stable");
        for needle in [
            "concern safety : Safety",
            "requirement vehicleRequirements",
            "satisfy",
        ] {
            assert!(emitted.contains(needle), "{needle} lost in:\n{emitted}");
        }
    }
}

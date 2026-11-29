//! View / calc / constraint emission.

use super::behavior::emit_inout_decl;
use super::expr::{emit_expression, emit_feature_value};
use super::root::emit_identification;
use super::structure::{
    emit_definition_prefix, emit_multiplicity, emit_multiplicity_modifiers, emit_subsetting_clause,
    emit_typing_clause,
};
use super::writer::{emit_visibility, EmitWriter};
use super::EmitError;
use crate::ast::{
    AssertConstraintMember, CalcDef, CalcDefBody, CalcDefBodyElement, CalcUsage, ConstraintDef,
    ConstraintDefBody, ConstraintDefBodyElement, ConstraintUsage, ReturnDecl,
};

pub(crate) fn emit_constraint_def(
    w: &mut EmitWriter<'_>,
    path: &str,
    def: &ConstraintDef,
) -> Result<(), EmitError> {
    emit_visibility(w, def.membership.visibility);
    emit_definition_prefix(w, def.definition_prefix.as_ref());
    if def.is_individual {
        w.push_str("individual ");
    }
    w.push_str("constraint def ");
    emit_identification(w, &def.identification)?;
    if let Some(spec) = &def.specializes {
        emit_typing_clause(w, &spec.value)?;
    }
    emit_constraint_body(w, path, &def.body)
}

pub(crate) fn emit_constraint_usage(
    w: &mut EmitWriter<'_>,
    path: &str,
    usage: &ConstraintUsage,
) -> Result<(), EmitError> {
    emit_visibility(w, usage.membership.visibility);
    // `ConstraintUsage = OccurrenceUsagePrefix 'constraint' …`: the same typed prefix boundary
    // the other migrated families stream through.
    crate::emit::structure::emit_occurrence_usage_prefix(w, path, &usage.prefix)?;
    // No trailing space for the anonymous body-only form (`constraint { ... }`, spec42
    // Gap 49a): the body emits its own leading space.
    w.push_str("constraint");
    if let Some(short_name) = usage.short_name {
        w.push_str(" <");
        w.push_declaration_name(&format!("{path}/short_name"), short_name)?;
        w.push_char('>');
    }
    if let Some(name) = usage.name {
        w.push_char(' ');
        w.push_declaration_name(&format!("{path}/name"), name)?;
    }
    if let Some(typing) = &usage.typing {
        super::structure::emit_typing_clause(w, &typing.value)?;
    }
    if let Some(multiplicity) = &usage.multiplicity {
        super::structure::emit_multiplicity(w, &multiplicity.value)?;
    }
    if let Some(subsets) = &usage.subsets {
        super::structure::emit_subsetting_clause(w, &subsets.value)?;
    }
    if let Some(redefines) = &usage.redefines {
        super::structure::emit_subsetting_clause(w, &redefines.value)?;
    }
    if let Some(references) = &usage.references {
        super::structure::emit_subsetting_clause(w, &references.value)?;
    }
    emit_constraint_body(w, path, &usage.body)
}

pub(crate) fn emit_constraint_body(
    w: &mut EmitWriter<'_>,
    path: &str,
    body: &ConstraintDefBody,
) -> Result<(), EmitError> {
    match body {
        ConstraintDefBody::Semicolon { .. } => {
            w.push_char(';');
            Ok(())
        }
        ConstraintDefBody::Brace {
            elements, close, ..
        } => {
            w.push_str(" {");
            w.newline();
            w.indent();
            for (i, el) in elements.iter().enumerate() {
                emit_constraint_body_element(w, &format!("{path}/body[{i}]"), &el.value)?;
                w.newline();
            }
            w.dedent();
            w.push_body_close(close);
            Ok(())
        }
    }
}

pub(crate) fn emit_constraint_body_element(
    w: &mut EmitWriter<'_>,
    path: &str,
    el: &ConstraintDefBodyElement,
) -> Result<(), EmitError> {
    match el {
        ConstraintDefBodyElement::Error(error) => w.push_recovery_span(path, &error.span),
        ConstraintDefBodyElement::Annotating(member) => {
            super::root::emit_annotating_member(w, path, member)
        }
        ConstraintDefBodyElement::MetadataKeywordUsage(usage) => {
            super::structure::emit_metadata_keyword_usage(w, path, &usage.value)
        }
        ConstraintDefBodyElement::AliasDef(alias) => {
            super::structure::emit_alias_def(w, path, &alias.value)
        }
        ConstraintDefBodyElement::InOutDecl(d) => emit_inout_decl(w, path, &d.value),
        ConstraintDefBodyElement::Expression(e) => emit_expression(w, &e.value),
        ConstraintDefBodyElement::ReturnExpression(e) => {
            w.push_str("return ");
            emit_expression(w, &e.value)?;
            w.push_char(';');
            Ok(())
        }
        ConstraintDefBodyElement::Constraint(c) => emit_constraint_usage(w, path, &c.value),
        ConstraintDefBodyElement::FeatureDecl(declaration) => {
            super::structure::emit_default_reference_usage(w, path, &declaration.value)
        }
        ConstraintDefBodyElement::RequireConstraint(require) => {
            super::requirement::emit_require_constraint(w, path, &require.value)
        }
        ConstraintDefBodyElement::PartUsage(p) => {
            super::structure::emit_part_usage(w, path, &p.value)
        }
        // The same `ReturnParameterMember` emitter the calculation scope uses; both scopes end
        // in the one `CalculationBody`.
        ConstraintDefBodyElement::ReturnDecl(r) => emit_return_decl(w, &r.value),
        ConstraintDefBodyElement::ActionMember(n) => {
            super::behavior::emit_action_def_body_element(w, path, &n.value)
        }
        ConstraintDefBodyElement::AttributeUsage(a) => {
            // Keyword-less `:>> target = …` inside `require name { … }` (validation `10c`).
            if a.value.redefines.is_some()
                && a.value.subsets.is_none()
                && a.value.references.is_none()
                && a.value.direction.is_none()
                && !a.value.is_end
                && a.value.short_name.is_none()
                && a.value.name.is_none()
            {
                super::requirement::emit_redefinition_attribute_binding(w, path, &a.value)
            } else {
                super::structure::emit_attribute_usage(w, path, &a.value)
            }
        }
    }
}

pub(crate) fn emit_calc_def(
    w: &mut EmitWriter<'_>,
    path: &str,
    def: &CalcDef,
) -> Result<(), EmitError> {
    emit_visibility(w, def.membership.visibility);
    emit_definition_prefix(w, def.definition_prefix.as_ref());
    if def.is_individual {
        w.push_str("individual ");
    }
    w.push_str("calc def ");
    emit_identification(w, &def.identification)?;
    if let Some(spec) = &def.specializes {
        super::structure::emit_typing_clause(w, &spec.value)?;
    }
    emit_calc_body(w, path, &def.body)
}

pub(crate) fn emit_calc_usage(
    w: &mut EmitWriter<'_>,
    path: &str,
    usage: &CalcUsage,
) -> Result<(), EmitError> {
    emit_visibility(w, usage.membership.visibility);
    // `CalculationUsage = OccurrenceUsagePrefix 'calc' …`: the same typed prefix boundary the
    // other migrated families stream through.
    crate::emit::structure::emit_occurrence_usage_prefix(w, path, &usage.prefix)?;
    w.push_str("calc ");
    let leading_target = usage.redefines.as_ref().and_then(|targets| {
        (targets.len() == 1
            && usage.identification.name.is_none()
            && usage.identification.short_name.is_none())
        .then_some(targets[0])
    });
    if let Some(target) = leading_target {
        w.push_str(":>> ");
        w.push_qualified_reference(&format!("{path}/redefines[0]"), target)?;
    } else {
        emit_identification(w, &usage.identification)?;
    }
    if let Some(typing) = &usage.typing {
        super::structure::emit_typing_clause(w, &typing.value)?;
    }
    if let Some(multiplicity) = &usage.multiplicity {
        super::structure::emit_multiplicity(w, &multiplicity.value)?;
    }
    super::structure::emit_multiplicity_modifiers(w, &usage.multiplicity_modifiers);
    if leading_target.is_none() {
        if let Some(redefines) = &usage.redefines {
            w.push_str(" :>> ");
            for (index, target) in redefines.iter().copied().enumerate() {
                if index > 0 {
                    w.push_str(", ");
                }
                w.push_qualified_reference(&format!("{path}/redefines[{index}]"), target)?;
            }
        }
    }
    if let Some(subsets) = &usage.subsets {
        super::structure::emit_subsetting_clause(w, &subsets.value)?;
    }
    if let Some(references) = &usage.references {
        w.trim_trailing_space();
        super::structure::emit_subsetting_clause(w, &references.value)?;
    }
    if let Some(value) = &usage.value {
        emit_feature_value(w, value)?;
    }
    emit_calc_body(w, path, &usage.body)
}

pub(crate) fn emit_calc_body(
    w: &mut EmitWriter<'_>,
    path: &str,
    body: &CalcDefBody,
) -> Result<(), EmitError> {
    match body {
        CalcDefBody::Semicolon { .. } => {
            w.push_char(';');
            Ok(())
        }
        CalcDefBody::Brace {
            elements, close, ..
        } => {
            w.push_str(" {");
            w.newline();
            w.indent();
            for (i, el) in elements.iter().enumerate() {
                emit_calc_body_element(w, &format!("{path}/body[{i}]"), &el.value)?;
                w.newline();
            }
            w.dedent();
            w.push_body_close(close);
            Ok(())
        }
    }
}

pub(crate) fn emit_calc_body_element(
    w: &mut EmitWriter<'_>,
    path: &str,
    el: &CalcDefBodyElement,
) -> Result<(), EmitError> {
    match el {
        CalcDefBodyElement::Error(error) => w.push_recovery_span(path, &error.span),
        CalcDefBodyElement::Annotating(member) => {
            super::root::emit_annotating_member(w, path, member)
        }
        CalcDefBodyElement::MetadataKeywordUsage(usage) => {
            super::structure::emit_metadata_keyword_usage(w, path, &usage.value)
        }
        CalcDefBodyElement::Package(member) => {
            super::root::emit_package(w, path, &member.package.value)
        }
        CalcDefBodyElement::LibraryPackage(member) => {
            super::root::emit_library_package(w, path, &member.package.value)
        }
        CalcDefBodyElement::ActionMember(n) => {
            super::behavior::emit_action_def_body_element(w, path, &n.value)
        }
        CalcDefBodyElement::KermlRelationship(n) => {
            super::root::emit_kerml_relationship_decl(w, path, &n.value)
        }
        CalcDefBodyElement::ReturnDecl(r) => emit_return_decl(w, &r.value),
        CalcDefBodyElement::KermlFeature(f) => emit_kerml_feature(w, path, &f.value),
        CalcDefBodyElement::Invariant(i) => emit_kerml_invariant_member(w, path, &i.value),
        CalcDefBodyElement::Connector(c) => emit_kerml_connector_member(w, path, &c.value),
        CalcDefBodyElement::AssertConstraint(a) => emit_assert_constraint(w, path, &a.value),
        CalcDefBodyElement::KermlClassifier(k) => {
            super::root::emit_kerml_classifier_decl(w, path, &k.value)
        }
        CalcDefBodyElement::Binding(b) => emit_kerml_binding_member(w, path, &b.value),
        CalcDefBodyElement::Succession(sc) => emit_kerml_succession_member(w, path, &sc.value),
        CalcDefBodyElement::FlowUsage(f) => super::behavior::emit_flow_usage(w, path, &f.value),
        CalcDefBodyElement::Import(i) => super::root::emit_import(w, &i.value),
        CalcDefBodyElement::AliasDef(a) => super::structure::emit_alias_def(w, path, &a.value),
        CalcDefBodyElement::AttributeUsage(a) => {
            super::structure::emit_attribute_usage(w, path, &a.value)
        }
        CalcDefBodyElement::DefaultReferenceUsage(d) => {
            super::structure::emit_default_reference_usage(w, path, &d.value)
        }
        CalcDefBodyElement::CalcUsage(c) => emit_calc_usage(w, path, &c.value),
        CalcDefBodyElement::CalcDef(c) => emit_calc_def(w, path, &c.value),
        CalcDefBodyElement::PartUsage(p) => super::structure::emit_part_usage(w, path, &p.value),
        CalcDefBodyElement::Expression(e) => emit_expression(w, &e.value),
        CalcDefBodyElement::ReturnExpression(e) => {
            w.push_str("return ");
            emit_expression(w, &e.value)?;
            w.push_char(';');
            Ok(())
        }
    }
}

/// `BasicFeaturePrefix` (KerML BNF 577) as authored keywords, in the production's order.
///
/// Appends rather than writing, so callers that must not emit a trailing space can join.
fn push_basic_feature_prefix(head: &mut Vec<&str>, prefix: &crate::ast::BasicFeaturePrefix) {
    if let Some(direction) = &prefix.direction {
        head.push(match direction.value {
            crate::ast::InOut::In => "in",
            crate::ast::InOut::Out => "out",
            crate::ast::InOut::InOut => "inout",
        });
    }
    if prefix.derived_span.is_some() {
        head.push("derived");
    }
    if prefix.abstract_span.is_some() {
        head.push("abstract");
    }
    if let Some(portioning) = &prefix.portioning {
        head.push(portioning.value.keyword());
    }
    if let Some(variability) = &prefix.variability {
        head.push(variability.value.keyword());
    }
}

/// `OwnedCrossFeature = BasicFeaturePrefix FeatureDeclaration` (KerML BNF 595), the cross feature
/// between `end` and the feature keyword. Ends with a trailing space so the keyword follows.
fn emit_owned_cross_feature(
    w: &mut EmitWriter<'_>,
    cross: &crate::ast::OwnedCrossFeature,
) -> Result<(), EmitError> {
    let mut head: Vec<&str> = Vec::new();
    push_basic_feature_prefix(&mut head, &cross.prefix);
    if !head.is_empty() {
        w.push_str(&head.join(" "));
        w.push_char(' ');
    }
    if let Some(name) = cross.name {
        w.push_declaration_name("owned-cross-feature/name", name)?;
        w.push_char(' ');
    }
    if let Some(multiplicity) = &cross.multiplicity {
        emit_multiplicity(w, &multiplicity.value)?;
        w.push_char(' ');
    }
    emit_multiplicity_modifiers(w, &cross.multiplicity_modifiers);
    if let Some(subsets) = &cross.subsets {
        super::structure::emit_subsetting_clause(w, &subsets.value)?;
        w.push_char(' ');
    }
    Ok(())
}

pub(crate) fn emit_kerml_feature(
    w: &mut EmitWriter<'_>,
    path: &str,
    feature: &crate::ast::KermlFeature,
) -> Result<(), EmitError> {
    emit_visibility(w, feature.membership.visibility);
    let mut head: Vec<&str> = Vec::new();
    if feature.is_member {
        head.push("member");
    }
    // `FeaturePrefix` (KerML BNF 584), in the production's own order. Keywords go through `head`
    // rather than straight to the writer so an unkeyworded member (`portion redefines
    // portionOfLife = ...;`) cannot leave a trailing space before its `redefines` clause.
    let cross = match &feature.prefix.head {
        crate::ast::FeaturePrefixHead::End { prefix, cross } => {
            if prefix.constant_span.is_some() {
                head.push("const");
            }
            head.push("end");
            cross.as_ref()
        }
        crate::ast::FeaturePrefixHead::Basic(basic) => {
            push_basic_feature_prefix(&mut head, basic);
            None
        }
    };
    // The owned cross feature is a declaration, not a keyword, so the prefix words flush first.
    if let Some(cross) = cross {
        w.push_str(&head.join(" "));
        w.push_char(' ');
        head.clear();
        emit_owned_cross_feature(w, &cross.value)?;
    }
    // `( ownedRelationship += PrefixMetadataMember )*` trails the choice (KerML BNF 584). Each is
    // a reference, not a keyword, so these flush too.
    if !feature.prefix.metadata_keywords.is_empty() {
        if !head.is_empty() {
            w.push_str(&head.join(" "));
            w.push_char(' ');
            head.clear();
        }
        for (index, keyword) in feature.prefix.metadata_keywords.iter().enumerate() {
            w.push_char('#');
            w.push_qualified_reference(
                &format!("{path}/prefix/metadata[{index}]"),
                keyword.value.annotation,
            )?;
            w.push_char(' ');
        }
    }
    if let Some(kind) = &feature.kind {
        head.push(kind.value.as_str());
    }
    if feature.is_all {
        head.push("all");
    }
    w.push_str(&head.join(" "));
    if feature.short_name.is_some() {
        if !head.is_empty() {
            w.push_char(' ');
        }
        w.push_short_name_prefix(&format!("{path}/short_name"), feature.short_name)?;
        if feature.name.is_none() {
            w.trim_trailing_space();
        }
    }
    if let Some(name) = feature.name {
        if !head.is_empty() && feature.short_name.is_none() {
            w.push_char(' ');
        }
        w.push_declaration_name(&format!("{path}/name"), name)?;
    }
    if head.is_empty() && feature.name.is_none() && feature.short_name.is_none() {
        w.begin_anonymous_declaration();
    }
    emit_feature_specializations(w, &feature.specializations)?;
    if let Some(multiplicity) = &feature.multiplicity {
        emit_multiplicity(w, &multiplicity.value)?;
    }
    emit_multiplicity_modifiers(w, &feature.multiplicity_modifiers);
    if let Some(conjugation) = &feature.conjugates {
        w.push_str(match conjugation.value.spelling {
            crate::ast::ConjugationSpelling::Keyword => " conjugates ",
            crate::ast::ConjugationSpelling::Operator => " ~ ",
        });
        w.push_qualified_reference(&format!("{path}/conjugates"), conjugation.value.target)?;
    }
    for (index, part) in feature.relationship_parts.iter().enumerate() {
        emit_feature_relationship_part(w, &format!("{path}/relationship[{index}]"), &part.value)?;
    }
    if let Some(value) = &feature.value {
        emit_feature_value(w, value)?;
    }
    emit_calc_body(w, path, &feature.body)
}

/// Emit ordered KerML `FeatureSpecialization` alternatives, each with its authored spelling.
pub(crate) fn emit_feature_specializations(
    w: &mut EmitWriter<'_>,
    specializations: &[crate::ast::FeatureSpecialization],
) -> Result<(), EmitError> {
    for specialization in specializations {
        match specialization {
            crate::ast::FeatureSpecialization::Typing(typing) => {
                emit_typing_clause(w, &typing.value)?
            }
            crate::ast::FeatureSpecialization::Subsetting {
                relationship,
                value,
            } => {
                emit_subsetting_clause(w, &relationship.value)?;
                if let Some(value) = value {
                    w.push_str(" = ");
                    emit_expression(w, &value.value)?;
                }
            }
            crate::ast::FeatureSpecialization::ReferenceSubsetting(relationship)
            | crate::ast::FeatureSpecialization::CrossSubsetting(relationship)
            | crate::ast::FeatureSpecialization::Redefinition(relationship) => {
                emit_subsetting_clause(w, &relationship.value)?
            }
        }
    }
    Ok(())
}

fn emit_feature_relationship_part(
    w: &mut EmitWriter<'_>,
    path: &str,
    part: &crate::ast::FeatureRelationshipPart,
) -> Result<(), EmitError> {
    match part {
        crate::ast::FeatureRelationshipPart::TypeRelationship(relationship) => {
            w.push_char(' ');
            w.push_str(relationship.value.keyword.as_str());
            w.push_char(' ');
            for (index, target) in relationship.value.targets.iter().copied().enumerate() {
                if index > 0 {
                    w.push_str(", ");
                }
                w.push_qualified_reference(&format!("{path}/target[{index}]"), target)?;
            }
        }
        crate::ast::FeatureRelationshipPart::Chaining { target } => {
            w.push_str(" chains ");
            w.push_qualified_reference(&format!("{path}/target"), *target)?;
        }
        crate::ast::FeatureRelationshipPart::Inverting { target } => {
            w.push_str(" inverse of ");
            w.push_qualified_reference(&format!("{path}/target"), *target)?;
        }
        crate::ast::FeatureRelationshipPart::TypeFeaturing(featuring) => {
            w.push_str(" featured by ");
            for (index, target) in featuring.value.targets.iter().copied().enumerate() {
                if index > 0 {
                    w.push_str(", ");
                }
                w.push_qualified_reference(&format!("{path}/target[{index}]"), target)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn emit_kerml_invariant_member(
    w: &mut EmitWriter<'_>,
    path: &str,
    invariant: &crate::ast::KermlInvariantMember,
) -> Result<(), EmitError> {
    emit_visibility(w, invariant.membership.visibility);
    w.push_str("inv");
    if invariant.is_negated {
        w.push_str(" false");
    } else if invariant.is_true {
        w.push_str(" true");
    }
    if let Some(name) = invariant.name {
        w.push_char(' ');
        w.push_declaration_name(&format!("{path}/name"), name)?;
    }
    emit_feature_specializations(w, &invariant.specializations)?;
    if let Some(multiplicity) = &invariant.multiplicity {
        emit_multiplicity(w, &multiplicity.value)?;
    }
    if let Some(value) = &invariant.value {
        emit_feature_value(w, value)?;
    }
    emit_calc_body(w, path, &invariant.body)
}

pub(crate) fn emit_kerml_connector_end(
    w: &mut EmitWriter<'_>,
    path: &str,
    end: &crate::ast::KermlConnectorEnd,
) -> Result<(), EmitError> {
    if let Some(multiplicity) = &end.multiplicity {
        emit_multiplicity(w, &multiplicity.value)?;
        w.push_char(' ');
    }
    w.push_qualified_reference(path, end.target)?;
    if let Some(references) = end.references {
        w.push_str(" references ");
        w.push_qualified_reference(&format!("{path}/references"), references)?;
    }
    Ok(())
}

pub(crate) fn emit_kerml_connector_member(
    w: &mut EmitWriter<'_>,
    path: &str,
    connector: &crate::ast::KermlConnectorMember,
) -> Result<(), EmitError> {
    emit_visibility(w, connector.membership.visibility);
    w.push_str("connector");
    if connector.is_all {
        w.push_str(" all");
    }
    if let Some(name) = connector.name {
        w.push_char(' ');
        w.push_declaration_name(&format!("{path}/name"), name)?;
    }
    emit_feature_specializations(w, &connector.specializations)?;
    if let Some(multiplicity) = &connector.multiplicity {
        if connector.name.is_none() && connector.specializations.is_empty() {
            // `connector [0..1] ...` -- keep the keyword and the multiplicity separated.
            w.push_char(' ');
        }
        emit_multiplicity(w, &multiplicity.value)?;
    }
    emit_multiplicity_modifiers(w, &connector.multiplicity_modifiers);
    if let (Some(from), Some(to)) = (&connector.from, &connector.to) {
        w.push_str(" from ");
        emit_kerml_connector_end(w, &format!("{path}/from"), &from.value)?;
        w.push_str(" to ");
        emit_kerml_connector_end(w, &format!("{path}/to"), &to.value)?;
    }
    emit_calc_body(w, path, &connector.body)
}

pub(crate) fn emit_kerml_binding_member(
    w: &mut EmitWriter<'_>,
    path: &str,
    binding: &crate::ast::KermlBindingMember,
) -> Result<(), EmitError> {
    emit_visibility(w, binding.membership.visibility);
    w.push_str("binding");
    if binding.all_span.is_some() {
        w.push_str(" all");
    }
    if let Some(name) = binding.name {
        w.push_char(' ');
        w.push_declaration_name(&format!("{path}/name"), name)?;
        if let Some(multiplicity) = &binding.multiplicity {
            emit_multiplicity(w, &multiplicity.value)?;
        }
    }
    if let Some(pair) = &binding.inline_ends {
        w.push_char(' ');
        if pair.value.of_span.is_some() {
            w.push_str("of ");
        }
        emit_kerml_connector_end(
            w,
            &format!("{path}/inline-ends/left"),
            &pair.value.left.value,
        )?;
        w.push_str(" = ");
        emit_kerml_connector_end(
            w,
            &format!("{path}/inline-ends/right"),
            &pair.value.right.value,
        )?;
    }
    emit_calc_body(w, path, &binding.body)
}

pub(crate) fn emit_kerml_succession_member(
    w: &mut EmitWriter<'_>,
    path: &str,
    succession: &crate::ast::KermlSuccessionMember,
) -> Result<(), EmitError> {
    emit_visibility(w, succession.membership.visibility);
    w.push_str("succession ");
    if succession.is_all {
        w.push_str("all ");
    }
    let declared = succession.name.is_some()
        || !succession.specializations.is_empty()
        || succession.multiplicity.is_some()
        || succession.multiplicity_modifiers.is_authored();
    if declared {
        w.trim_trailing_space();
        if let Some(name) = succession.name {
            w.push_char(' ');
            w.push_declaration_name(&format!("{path}/name"), name)?;
        }
        emit_feature_specializations(w, &succession.specializations)?;
        if let Some(multiplicity) = &succession.multiplicity {
            if succession.name.is_none() && succession.specializations.is_empty() {
                w.push_char(' ');
            }
            emit_multiplicity(w, &multiplicity.value)?;
        }
        emit_multiplicity_modifiers(w, &succession.multiplicity_modifiers);
        w.push_str(" first ");
    } else if succession.first_span.is_some() {
        w.push_str("first ");
    }
    emit_kerml_connector_end(w, &format!("{path}/first"), &succession.first.value)?;
    w.push_str(" then ");
    emit_kerml_connector_end(w, &format!("{path}/then"), &succession.then.value)?;
    w.push_char(';');
    Ok(())
}

pub(crate) fn emit_return_decl(w: &mut EmitWriter<'_>, ret: &ReturnDecl) -> Result<(), EmitError> {
    w.push_str("return ");
    if ret.is_redefine {
        w.push_str(":>> ");
    }
    if let Some(kind) = ret.kind_keyword {
        w.push_str(kind.as_str());
        w.push_char(' ');
    }
    w.push_short_name_prefix("calc-return/short_name", ret.short_name)?;
    let mut wrote_head = ret.short_name.is_some();
    if let Some(name) = ret.name {
        w.push_declaration_name("calc-return/name", name)?;
        wrote_head = true;
    }
    // The leading `return :>> <target>` form carries its redefinition target on `redefines`
    // (no declaration name); emit it in the same slot the name would occupy. Only the first
    // target belongs to the `:>>` head -- any further ones came from a trailing `redefines`
    // clause the caller merged in, and `return :>> a, b` is not valid syntax; matching the
    // pre-existing behaviour, extra trailing redefinition targets are not re-emitted.
    if ret.is_redefine {
        if let Some(target) = ret.redefines.as_ref().and_then(|r| r.value.target.first()) {
            w.push_qualified_reference("calc-return/redefines", *target)?;
            wrote_head = true;
        }
    }
    if let Some(type_name) = ret.type_name {
        if ret.is_subsetting {
            w.push_str(if wrote_head { " :> " } else { ":> " });
        } else {
            w.push_str(if wrote_head { " : " } else { ": " });
        }
        w.push_qualified_reference("calc-return/type", type_name)?;
    }
    if let Some(multiplicity) = &ret.multiplicity {
        emit_multiplicity(w, &multiplicity.value)?;
    }
    emit_multiplicity_modifiers(w, &ret.multiplicity_modifiers);
    if let Some(value) = &ret.value {
        emit_feature_value(w, value)?;
    }
    match &ret.body {
        CalcDefBody::Semicolon { .. } => w.push_char(';'),
        body @ CalcDefBody::Brace { .. } => emit_calc_body(w, "calc-return", body)?,
    }
    Ok(())
}

pub(crate) fn emit_assert_constraint(
    w: &mut EmitWriter<'_>,
    path: &str,
    assert: &AssertConstraintMember,
) -> Result<(), EmitError> {
    emit_visibility(w, assert.membership.visibility);
    w.push_str("assert ");
    if assert.is_negated {
        w.push_str("not ");
    }
    if let Some(target) = assert.target {
        w.push_qualified_reference(&format!("{path}/target"), target)?;
    } else {
        // No trailing space for the anonymous form (`assert constraint { ... }`) -- the body
        // emitter supplies its own leading space.
        w.push_str("constraint");
    }
    if assert.short_name.is_some() || assert.declaration_name.is_some() {
        w.push_char(' ');
    }
    w.push_short_name_prefix(&format!("{path}/short_name"), assert.short_name)?;
    if let Some(name) = assert.declaration_name {
        w.push_declaration_name(&format!("{path}/name"), name)?;
    }
    if let Some(ty) = assert.type_name {
        w.push_str(" : ");
        w.push_qualified_reference(path, ty)?;
    }
    emit_constraint_body(w, path, &assert.body)
}

pub(crate) fn emit_view_def(
    w: &mut EmitWriter<'_>,
    path: &str,
    def: &crate::ast::ViewDef,
) -> Result<(), EmitError> {
    emit_visibility(w, def.membership.visibility);
    emit_definition_prefix(w, def.definition_prefix.as_ref());
    if def.is_individual {
        w.push_str("individual ");
    }
    w.push_str("view def ");
    emit_identification(w, &def.identification)?;
    if let Some(spec) = &def.specializes {
        emit_typing_clause(w, &spec.value)?;
    }
    match &def.body {
        crate::ast::ViewDefBody::Semicolon { .. } => {
            w.push_char(';');
            Ok(())
        }
        crate::ast::ViewDefBody::Brace {
            elements, close, ..
        } => {
            w.push_str(" {");
            w.newline();
            w.indent();
            for (i, el) in elements.iter().enumerate() {
                match &el.value {
                    crate::ast::ViewDefBodyElement::ExtendedDefinition(member) => {
                        super::root::emit_extended_definition(w, path, &member.value)?;
                    }
                    crate::ast::ViewDefBodyElement::AttributeUsage(usage) => {
                        crate::emit::structure::emit_attribute_usage(w, path, &usage.value)?;
                    }
                    crate::ast::ViewDefBodyElement::ExtendedUsage(member) => {
                        super::structure::emit_extended_usage(w, path, &member.value)?;
                    }
                    crate::ast::ViewDefBodyElement::Error(error) => {
                        w.push_recovery_span(&format!("{path}/body[{i}]"), &error.span)?
                    }
                    crate::ast::ViewDefBodyElement::Unsupported(unsupported) => {
                        w.push_recovery_span(&format!("{path}/body[{i}]"), &unsupported.span)?
                    }
                    crate::ast::ViewDefBodyElement::Annotating(member) => {
                        super::root::emit_annotating_member(w, path, member)?;
                    }
                    crate::ast::ViewDefBodyElement::MetadataKeywordUsage(usage) => {
                        crate::emit::structure::emit_metadata_keyword_usage(w, path, &usage.value)?;
                    }
                    crate::ast::ViewDefBodyElement::AliasDef(alias) => {
                        crate::emit::structure::emit_alias_def(w, path, &alias.value)?;
                    }
                    crate::ast::ViewDefBodyElement::RefDecl(r) => {
                        crate::emit::structure::emit_ref_decl(w, path, &r.value)?
                    }
                    crate::ast::ViewDefBodyElement::ViewpointUsage(v) => {
                        emit_viewpoint_usage(w, path, &v.value)?
                    }
                    crate::ast::ViewDefBodyElement::ViewUsage(v) => {
                        emit_view_usage(w, &format!("{path}/body[{i}]"), &v.value)?
                    }
                    crate::ast::ViewDefBodyElement::Satisfy(s) => {
                        crate::emit::requirement::emit_satisfy(w, path, &s.value)?
                    }
                    crate::ast::ViewDefBodyElement::Filter(f) => {
                        super::root::emit_filter(w, &f.value)?;
                    }
                    crate::ast::ViewDefBodyElement::ViewRendering(r) => {
                        emit_view_rendering(w, path, &r.value)?;
                    }
                    crate::ast::ViewDefBodyElement::RenderingUsage(r) => {
                        emit_rendering_usage(w, path, &r.value)?;
                    }
                }
                w.newline();
            }
            w.dedent();
            w.push_body_close(close);
            Ok(())
        }
    }
}

pub(crate) fn emit_view_usage(
    w: &mut EmitWriter<'_>,
    path: &str,
    usage: &crate::ast::ViewUsage,
) -> Result<(), EmitError> {
    emit_visibility(w, usage.membership.visibility);
    crate::emit::structure::emit_occurrence_usage_prefix(w, path, &usage.prefix)?;
    // No trailing space for an anonymous declaration: whichever clause follows emits its own
    // leading space, so `view :>> columnView` does not come back out as `view  :>> columnView`.
    if usage.short_name.is_none() && usage.name.is_none() {
        w.push_str("view");
    } else {
        w.push_str("view ");
    }
    w.push_short_name_prefix(&format!("{path}/short_name"), usage.short_name)?;
    if let Some(name) = usage.name {
        w.push_declaration_name(&format!("{path}/name"), name)?;
    }
    // The anonymous redefinition form reads as `view :>> target[mult]`: the target stands where
    // a name would, ahead of the typing and multiplicity. Every other clause follows them.
    let target_first = usage.name.is_none() && usage.short_name.is_none();
    if target_first {
        if let Some(redefines) = &usage.redefines {
            emit_subsetting_clause(w, &redefines.value)?;
        }
    }
    if let Some(typing) = &usage.typing {
        emit_typing_clause(w, &typing.value)?;
    }
    if let Some(mult) = &usage.multiplicity {
        super::structure::emit_multiplicity(w, &mult.value)?;
    }
    emit_multiplicity_modifiers(w, &usage.multiplicity_modifiers);
    for relationship in [&usage.subsets, &usage.references, &usage.crosses]
        .into_iter()
        .flatten()
    {
        emit_subsetting_clause(w, &relationship.value)?;
    }
    if !target_first {
        if let Some(redefines) = &usage.redefines {
            emit_subsetting_clause(w, &redefines.value)?;
        }
    }
    if let Some(value) = &usage.value {
        emit_feature_value(w, value)?;
    }
    match &usage.body {
        crate::ast::ViewBody::Semicolon { .. } => {
            w.push_char(';');
            Ok(())
        }
        crate::ast::ViewBody::Brace {
            elements, close, ..
        } => {
            w.push_str(" {");
            w.newline();
            w.indent();
            for (i, el) in elements.iter().enumerate() {
                match &el.value {
                    crate::ast::ViewBodyElement::ExtendedDefinition(member) => {
                        super::root::emit_extended_definition(w, path, &member.value)?;
                    }
                    crate::ast::ViewBodyElement::AttributeUsage(usage) => {
                        crate::emit::structure::emit_attribute_usage(w, path, &usage.value)?;
                    }
                    crate::ast::ViewBodyElement::ExtendedUsage(member) => {
                        super::structure::emit_extended_usage(w, path, &member.value)?;
                    }
                    crate::ast::ViewBodyElement::Error(error) => {
                        w.push_recovery_span(&format!("{path}/body[{i}]"), &error.span)?
                    }
                    crate::ast::ViewBodyElement::Annotating(member) => {
                        super::root::emit_annotating_member(w, path, member)?;
                    }
                    crate::ast::ViewBodyElement::AliasDef(alias) => {
                        crate::emit::structure::emit_alias_def(w, path, &alias.value)?;
                    }
                    crate::ast::ViewBodyElement::RefDecl(r) => {
                        crate::emit::structure::emit_ref_decl(w, path, &r.value)?
                    }
                    crate::ast::ViewBodyElement::Filter(f) => {
                        super::root::emit_filter(w, &f.value)?;
                    }
                    crate::ast::ViewBodyElement::ViewRendering(r) => {
                        emit_view_rendering(w, path, &r.value)?;
                    }
                    crate::ast::ViewBodyElement::RenderingUsage(r) => {
                        emit_rendering_usage(w, path, &r.value)?;
                    }
                    crate::ast::ViewBodyElement::Expose(e) => {
                        w.push_str("expose ");
                        super::root::emit_import_target(
                            w,
                            &format!("{path}/body[{i}]/expose/target"),
                            &e.value.target,
                        )?;
                        super::structure::emit_relationship_body(
                            w,
                            &format!("{path}/body[{i}]"),
                            &e.value.body,
                        )?;
                    }
                    crate::ast::ViewBodyElement::ViewUsage(v) => {
                        emit_view_usage(w, &format!("{path}/body[{i}]"), &v.value)?
                    }
                    crate::ast::ViewBodyElement::Satisfy(s) => {
                        crate::emit::requirement::emit_satisfy(
                            w,
                            &format!("{path}/body[{i}]"),
                            &s.value,
                        )?;
                    }
                }
                w.newline();
            }
            w.dedent();
            w.push_body_close(close);
            Ok(())
        }
    }
}

pub(crate) fn emit_view_rendering(
    w: &mut EmitWriter<'_>,
    path: &str,
    r: &crate::ast::ViewRenderingUsage,
) -> Result<(), EmitError> {
    w.push_str("render ");
    match r.form {
        crate::ast::ViewRenderingForm::Reference(target) => {
            w.push_qualified_reference(&format!("{path}/target"), target)?;
        }
        crate::ast::ViewRenderingForm::Inline(name) => {
            w.push_str("rendering ");
            w.push_declaration_name(&format!("{path}/name"), name)?;
        }
    }
    if let Some(typing) = &r.typing {
        super::structure::emit_typing_clause(w, &typing.value)?;
    }
    if let Some(multiplicity) = &r.multiplicity {
        emit_multiplicity(w, &multiplicity.value)?;
    }
    emit_multiplicity_modifiers(w, &r.multiplicity_modifiers);
    if let Some(subsets) = &r.subsets {
        emit_subsetting_clause(w, &subsets.value)?;
    }
    if let Some(redefines) = &r.redefines {
        emit_subsetting_clause(w, &redefines.value)?;
    }
    match &r.body {
        crate::ast::RenderingUsageBody::Semicolon { .. } => {
            w.push_char(';');
            Ok(())
        }
        crate::ast::RenderingUsageBody::Brace {
            elements, close, ..
        } if elements.is_empty() => {
            w.push_empty_brace_body(close);
            Ok(())
        }
        crate::ast::RenderingUsageBody::Brace {
            elements, close, ..
        } => {
            w.push_str(" {");
            w.newline();
            w.indent();
            for (i, el) in elements.iter().enumerate() {
                match &el.value {
                    crate::ast::RenderingUsageBodyElement::ExtendedDefinition(member) => {
                        super::root::emit_extended_definition(w, path, &member.value)?;
                    }
                    crate::ast::RenderingUsageBodyElement::ExtendedUsage(member) => {
                        super::structure::emit_extended_usage(w, path, &member.value)?;
                    }
                    crate::ast::RenderingUsageBodyElement::Error(error) => {
                        w.push_recovery_span(&format!("{path}/render[{i}]"), &error.span)?
                    }
                    crate::ast::RenderingUsageBodyElement::Annotating(member) => {
                        super::root::emit_annotating_member(w, path, member)?;
                    }
                    crate::ast::RenderingUsageBodyElement::ViewUsage(v) => {
                        emit_view_usage(w, path, &v.value)?;
                    }
                    crate::ast::RenderingUsageBodyElement::Rendering(nested) => {
                        emit_rendering_usage(w, &format!("{path}/body[{i}]"), &nested.value)?;
                    }
                }
                w.newline();
            }
            w.dedent();
            w.push_body_close(close);
            Ok(())
        }
    }
}

pub(crate) fn emit_expose(
    w: &mut EmitWriter<'_>,
    path: &str,
    expose: &crate::ast::ExposeMember,
) -> Result<(), EmitError> {
    w.push_str("expose ");
    super::root::emit_import_target(w, &format!("{path}/expose/target"), &expose.target)?;
    super::structure::emit_relationship_body(w, path, &expose.body)
}

pub(crate) fn emit_viewpoint_def(
    w: &mut EmitWriter<'_>,
    path: &str,
    def: &crate::ast::ViewpointDef,
) -> Result<(), EmitError> {
    emit_visibility(w, def.membership.visibility);
    emit_definition_prefix(w, def.definition_prefix.as_ref());
    if def.is_individual {
        w.push_str("individual ");
    }
    w.push_str("viewpoint def ");
    emit_identification(w, &def.identification)?;
    if let Some(spec) = &def.specializes {
        emit_typing_clause(w, &spec.value)?;
    }
    super::requirement::emit_requirement_body_pub(w, path, &def.body)
}

pub(crate) fn emit_viewpoint_usage(
    w: &mut EmitWriter<'_>,
    path: &str,
    usage: &crate::ast::ViewpointUsage,
) -> Result<(), EmitError> {
    emit_visibility(w, usage.membership.visibility);
    w.push_str("viewpoint ");
    emit_identification(
        w,
        &crate::ast::Identification {
            short_name: usage.short_name,
            name: usage.name,
        },
    )?;
    if let Some(typing) = &usage.typing {
        super::structure::emit_typing_clause(w, &typing.value)?;
    }
    if let Some(redefines) = &usage.redefines {
        super::structure::emit_subsetting_clause(w, &redefines.value)?;
    }
    if let Some(subsets) = &usage.subsets {
        super::structure::emit_subsetting_clause(w, &subsets.value)?;
    }
    super::requirement::emit_requirement_body_pub(w, path, &usage.body)
}

pub(crate) fn emit_rendering_def(
    w: &mut EmitWriter<'_>,
    path: &str,
    def: &crate::ast::RenderingDef,
) -> Result<(), EmitError> {
    emit_visibility(w, def.membership.visibility);
    emit_definition_prefix(w, def.definition_prefix.as_ref());
    if def.is_individual {
        w.push_str("individual ");
    }
    w.push_str("rendering def ");
    emit_identification(w, &def.identification)?;
    if let Some(spec) = &def.specializes {
        emit_typing_clause(w, &spec.value)?;
    }
    match &def.body {
        crate::ast::RenderingDefBody::Semicolon { .. } => {
            w.push_char(';');
            Ok(())
        }
        crate::ast::RenderingDefBody::Brace {
            elements, close, ..
        } => {
            w.push_str(" {");
            w.newline();
            w.indent();
            for (i, el) in elements.iter().enumerate() {
                match &el.value {
                    crate::ast::RenderingDefBodyElement::ExtendedDefinition(member) => {
                        super::root::emit_extended_definition(w, path, &member.value)?;
                    }
                    crate::ast::RenderingDefBodyElement::ExtendedUsage(member) => {
                        super::structure::emit_extended_usage(w, path, &member.value)?;
                    }
                    crate::ast::RenderingDefBodyElement::Error(error) => {
                        w.push_recovery_span(&format!("{path}/body[{i}]"), &error.span)?
                    }
                    crate::ast::RenderingDefBodyElement::Unsupported(unsupported) => {
                        w.push_recovery_span(&format!("{path}/body[{i}]"), &unsupported.span)?
                    }
                    crate::ast::RenderingDefBodyElement::Annotating(member) => {
                        super::root::emit_annotating_member(w, path, member)?;
                    }
                    crate::ast::RenderingDefBodyElement::RefDecl(r) => {
                        crate::emit::structure::emit_ref_decl(w, path, &r.value)?
                    }
                    crate::ast::RenderingDefBodyElement::Filter(f) => {
                        super::root::emit_filter(w, &f.value)?;
                    }
                    crate::ast::RenderingDefBodyElement::ViewRendering(r) => {
                        emit_view_rendering(w, path, &r.value)?;
                    }
                }
                w.newline();
            }
            w.dedent();
            w.push_body_close(close);
            Ok(())
        }
    }
}

pub(crate) fn emit_rendering_usage(
    w: &mut EmitWriter<'_>,
    path: &str,
    usage: &crate::ast::RenderingUsage,
) -> Result<(), EmitError> {
    emit_visibility(w, usage.membership.visibility);
    if usage.is_abstract {
        w.push_str("abstract ");
    }
    w.push_str("rendering");
    if usage.short_name.is_some() || usage.name.is_some() {
        w.push_char(' ');
    }
    w.push_short_name_prefix(&format!("{path}/short_name"), usage.short_name)?;
    if let Some(name) = usage.name {
        w.push_declaration_name(&format!("{path}/name"), name)?;
    }
    if let Some(ty) = &usage.type_name {
        w.push_str(" : ");
        w.push_qualified_reference(&format!("{path}/type"), *ty)?;
    }
    if let Some(multiplicity) = &usage.multiplicity {
        emit_multiplicity(w, &multiplicity.value)?;
    }
    emit_multiplicity_modifiers(w, &usage.multiplicity_modifiers);
    if let Some(redefines) = &usage.redefines {
        emit_subsetting_clause(w, &redefines.value)?;
    }
    if let Some(subsets) = &usage.subsets {
        emit_subsetting_clause(w, &subsets.value)?;
    }
    if let Some(references) = &usage.references {
        super::structure::emit_subsetting_clause(w, &references.value)?;
    }
    if let Some(value) = &usage.value {
        emit_feature_value(w, value)?;
    }
    match &usage.body {
        crate::ast::RenderingUsageBody::Semicolon { .. } => {
            w.push_char(';');
            Ok(())
        }
        crate::ast::RenderingUsageBody::Brace {
            elements, close, ..
        } => {
            w.push_str(" {");
            w.newline();
            w.indent();
            for (i, el) in elements.iter().enumerate() {
                match &el.value {
                    crate::ast::RenderingUsageBodyElement::ExtendedDefinition(member) => {
                        super::root::emit_extended_definition(w, path, &member.value)?;
                    }
                    crate::ast::RenderingUsageBodyElement::ExtendedUsage(member) => {
                        super::structure::emit_extended_usage(w, path, &member.value)?;
                    }
                    crate::ast::RenderingUsageBodyElement::Error(error) => {
                        w.push_recovery_span(&format!("{path}/body[{i}]"), &error.span)?
                    }
                    crate::ast::RenderingUsageBodyElement::Annotating(member) => {
                        super::root::emit_annotating_member(w, path, member)?;
                    }
                    crate::ast::RenderingUsageBodyElement::ViewUsage(v) => {
                        emit_view_usage(w, path, &v.value)?;
                    }
                    crate::ast::RenderingUsageBodyElement::Rendering(nested) => {
                        emit_rendering_usage(w, &format!("{path}/body[{i}]"), &nested.value)?;
                    }
                }
                w.newline();
            }
            w.dedent();
            w.push_body_close(close);
            Ok(())
        }
    }
}

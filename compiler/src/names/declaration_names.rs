use crate::names::block_names::check_block;
use crate::names::declared_kind::DeclaredKind;
use crate::names::expression_names::check_expression;
use crate::names::local_kind::LocalKind;
use crate::names::module_names::receiver_type;
use crate::names::name_check::NameCheck;
use crate::names::name_kind::NameKind;
use crate::names::program_names::ProgramNames;
use crate::names::seen_names::SeenNames;
use crate::names::type_names::{check_type, check_type_path};
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::condition_set::ConditionSet;
use crate::syntax::declaration::Declaration;
use crate::syntax::declaration_kind::DeclarationKind;
use crate::syntax::enumeration::Enumeration;
use crate::syntax::function::Function;
use crate::syntax::passing_mode::PassingMode;
use crate::syntax::refinement::Refinement;
use crate::syntax::specification::Specification;
use crate::syntax::structure::Structure;

pub fn check_declaration(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    declaration: &Declaration,
) {
    match &declaration.kind {
        DeclarationKind::Constant(constant) => {
            check_declared_name(check, names, parsed, constant.name, NameKind::Constant);
            check_type(check, names, parsed, constant.declared_type);
            check_expression(check, names, parsed, constant.value);
        }
        DeclarationKind::Structure(structure) => {
            check_declared_name(check, names, parsed, structure.name, NameKind::Type);
            check_fields(check, names, parsed, structure);
        }
        DeclarationKind::Enumeration(enumeration) => {
            check_declared_name(check, names, parsed, enumeration.name, NameKind::Type);
            check_variants(check, names, parsed, enumeration);
        }
        DeclarationKind::Refinement(refinement) => {
            check_declared_name(check, names, parsed, refinement.name, NameKind::Type);
            check_refinement(check, names, parsed, refinement);
        }
        DeclarationKind::Function(function) => {
            match receiver_type(parsed, function) {
                Some(receiver) => {
                    check_method_name(check, names, parsed, function.name, &receiver);
                }
                None => {
                    check_declared_name(check, names, parsed, function.name, NameKind::Function);
                }
            }
            check_function(check, names, parsed, function);
        }
        DeclarationKind::Test(test) => {
            check_specification(check, names, parsed, test.specification.as_ref());
            check_block(check, names, parsed, &test.body);
        }
    }
}

fn check_declared_name(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    span: Span,
    kind: NameKind,
) {
    let name = parsed.source.text_of(span);
    let own_names = names.module(check.module);
    if let Some(first) = own_names.declared_as(name)
        && first.offset != span.start
    {
        let origin = match first.kind {
            DeclaredKind::Constant => "declared as a constant",
            DeclaredKind::Function => "declared as a function",
            _ => "declared as a type",
        };
        check.report_duplicate(&parsed.source, span.start, name, origin, first.offset);
        return;
    }
    if kind == NameKind::Type
        && let Some(import) = own_names.imports.get(name)
        && import.is_of_type
    {
        check.report_duplicate(&parsed.source, span.start, name, "imported", import.offset);
        return;
    }
    check.check_spelling(&parsed.source, span, kind);
}

fn check_method_name(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    span: Span,
    receiver: &str,
) {
    let name = parsed.source.text_of(span);
    let own_names = names.module(check.module);
    if let Some(types) = own_names.methods.get(name)
        && let Some(first) = types.get(receiver)
        && own_names.declared[*first].offset != span.start
    {
        let origin = format!("declared as a method of `{receiver}`");
        let first_offset = own_names.declared[*first].offset;
        check.report_duplicate(&parsed.source, span.start, name, &origin, first_offset);
        return;
    }
    check.check_spelling(&parsed.source, span, NameKind::Method);
}

fn check_fields(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    structure: &Structure,
) {
    let mut seen = SeenNames::default();
    for field in &structure.fields {
        check_part_name(check, parsed, &mut seen, field.name, NameKind::Field);
        check_type(check, names, parsed, field.declared_type);
    }
}

fn check_variants(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    enumeration: &Enumeration,
) {
    let mut seen = SeenNames::default();
    for variant in &enumeration.variants {
        check_part_name(check, parsed, &mut seen, variant.name, NameKind::Variant);
        for payload in &variant.payload {
            check_type(check, names, parsed, *payload);
        }
    }
}

fn check_part_name(
    check: &mut NameCheck,
    parsed: &ParsedSource,
    seen: &mut SeenNames,
    span: Span,
    kind: NameKind,
) {
    let name = parsed.source.text_of(span);
    let first_offset = seen.first_offset(name, span.start);
    if first_offset == span.start {
        check.check_spelling(&parsed.source, span, kind);
    } else {
        check.report_duplicate(&parsed.source, span.start, name, "declared", first_offset);
    }
}

fn check_refinement(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    refinement: &Refinement,
) {
    check_type(check, names, parsed, refinement.base);
    let first_local = check.locals.count();
    check
        .locals
        .declare("self", refinement.name.start, LocalKind::Implicit);
    check_expression(check, names, parsed, refinement.predicate);
    check.close_scope(&parsed.source, first_local);
}

fn check_function(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    function: &Function,
) {
    let first_local = check.locals.count();
    for parameter in &function.parameters {
        check_type(check, names, parsed, parameter.declared_type);
        let kind = match parameter.mode {
            PassingMode::Mutable => LocalKind::MutableParameter,
            PassingMode::ReadOnly | PassingMode::Move => LocalKind::Parameter,
        };
        check.declare_local(&parsed.source, parameter.name, kind);
    }
    if let Some(result) = function.result {
        check_type(check, names, parsed, result);
    }
    check_specification(check, names, parsed, function.specification.as_ref());
    check_block(check, names, parsed, &function.body);
    check.close_scope(&parsed.source, first_local);
}

fn check_specification(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    specification: Option<&Specification>,
) {
    let Some(specification) = specification else {
        return;
    };
    if let Some(errors) = &specification.fails {
        for error in &errors.names {
            check_type_path(check, names, parsed, &[*error]);
        }
    }
    check_conditions(check, names, parsed, specification.requires.as_ref());
    check.is_in_ensures = true;
    check_conditions(check, names, parsed, specification.ensures.as_ref());
    check.is_in_ensures = false;
}

fn check_conditions(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    conditions: Option<&ConditionSet>,
) {
    if let Some(conditions) = conditions {
        for condition in &conditions.conditions {
            check_expression(check, names, parsed, *condition);
        }
    }
}

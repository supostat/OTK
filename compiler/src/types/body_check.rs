use std::collections::BTreeSet;
use std::mem;

use crate::diagnostic_code::DiagnosticCode;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::modules::module_id::ModuleId;
use crate::modules::module_report::ModuleReport;
use crate::names::declaration_id::DeclarationId;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::condition_set::ConditionSet;
use crate::syntax::constant::Constant;
use crate::syntax::declaration::Declaration;
use crate::syntax::declaration_kind::DeclarationKind;
use crate::syntax::function::Function;
use crate::syntax::refinement::Refinement;
use crate::syntax::specification::Specification;
use crate::syntax::statement_id::StatementId;
use crate::syntax::type_id::TypeId;
use crate::types::block_check::check_block;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::constant_value::constants_in_value;
use crate::types::expected::Expected;
use crate::types::expression_check::{check_condition, check_expression};
use crate::types::function_calls::FunctionCalls;
use crate::types::program_types::ProgramTypes;
use crate::types::refinement_base::base_of_refinement;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_givers::TypeGivers;
use crate::types::type_references::type_of_reference;
use crate::types::type_text::type_text;

pub fn check_bodies(
    types: &mut ProgramTypes,
    names: &ProgramNames,
    module: ModuleId,
    parsed: &ParsedSource,
    loops_with_break: BTreeSet<StatementId>,
    report: &mut ModuleReport,
) -> Vec<DeclarationFacts> {
    let mut check = TypeCheck::of_module(module, loops_with_break);
    let mut calls = FunctionCalls::between(names.module(module).declared.len());
    let mut facts = Vec::new();
    let mut next_named = 0;
    for (index, declaration) in parsed.tree.declarations.iter().enumerate() {
        check_declaration(&mut check, types, names, parsed, declaration);
        if mem::take(&mut check.keeps_a_bare_call) {
            check_with_types_of_bare_calls(&mut check, types, names, parsed, declaration);
        }
        report.add_errors_in(index, mem::take(&mut check.errors));
        let called = mem::take(&mut check.called_functions);
        if matches!(declaration.kind, DeclarationKind::Function(_)) {
            calls.add_calls_of_function(next_named, called);
        } else {
            calls.add_calls_from_outside(called);
        }
        let mut id = None;
        if declaration.kind.name().is_some() {
            id = Some(DeclarationId {
                module,
                index: next_named,
            });
            next_named += 1;
        }
        facts.push(DeclarationFacts {
            module,
            position: index,
            id,
            body: mem::take(&mut check.facts),
        });
    }
    let unused = calls.unused_functions(names.module(module), &parsed.source);
    report.add_unused_names_of_module(unused);
    facts
}

fn check_declaration(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    declaration: &Declaration,
) {
    check.has_a_value_that_never_exists = false;
    check.givers = TypeGivers::default();
    match &declaration.kind {
        DeclarationKind::Structure(_) | DeclarationKind::Enumeration(_) => {}
        DeclarationKind::Constant(constant) => {
            check_constant(check, types, names, parsed, constant);
        }
        DeclarationKind::Refinement(refinement) => {
            check_predicate(check, types, names, parsed, refinement);
        }
        DeclarationKind::Function(function) => {
            check_function(check, types, names, parsed, function);
        }
        DeclarationKind::Test(test) => {
            let specification = test.specification.as_ref();
            check.returned_type = TypeArena::NOTHING;
            check_specification(check, types, names, parsed, specification);
            let expected = Expected::Discarded;
            check_block(check, types, names, parsed, &test.body, expected);
        }
    }
}

fn check_with_types_of_bare_calls(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    declaration: &Declaration,
) {
    let mistakes = check.count_of_mistakes();
    let errors = mem::take(&mut check.errors);
    let facts = mem::take(&mut check.facts);
    let called_functions = mem::take(&mut check.called_functions);
    check.knows_types_of_bare_calls = true;
    check_declaration(check, types, names, parsed, declaration);
    check.knows_types_of_bare_calls = false;
    if check.count_of_mistakes() > mistakes {
        check.errors = errors;
        check.facts = facts;
        check.facts.has_a_misused_bare_call = true;
        check.called_functions = called_functions;
    }
}

fn check_constant(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    constant: &Constant,
) {
    if constants_in_value(names, check.module, parsed, constant.value).is_err() {
        return;
    }
    let declared = declared_type(check, types, names, parsed, constant.declared_type);
    let expected = Expected::Type(declared);
    check_expression(check, types, names, parsed, constant.value, expected);
}

fn check_predicate(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    refinement: &Refinement,
) {
    let arena = &mut types.declared.arena;
    let base = base_of_refinement(arena, names, check.module, parsed, refinement);
    let first_local = check.locals.count();
    check.locals.declare("self", base);
    check.is_in_condition = true;
    check_condition(check, types, names, parsed, refinement.predicate);
    check.is_in_condition = false;
    check.locals.close_from(first_local);
}

fn check_function(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    function: &Function,
) {
    let first_local = check.locals.count();
    for parameter in &function.parameters {
        let parameter_type = declared_type(check, types, names, parsed, parameter.declared_type);
        let name = parsed.source.text_of(parameter.name);
        check.declare_local(names, name, parameter_type);
    }
    check.returned_type = match function.result {
        Some(result) => declared_type(check, types, names, parsed, result),
        None => TypeArena::NOTHING,
    };
    let specification = function.specification.as_ref();
    check_specification(check, types, names, parsed, specification);
    let body = &function.body;
    let left = check_block(check, types, names, parsed, body, Expected::Discarded);
    if left == TypeArena::NOTHING && check.returned_type != TypeArena::NOTHING {
        let result = type_text(&types.declared.arena, names, check.returned_type);
        let name = parsed.source.text_of(function.name);
        check.report(
            &parsed.source,
            DiagnosticCode::MissingReturn,
            body.span.end - 1,
            format!(
                "the function `{name}` can end here without a `return`: its result is `{result}`"
            ),
        );
    }
    check.locals.close_from(first_local);
}

fn declared_type(
    check: &TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: TypeId,
) -> CheckedTypeId {
    type_of_reference(&mut types.declared.arena, names, check.module, parsed, id)
}

fn check_specification(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    specification: Option<&Specification>,
) {
    let Some(specification) = specification else {
        return;
    };
    check.is_in_condition = true;
    check_conditions(check, types, names, parsed, specification.requires.as_ref());
    check.is_in_ensures = true;
    check_conditions(check, types, names, parsed, specification.ensures.as_ref());
    check.is_in_ensures = false;
    check.is_in_condition = false;
}

fn check_conditions(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    conditions: Option<&ConditionSet>,
) {
    if let Some(conditions) = conditions {
        for condition in &conditions.conditions {
            check_condition(check, types, names, parsed, *condition);
        }
    }
}

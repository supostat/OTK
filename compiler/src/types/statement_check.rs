use crate::diagnostic_code::DiagnosticCode;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::iterated::Iterated;
use crate::syntax::local_variable::LocalVariable;
use crate::syntax::statement_id::StatementId;
use crate::syntax::statement_kind::StatementKind;
use crate::types::block_check::{check_block, check_unused_value};
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::declaration_check::check_type_reference;
use crate::types::element_use::ElementUse;
use crate::types::expected::Expected;
use crate::types::expression_check::{
    check_condition, check_expression, check_value, type_of_element,
};
use crate::types::marked_type::waits_for_the_right_mark;
use crate::types::operand_pair::OperandPair;
use crate::types::operand_rule::OperandRule;
use crate::types::operator_check::type_of_operands;
use crate::types::program_types::ProgramTypes;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_text::type_text;

pub fn check_statement(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: StatementId,
) {
    match &parsed.tree.statement(id).kind {
        StatementKind::Let(variable) | StatementKind::Var(variable) => {
            check_variable(check, types, names, parsed, variable);
        }
        StatementKind::Assign { place, value } => {
            let place_type = type_of_place(check, types, names, parsed, *place);
            let expected = Expected::Type(place_type);
            check_expression(check, types, names, parsed, *value, expected);
        }
        StatementKind::While { condition, body } => {
            check_condition(check, types, names, parsed, *condition);
            check_block(check, types, names, parsed, body, Expected::Discarded);
        }
        StatementKind::For {
            name,
            iterated,
            body,
        } => {
            let item = type_of_iterated(check, types, names, parsed, *iterated);
            let first_local = check.locals.count();
            check.declare_local(names, parsed.source.text_of(*name), item);
            check_block(check, types, names, parsed, body, Expected::Discarded);
            check.locals.close_from(first_local);
        }
        StatementKind::Assert(condition) => {
            check_condition(check, types, names, parsed, *condition);
        }
        StatementKind::Expression(expression) => {
            check_unused_value(check, types, names, parsed, *expression, false);
        }
    }
}

fn check_variable(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    variable: &LocalVariable,
) {
    let variable_type = match variable.declared_type {
        Some(reference) => {
            let declared = check_type_reference(check, types, names, parsed, reference);
            let expected = Expected::Type(declared);
            check_expression(check, types, names, parsed, variable.value, expected);
            declared
        }
        None => type_of_value(check, types, names, parsed, variable.value),
    };
    let name = parsed.source.text_of(variable.name);
    check.declare_local(names, name, variable_type);
}

fn type_of_value(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    value: ExpressionId,
) -> CheckedTypeId {
    let found = check_value(check, types, names, parsed, value);
    if !waits_for_the_right_mark(check, types, parsed, value, found) {
        return found;
    }
    if types.declared.arena.is_result_of_a_needless_try(found) {
        check.facts.has_a_value_without_a_type = true;
        return found;
    }
    if check.knows_types_of_bare_calls {
        return found;
    }
    check.keeps_a_bare_call = true;
    TypeArena::UNKNOWN
}

fn type_of_place(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    place: ExpressionId,
) -> CheckedTypeId {
    match parsed.tree.expression(place).kind {
        ExpressionKind::Index { collection, index } => {
            let element_use = ElementUse::Assigned;
            type_of_element(check, types, names, parsed, collection, index, element_use)
        }
        _ => check_value(check, types, names, parsed, place),
    }
}

fn type_of_iterated(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    iterated: Iterated,
) -> CheckedTypeId {
    let collection = match iterated {
        Iterated::Collection(collection) => collection,
        Iterated::Range { from, to } => {
            let ends = OperandPair {
                rule: OperandRule::Range,
                symbol: "..",
                left: from,
                right: to,
            };
            return type_of_operands(check, types, names, parsed, ends, Expected::Value);
        }
    };
    let found = check_value(check, types, names, parsed, collection);
    let arena = &types.declared.arena;
    match arena.checked_type(found) {
        CheckedType::Unknown => return TypeArena::UNKNOWN,
        CheckedType::Vector(element) => return element,
        CheckedType::Map { key, .. } => return key,
        _ => {}
    }
    check.report(
        &parsed.source,
        DiagnosticCode::UndefinedOperation,
        parsed.tree.expression(collection).span.start,
        format!(
            "`for` goes over a `Vec`, over the keys of a `Map` or over a range `from..to`, not over `{}`",
            type_text(arena, names, found)
        ),
    );
    TypeArena::UNKNOWN
}

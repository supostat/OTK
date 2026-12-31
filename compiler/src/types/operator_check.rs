use crate::diagnostic_code::DiagnosticCode;
use crate::integer_literal::IntegerLiteral;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::binary_operator::BinaryOperator;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::literal::Literal;
use crate::syntax::unary_operator::UnaryOperator;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::expected::Expected;
use crate::types::expression_check::{check_condition, check_expression};
use crate::types::literal_check::type_of_integer;
use crate::types::operand_pair::OperandPair;
use crate::types::operand_rule::OperandRule;
use crate::types::program_types::ProgramTypes;
use crate::types::type_after_number::type_after_a_number;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_strength::{TypeStrength, strength_of_expression};
use crate::types::type_text::type_text;

pub fn type_of_logical_operator(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    operands: &[ExpressionId],
) -> CheckedTypeId {
    let mut has_an_unknown_operand = false;
    for operand in operands {
        let found = check_condition(check, types, names, parsed, *operand);
        has_an_unknown_operand |= found == TypeArena::UNKNOWN;
    }
    type_of_answer(check, types, has_an_unknown_operand)
}

fn type_of_answer(
    check: &TypeCheck,
    types: &mut ProgramTypes,
    has_an_unknown_operand: bool,
) -> CheckedTypeId {
    if has_an_unknown_operand && !check.has_a_value_that_never_exists {
        return TypeArena::UNKNOWN;
    }
    types.declared.arena.add(CheckedType::Boolean)
}

pub fn type_of_operator(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    operator: BinaryOperator,
    pair: OperandPair,
    expected: Expected,
) -> CheckedTypeId {
    if operator.is_arithmetic() {
        return type_of_operands(check, types, names, parsed, pair, expected);
    }
    let found = type_of_operands(check, types, names, parsed, pair, Expected::Value);
    type_of_answer(check, types, found == TypeArena::UNKNOWN)
}

pub fn type_of_operands(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    pair: OperandPair,
    expected: Expected,
) -> CheckedTypeId {
    let left_strength = strength_of_expression(parsed, &check.control_flow, pair.left);
    let right_strength = strength_of_expression(parsed, &check.control_flow, pair.right);
    let mut first = pair.left;
    let mut second = pair.right;
    if right_strength > left_strength {
        first = pair.right;
        second = pair.left;
    }
    let context = operand_context(types, expected, left_strength.max(right_strength));
    let found = check_expression(check, types, names, parsed, first, context);
    let found = check.value_type(found);
    let mut operand_type = found;
    if first == pair.right && left_strength == TypeStrength::Number {
        let start = parsed.tree.expression(first).span.start;
        operand_type = type_after_a_number(check, types, names, parsed, start, found);
    }
    let problem = problem_of_operands(types, names, pair, operand_type);
    let Some(message) = problem else {
        let expected_beside = Expected::Type(operand_type);
        let other = check_expression(check, types, names, parsed, second, expected_beside);
        return if other == TypeArena::UNKNOWN || operand_type != found {
            TypeArena::UNKNOWN
        } else {
            operand_type
        };
    };
    check.report(
        &parsed.source,
        DiagnosticCode::UndefinedOperation,
        parsed.tree.expression(pair.left).span.start,
        message,
    );
    check_expression(check, types, names, parsed, second, Expected::ANYTHING);
    TypeArena::UNKNOWN
}

fn operand_context(types: &ProgramTypes, expected: Expected, strength: TypeStrength) -> Expected {
    if strength == TypeStrength::Known {
        return Expected::Value;
    }
    match expected {
        Expected::Type(context) if types.declared.arena.checked_type(context).is_integer() => {
            expected
        }
        _ => Expected::Value,
    }
}

fn problem_of_operands(
    types: &ProgramTypes,
    names: &ProgramNames,
    pair: OperandPair,
    operand_type: CheckedTypeId,
) -> Option<String> {
    let arena = &types.declared.arena;
    let checked_type = arena.checked_type(operand_type);
    let is_defined = match pair.rule {
        OperandRule::Arithmetic => checked_type.has_arithmetic(),
        OperandRule::Order => checked_type.is_ordered(),
        OperandRule::Range => checked_type.is_integer(),
        OperandRule::Equality => types.part_without_equality(operand_type).is_none(),
    };
    if is_defined {
        return None;
    }
    let mut message = format!(
        "`{}` is not defined for `{}`",
        pair.symbol,
        type_text(arena, names, operand_type)
    );
    if let Some(part) = types.part_without_equality(operand_type)
        && pair.rule == OperandRule::Equality
        && part != operand_type
    {
        let part = type_text(arena, names, part);
        message.push_str(&format!(", because it holds `{part}`"));
    }
    if types.declared.without_refinement(operand_type) != checked_type {
        message.push_str(": take the value of the base type with `raw()`");
    }
    Some(message)
}

pub fn type_of_unary_operator(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: ExpressionId,
    expected: Expected,
) -> CheckedTypeId {
    let expression = parsed.tree.expression(id);
    let ExpressionKind::Unary { operator, operand } = expression.kind else {
        return TypeArena::UNKNOWN;
    };
    if operator == UnaryOperator::Not {
        return type_of_logical_operator(check, types, names, parsed, &[operand]);
    }
    let operand_expression = parsed.tree.expression(operand);
    if operand_expression.kind == ExpressionKind::Literal(Literal::Integer) {
        let literal = IntegerLiteral {
            digits: operand_expression.span,
            is_negative: true,
            offset: expression.span.start,
        };
        return type_of_integer(check, types, &parsed.source, literal, expected);
    }
    let strength = strength_of_expression(parsed, &check.control_flow, operand);
    let context = operand_context(types, expected, strength);
    let found = check_expression(check, types, names, parsed, operand, context);
    let operand_type = check.value_type(found);
    let arena = &types.declared.arena;
    if arena.checked_type(operand_type).has_arithmetic() {
        return operand_type;
    }
    let message = format!(
        "`-` is not defined for `{}`",
        type_text(arena, names, operand_type)
    );
    check.report(
        &parsed.source,
        DiagnosticCode::UndefinedOperation,
        expression.span.start,
        message,
    );
    TypeArena::UNKNOWN
}

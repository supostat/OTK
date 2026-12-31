use crate::built_in_type::BuiltInType;
use crate::diagnostic_code::DiagnosticCode;
use crate::effects::call_mark::CallMark;
use crate::effects::mark_kind::MarkKind;
use crate::effects::recorded_failure::RecordedFailure;
use crate::integer_type::IntegerType;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::binary_operator::BinaryOperator;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::types::branch_check::{type_of_if, type_of_match};
use crate::types::call_check::{type_of_attempt, type_of_bare_call, type_of_propagated_call};
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::denoted_value::value_of_denotation;
use crate::types::element_use::ElementUse;
use crate::types::expected::Expected;
use crate::types::literal_check::type_of_literal;
use crate::types::member_use::MemberUse;
use crate::types::name_denotation::{denotation_of, object_name};
use crate::types::operand_pair::OperandPair;
use crate::types::operand_rule::OperandRule;
use crate::types::operator_check::{
    type_of_logical_operator, type_of_operator, type_of_unary_operator,
};
use crate::types::option_check::{is_name_of_option_variant, type_of_option};
use crate::types::program_types::ProgramTypes;
use crate::types::struct_literal_check::type_of_struct_literal;
use crate::types::type_after_number::type_after_a_number;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_mismatch::settled_type;
use crate::types::type_strength::{follows_a_number, strength_of_expression, strongest_of};
use crate::types::type_text::type_text;

pub fn check_expression(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: ExpressionId,
    expected: Expected,
) -> CheckedTypeId {
    let found = type_of_expression(check, types, names, parsed, id, expected);
    let offset = parsed.tree.expression(id).span.start;
    settled_type(check, types, names, parsed, offset, found, expected)
}

pub fn check_value(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: ExpressionId,
) -> CheckedTypeId {
    let found = check_expression(check, types, names, parsed, id, Expected::Value);
    check.value_type(found)
}

pub fn check_condition(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: ExpressionId,
) -> CheckedTypeId {
    let boolean = types.declared.arena.add(CheckedType::Boolean);
    let expected = Expected::Type(boolean);
    check_expression(check, types, names, parsed, id, expected)
}

fn type_of_expression(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: ExpressionId,
    expected: Expected,
) -> CheckedTypeId {
    let expression = parsed.tree.expression(id);
    let span = expression.span;
    match &expression.kind {
        ExpressionKind::Literal(literal) => {
            type_of_literal(check, types, names, parsed, literal, span, expected)
        }
        ExpressionKind::Name if is_name_of_option_variant(check, parsed, id) => {
            type_of_option(check, types, names, parsed, span, None, expected)
        }
        ExpressionKind::Name | ExpressionKind::Type(_) | ExpressionKind::Member { .. } => {
            let denotation = denotation_of(check, types, names, parsed, id, MemberUse::Read);
            value_of_denotation(check, parsed, denotation, object_name(parsed, id))
        }
        ExpressionKind::Vector(elements) => {
            type_of_vector(check, types, names, parsed, elements, span, expected)
        }
        ExpressionKind::Parenthesized(inner) => {
            check_expression(check, types, names, parsed, *inner, expected)
        }
        ExpressionKind::StructLiteral { name, fields, .. } => {
            type_of_struct_literal(check, types, names, parsed, *name, fields)
        }
        ExpressionKind::Binary {
            operator: BinaryOperator::And | BinaryOperator::Or,
            left,
            right,
        } => type_of_logical_operator(check, types, names, parsed, &[*left, *right]),
        ExpressionKind::Binary {
            operator,
            left,
            right,
        } => {
            let pair = OperandPair {
                rule: OperandRule::of_operator(*operator),
                symbol: operator.symbol(),
                left: *left,
                right: *right,
            };
            type_of_operator(check, types, names, parsed, *operator, pair, expected)
        }
        ExpressionKind::Unary { .. } => {
            type_of_unary_operator(check, types, names, parsed, id, expected)
        }
        ExpressionKind::Call {
            callee, arguments, ..
        } => type_of_bare_call(check, types, names, parsed, *callee, arguments, expected),
        ExpressionKind::Index { collection, index } => {
            let element_use = ElementUse::Read;
            type_of_element(
                check,
                types,
                names,
                parsed,
                *collection,
                *index,
                element_use,
            )
        }
        ExpressionKind::Propagate(inner) => {
            let mark = CallMark {
                kind: MarkKind::Propagation,
                offset: span.end - 1,
            };
            type_of_propagated_call(check, types, names, parsed, *inner, mark, expected)
        }
        ExpressionKind::Try(inner) => {
            let mark = CallMark {
                kind: MarkKind::Try,
                offset: span.start,
            };
            type_of_attempt(check, types, names, parsed, *inner, mark, expected)
        }
        ExpressionKind::If { .. } => type_of_if(check, types, names, parsed, id, expected),
        ExpressionKind::Match { .. } => type_of_match(check, types, names, parsed, id, expected),
        ExpressionKind::Return(returned) => {
            check_returned_value(check, types, names, parsed, span, *returned);
            TypeArena::NEVER
        }
        ExpressionKind::Fail(error) => {
            let failure = RecordedFailure {
                offset: span.start,
                error: check_value(check, types, names, parsed, *error),
                is_in_condition: check.is_in_condition,
            };
            check.facts.failures.push(failure);
            TypeArena::NEVER
        }
        ExpressionKind::Break | ExpressionKind::Continue => TypeArena::NEVER,
    }
}

fn type_of_vector(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    elements: &[ExpressionId],
    span: Span,
    expected: Expected,
) -> CheckedTypeId {
    let expected_element = expected.of_first_argument(&types.declared.arena, BuiltInType::Vector);
    let mut strengths = Vec::new();
    for element in elements {
        strengths.push(strength_of_expression(
            parsed,
            &check.control_flow,
            *element,
        ));
    }
    let Some(strongest) = strongest_of(&strengths) else {
        if expected == Expected::Value {
            check.report(
                &parsed.source,
                DiagnosticCode::TypeNotInferred,
                span.start,
                String::from(
                    "nothing gives the type of this empty vector: write it, as in `let names: Vec<Str> = []`",
                ),
            );
        }
        let element = match expected_element {
            Expected::Type(element) => element,
            Expected::Value | Expected::Discarded => TypeArena::UNKNOWN,
        };
        return types.declared.arena.add(CheckedType::Vector(element));
    };
    let first = elements[strongest];
    let mut element = check_expression(check, types, names, parsed, first, expected_element);
    if expected_element == Expected::Value && follows_a_number(&strengths, strongest) {
        let start = parsed.tree.expression(first).span.start;
        element = type_after_a_number(check, types, names, parsed, start, element);
    }
    let expected_beside = expected_element.beside(&types.declared.arena, element);
    for (index, other) in elements.iter().enumerate() {
        if index != strongest {
            check_expression(check, types, names, parsed, *other, expected_beside);
        }
    }
    let element = check.value_type(element);
    types.declared.arena.add(CheckedType::Vector(element))
}

pub fn type_of_element(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    collection: ExpressionId,
    index: ExpressionId,
    element_use: ElementUse,
) -> CheckedTypeId {
    let collection_type = check_value(check, types, names, parsed, collection);
    let arena = &mut types.declared.arena;
    let position = arena.add(CheckedType::Integer(IntegerType::I64));
    let mut element = TypeArena::UNKNOWN;
    let mut index_type = TypeArena::UNKNOWN;
    let mut problem = None;
    match arena.checked_type(collection_type) {
        CheckedType::Unknown => {}
        CheckedType::Text => {
            element = arena.add(CheckedType::Integer(IntegerType::U8));
            index_type = position;
            if element_use == ElementUse::Assigned {
                problem = Some(String::from(
                    "a byte of a `Str` cannot be assigned: build a new `Str`, for example with `push_byte`",
                ));
            }
        }
        CheckedType::Vector(item) => {
            element = item;
            index_type = position;
        }
        CheckedType::Map { key, value } => {
            element = value;
            index_type = key;
        }
        CheckedType::Pool(item) => {
            element = item;
            index_type = arena.add(CheckedType::Identifier(item));
        }
        _ => {
            problem = Some(format!(
                "`[...]` is not defined for `{}`: `Str`, `Vec`, `Map` and `Pool` have it",
                type_text(arena, names, collection_type)
            ));
        }
    }
    if let Some(message) = problem {
        check.report(
            &parsed.source,
            DiagnosticCode::UndefinedOperation,
            parsed.tree.expression(collection).span.start,
            message,
        );
    }
    let expected_index = Expected::Type(index_type);
    check_expression(check, types, names, parsed, index, expected_index);
    element
}

fn check_returned_value(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    span: Span,
    returned: Option<ExpressionId>,
) {
    let expected = check.returned_type;
    let Some(returned) = returned else {
        if expected != TypeArena::NOTHING && expected != TypeArena::UNKNOWN {
            let expected_text = type_text(&types.declared.arena, names, expected);
            check.report(
                &parsed.source,
                DiagnosticCode::TypeMismatch,
                span.start,
                format!("expected `return` with a value of `{expected_text}`, found no value"),
            );
        }
        return;
    };
    if expected != TypeArena::NOTHING {
        let expected = Expected::Type(expected);
        check_expression(check, types, names, parsed, returned, expected);
        return;
    }
    check_expression(check, types, names, parsed, returned, Expected::ANYTHING);
    check.report(
        &parsed.source,
        DiagnosticCode::TypeMismatch,
        parsed.tree.expression(returned).span.start,
        String::from("nothing is returned here: the declaration names no result type"),
    );
}

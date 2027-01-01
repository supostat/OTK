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
use crate::types::compared_value::ComparedValue;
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
use crate::types::shared_type::type_shared_by;
use crate::types::struct_literal_check::type_of_struct_literal;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_mismatch::{settled_type, settled_type_of_its_own};
use crate::types::type_strength::{TypeStrength, strength_of_expression};
use crate::types::type_text::type_text;

pub fn check_expression(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: ExpressionId,
    expected: Expected,
) -> CheckedTypeId {
    let expected = if is_an_integer_beside_a_fraction(check, types, parsed, id, expected) {
        expected.without_giver()
    } else {
        expected
    };
    let found = type_of_expression(check, types, names, parsed, id, expected);
    let offset = parsed.tree.expression(id).span.start;
    if takes_its_type_from_its_parts(check, parsed, id) {
        settled_type(check, types, names, parsed, offset, found, expected)
    } else {
        settled_type_of_its_own(check, types, names, parsed, offset, found, expected)
    }
}

fn is_an_integer_beside_a_fraction(
    check: &TypeCheck,
    types: &ProgramTypes,
    parsed: &ParsedSource,
    id: ExpressionId,
    expected: Expected,
) -> bool {
    let Expected::TypeOfAValue { given, .. } = expected else {
        return false;
    };
    types.declared.arena.checked_type(given) == CheckedType::Float
        && strength_of_expression(parsed, &check.control_flow, id) == TypeStrength::Number
}

fn takes_its_type_from_its_parts(
    check: &TypeCheck,
    parsed: &ParsedSource,
    id: ExpressionId,
) -> bool {
    match parsed.tree.expression(id).kind {
        ExpressionKind::Vector(_)
        | ExpressionKind::Parenthesized(_)
        | ExpressionKind::If { .. }
        | ExpressionKind::Match { .. } => true,
        ExpressionKind::Call { callee, .. } => is_name_of_option_variant(check, parsed, callee),
        _ => is_name_of_option_variant(check, parsed, id),
    }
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
    if elements.is_empty() {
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
        let element = expected_element
            .expected_type()
            .unwrap_or(TypeArena::UNKNOWN);
        return types.declared.arena.add(CheckedType::Vector(element));
    }
    let values = Vec::from_iter(elements.iter().copied().map(ComparedValue::Expression));
    let element = type_shared_by(check, types, names, parsed, &values, expected_element);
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

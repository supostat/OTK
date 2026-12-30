use std::mem;

use crate::diagnostic_code::DiagnosticCode;
use crate::effects::call_mark::CallMark;
use crate::effects::misplaced_mark::MisplacedMark;
use crate::effects::recorded_call::RecordedCall;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::argument::Argument;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::types::argument_names::{
    check_argument_names, check_argument_without_a_name, count_before_a_wrong_name,
};
use crate::types::call_types::CallTypes;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::control_flow::never_returns;
use crate::types::denotation::Denotation;
use crate::types::denoted_value::wrong_count_message;
use crate::types::expected::Expected;
use crate::types::expression_check::{check_expression, check_value};
use crate::types::generic_function::GenericFunction;
use crate::types::name_denotation::{denotation_of_callee, object_name, signature_of_built_in};
use crate::types::operation_condition::OperationCondition;
use crate::types::option_check::{is_name_of_option_variant, type_of_option};
use crate::types::program_types::ProgramTypes;
use crate::types::signature::Signature;
use crate::types::signature_kind::SignatureKind;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_form::TypeForm;
use crate::types::type_strength::{TypeStrength, strength_of_expression};
use crate::types::type_text::type_text;

const VALUE_BEFORE_THE_CALL: &str = "old";

fn check_call(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    callee: ExpressionId,
    arguments: &[Argument],
    expected: Expected,
) -> CallTypes {
    let name = object_name(parsed, callee);
    if is_name_of_option_variant(check, parsed, callee) {
        let given = Some(arguments);
        let option = type_of_option(check, types, names, parsed, name, given, expected);
        return CallTypes::without_errors(option);
    }
    if check.is_in_ensures && parsed.source.text_of(name) == VALUE_BEFORE_THE_CALL {
        let old_value = type_of_old_value(check, types, names, parsed, name, arguments);
        return CallTypes::without_errors(old_value);
    }
    match denotation_of_callee(check, types, names, parsed, callee) {
        Denotation::Callable(signature) => {
            check_arguments(check, types, names, parsed, &signature, name, arguments);
            let mut call = CallTypes::of_signature(signature);
            if never_returns(parsed, callee) {
                call.result = TypeArena::NEVER;
            }
            call
        }
        Denotation::Generic(generic) => {
            check_generic_call(check, types, names, parsed, generic, name, arguments)
        }
        denotation => {
            check_untyped_arguments(check, types, names, parsed, arguments);
            if let Some(message) = not_callable_message(types, names, parsed, &denotation, callee) {
                check.report(
                    &parsed.source,
                    DiagnosticCode::NotCallable,
                    name.start,
                    message,
                );
            }
            CallTypes::of_unknown_callee()
        }
    }
}

fn not_callable_message(
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    denotation: &Denotation,
    callee: ExpressionId,
) -> Option<String> {
    let kind = match denotation {
        Denotation::Value(TypeArena::UNKNOWN) => return None,
        Denotation::Value(found) => {
            let text = type_text(&types.declared.arena, names, *found);
            format!("a value of the type `{text}`")
        }
        Denotation::Type(_) => String::from("a type"),
        Denotation::Module(_) => String::from("a module"),
        Denotation::Unknown | Denotation::Callable(_) | Denotation::Generic(_) => return None,
    };
    let called = match parsed.tree.expression(callee).kind {
        ExpressionKind::Name | ExpressionKind::Member { .. } => {
            let name = parsed.source.text_of(object_name(parsed, callee));
            format!("`{name}` is")
        }
        _ => String::from("this is"),
    };
    Some(format!("{called} {kind}, and only a function is called"))
}

pub fn type_of_bare_call(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    callee: ExpressionId,
    arguments: &[Argument],
    expected: Expected,
) -> CheckedTypeId {
    let call = check_call(check, types, names, parsed, callee, arguments, expected);
    record_call(check, callee, &call, None);
    let can_fail = !call.fails.is_empty();
    if can_fail && call.result == TypeArena::NOTHING && expected == Expected::Value {
        return TypeArena::UNKNOWN;
    }
    call.result
}

pub fn type_of_propagated_call(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    propagated: ExpressionId,
    mark: CallMark,
    expected: Expected,
) -> CheckedTypeId {
    let Some(call) = check_marked_call(check, types, names, parsed, propagated, mark) else {
        return TypeArena::UNKNOWN;
    };
    let arena = &types.declared.arena;
    match arena.checked_type(call.result) {
        CheckedType::Option(_) if call.fails.is_empty() && expected == Expected::Value => {
            check.facts.has_a_value_without_a_type = true;
            TypeArena::UNKNOWN
        }
        CheckedType::Option(element) if call.fails.is_empty() && !is_option(arena, expected) => {
            element
        }
        _ => call.result,
    }
}

fn is_option(arena: &TypeArena, expected: Expected) -> bool {
    match expected {
        Expected::Type(expected) => {
            matches!(arena.checked_type(expected), CheckedType::Option(_))
        }
        Expected::Value | Expected::Discarded => false,
    }
}

pub fn type_of_attempt(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    attempted: ExpressionId,
    mark: CallMark,
    expected: Expected,
) -> CheckedTypeId {
    let Some(call) = check_marked_call(check, types, names, parsed, attempted, mark) else {
        return TypeArena::UNKNOWN;
    };
    let has_a_needless_mark = call.fails.is_empty();
    let is_result_expected =
        matches!(expected, Expected::Type(_)) && expected != Expected::ANYTHING;
    if call.result == TypeArena::UNKNOWN || has_a_needless_mark && is_result_expected {
        return call.result;
    }
    types.declared.arena.add_outcome(call.result, call.fails)
}

fn check_marked_call(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    operand: ExpressionId,
    mark: CallMark,
) -> Option<CallTypes> {
    let expression = parsed.tree.expression(operand);
    let ExpressionKind::Call {
        callee, arguments, ..
    } = &expression.kind
    else {
        let is_under_another = mem::replace(&mut check.is_under_a_misplaced_mark, true);
        let found = check_expression(check, types, names, parsed, operand, Expected::ANYTHING);
        check.is_under_a_misplaced_mark = is_under_another;
        let is_name = matches!(
            expression.kind,
            ExpressionKind::Name | ExpressionKind::Member { .. }
        );
        if !is_name || found != TypeArena::UNKNOWN {
            check.facts.misplaced_marks.push(MisplacedMark {
                mark,
                operand: expression.span,
            });
        }
        return None;
    };
    let expected = Expected::Value;
    let call = check_call(check, types, names, parsed, *callee, arguments, expected);
    record_call(check, *callee, &call, Some(mark));
    Some(call)
}

fn record_call(
    check: &mut TypeCheck,
    written_callee: ExpressionId,
    call: &CallTypes,
    mark: Option<CallMark>,
) {
    check.facts.calls.push(RecordedCall {
        callee: call.callee,
        written_callee,
        result: call.result,
        fails: call.fails.clone(),
        mark,
        is_in_condition: check.is_in_condition,
        is_under_a_misplaced_mark: check.is_under_a_misplaced_mark,
    });
}

fn type_of_old_value(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    name: Span,
    arguments: &[Argument],
) -> CheckedTypeId {
    if arguments.len() != 1 {
        let count = arguments.len();
        check.report(
            &parsed.source,
            DiagnosticCode::WrongArgumentCount,
            name.start,
            format!("`{VALUE_BEFORE_THE_CALL}` takes 1 argument, not {count}"),
        );
        check_untyped_arguments(check, types, names, parsed, arguments);
        return TypeArena::UNKNOWN;
    }
    check_argument_without_a_name(check, parsed, &arguments[0]);
    let found = check_value(check, types, names, parsed, arguments[0].value);
    if types.is_copyable(found) {
        return found;
    }
    let found_text = type_text(&types.declared.arena, names, found);
    check.report(
        &parsed.source,
        DiagnosticCode::UndefinedOperation,
        name.start,
        format!(
            "`{VALUE_BEFORE_THE_CALL}` keeps a copy of a value, and a `{found_text}` is not copyable"
        ),
    );
    TypeArena::UNKNOWN
}

fn check_untyped_arguments(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    arguments: &[Argument],
) {
    for argument in arguments {
        let value = argument.value;
        check_expression(check, types, names, parsed, value, Expected::ANYTHING);
    }
}

fn check_arguments(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    signature: &Signature,
    name: Span,
    arguments: &[Argument],
) {
    let has_no_parentheses =
        signature.kind == SignatureKind::Variant && signature.parameters.is_empty();
    if has_no_parentheses || signature.parameters.len() != arguments.len() {
        check.report(
            &parsed.source,
            DiagnosticCode::WrongArgumentCount,
            name.start,
            wrong_count_message(signature, arguments.len()),
        );
        check_untyped_arguments(check, types, names, parsed, arguments);
        return;
    }
    check_argument_names(check, parsed, signature, arguments);
    let placed = count_before_a_wrong_name(parsed, signature, arguments);
    for (index, argument) in arguments[..placed].iter().enumerate() {
        let expected = Expected::Type(signature.parameters[index].declared_type);
        check_expression(check, types, names, parsed, argument.value, expected);
    }
    check_untyped_arguments(check, types, names, parsed, &arguments[placed..]);
}

fn check_generic_call(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    generic: GenericFunction,
    name: Span,
    arguments: &[Argument],
) -> CallTypes {
    let mut deciding = None;
    if arguments.len() == generic.function.parameters.len() {
        deciding = deciding_argument(check, parsed, generic, arguments);
    }
    let Some(deciding) = deciding else {
        let signature = signature_of_built_in(types, generic, &[TypeArena::UNKNOWN]);
        check_arguments(check, types, names, parsed, &signature, name, arguments);
        return CallTypes::of_signature(signature);
    };
    let value = arguments[deciding].value;
    let mut found = check_value(check, types, names, parsed, value);
    let found_type = types.declared.arena.checked_type(found);
    if generic.condition == OperationCondition::IntegerArgument && !found_type.is_integer() {
        check.report(
            &parsed.source,
            DiagnosticCode::TypeMismatch,
            parsed.tree.expression(value).span.start,
            format!(
                "expected an integer, found `{}`",
                type_text(&types.declared.arena, names, found)
            ),
        );
        found = TypeArena::UNKNOWN;
    }
    let signature = signature_of_built_in(types, generic, &[found]);
    check_argument_names(check, parsed, &signature, arguments);
    for (index, argument) in arguments.iter().enumerate() {
        if index != deciding {
            let expected = Expected::Type(signature.parameters[index].declared_type);
            check_expression(check, types, names, parsed, argument.value, expected);
        }
    }
    CallTypes::of_signature(signature)
}

fn deciding_argument(
    check: &TypeCheck,
    parsed: &ParsedSource,
    generic: GenericFunction,
    arguments: &[Argument],
) -> Option<usize> {
    let mut deciding = None;
    let mut greatest = TypeStrength::NeverEnds;
    for (index, argument) in arguments.iter().enumerate() {
        if generic.function.parameters[index].form != TypeForm::Argument(0) {
            continue;
        }
        let strength = strength_of_expression(parsed, &check.control_flow, argument.value);
        if deciding.is_none() || strength > greatest {
            deciding = Some(index);
            greatest = strength;
        }
    }
    deciding
}

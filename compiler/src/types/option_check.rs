use crate::built_in_type::BuiltInType;
use crate::diagnostic_code::DiagnosticCode;
use crate::names::built_in_name::is_option_variant;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::argument::Argument;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::types::argument_names::check_argument_without_a_name;
use crate::types::callee::Callee;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::denoted_value::wrong_count_message;
use crate::types::expected::{Expected, value_type};
use crate::types::expression_check::check_expression;
use crate::types::program_types::ProgramTypes;
use crate::types::signature::Signature;
use crate::types::signature_kind::SignatureKind;
use crate::types::signature_parameter::SignatureParameter;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;

pub const VARIANT_WITH_A_VALUE: &str = "Some";

pub fn is_name_of_option_variant(
    check: &TypeCheck,
    parsed: &ParsedSource,
    id: ExpressionId,
) -> bool {
    let expression = parsed.tree.expression(id);
    let name = parsed.source.text_of(expression.span);
    matches!(expression.kind, ExpressionKind::Name)
        && is_option_variant(name)
        && check.locals.index_of(name).is_none()
}

pub fn type_of_option(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    name: Span,
    arguments: Option<&[Argument]>,
    expected: Expected,
) -> CheckedTypeId {
    let variant = parsed.source.text_of(name);
    let has_value = variant == VARIANT_WITH_A_VALUE;
    let given = arguments.unwrap_or(&[]);
    let taken = usize::from(has_value);
    if arguments.is_some() != has_value || given.len() != taken {
        let signature = Signature {
            kind: SignatureKind::Variant,
            callee: Callee::WithoutBody,
            name: String::from(variant),
            parameters: SignatureParameter::without_names(vec![TypeArena::UNKNOWN; taken]),
            result: TypeArena::UNKNOWN,
            fails: Vec::new(),
        };
        check.report(
            &parsed.source,
            DiagnosticCode::WrongArgumentCount,
            name.start,
            wrong_count_message(&signature, given.len()),
        );
        for argument in given {
            let value = argument.value;
            check_expression(check, types, names, parsed, value, Expected::ANYTHING);
        }
        return TypeArena::UNKNOWN;
    }
    let expected_element = expected.of_first_argument(&types.declared.arena, BuiltInType::Option);
    let mut element = match expected_element {
        Expected::Type(element) => element,
        Expected::Value | Expected::Discarded => TypeArena::UNKNOWN,
    };
    if has_value {
        check_argument_without_a_name(check, parsed, &given[0]);
        let value = given[0].value;
        let found = check_expression(check, types, names, parsed, value, expected_element);
        element = value_type(found);
    } else if expected == Expected::Value {
        check.report(
            &parsed.source,
            DiagnosticCode::TypeNotInferred,
            name.start,
            String::from(
                "nothing gives the type of this `None`: write it, as in `let size: Option<i64> = None`",
            ),
        );
    }
    types.declared.arena.add(CheckedType::Option(element))
}

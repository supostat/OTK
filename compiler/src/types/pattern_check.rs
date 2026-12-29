use crate::diagnostic_code::DiagnosticCode;
use crate::integer_literal::IntegerLiteral;
use crate::names::built_in_name::{is_option_variant, is_result_variant};
use crate::names::name_check::DISCARD;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::binding::Binding;
use crate::syntax::pattern::Pattern;
use crate::syntax::pattern_kind::PatternKind;
use crate::syntax::type_id::TypeId;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::declaration_check::check_type_reference;
use crate::types::denoted_value::wrong_count_message;
use crate::types::expected::Expected;
use crate::types::literal_check::{type_of_integer, type_of_literal};
use crate::types::option_check::VARIANT_WITH_A_VALUE;
use crate::types::program_types::ProgramTypes;
use crate::types::signature::Signature;
use crate::types::signature_kind::SignatureKind;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_mismatch::settled_type;
use crate::types::type_text::type_text;

const VARIANT_WITH_AN_ERROR: &str = "Err";

pub fn check_pattern(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    subject: CheckedTypeId,
    pattern: &Pattern,
) {
    let expected = Expected::Type(subject);
    let start = pattern.span.start;
    match &pattern.kind {
        PatternKind::Anything => {}
        PatternKind::Literal(literal) => {
            let span = pattern.span;
            let found = type_of_literal(check, types, names, parsed, literal, span, expected);
            settled_type(check, types, names, parsed, start, found, expected);
        }
        PatternKind::NegativeInteger { integer } => {
            let literal = IntegerLiteral {
                digits: *integer,
                is_negative: true,
                offset: start,
            };
            let found = type_of_integer(check, types, &parsed.source, literal, expected);
            settled_type(check, types, names, parsed, start, found, expected);
        }
        PatternKind::Variant { path, bindings } => {
            let variant = if path.len() == 1 {
                built_in_variant(check, types, names, parsed, subject, path[0])
            } else {
                variant_of_enumeration(check, types, names, parsed, subject, path)
            };
            let name = path[path.len() - 1];
            check_count(check, parsed, variant.as_ref(), name, bindings);
            for (index, binding) in bindings.iter().enumerate() {
                let payload = payload_at(variant.as_ref(), bindings.len(), index);
                let bound = type_of_binding(check, types, names, parsed, subject, binding);
                let bound = bound.unwrap_or(payload);
                let bound_name = parsed.source.text_of(binding.name);
                check.declare_local(names, bound_name, bound);
            }
        }
    }
}

fn built_in_variant(
    check: &mut TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    subject: CheckedTypeId,
    span: Span,
) -> Option<Signature> {
    let name = parsed.source.text_of(span);
    let arena = &types.declared.arena;
    let mut payload = Vec::new();
    let is_fitting = match arena.checked_type(subject) {
        CheckedType::Unknown => return None,
        CheckedType::Option(element) => {
            if name == VARIANT_WITH_A_VALUE {
                payload.push(element);
            }
            is_option_variant(name)
        }
        CheckedType::Outcome { success, .. } => {
            if name == VARIANT_WITH_AN_ERROR {
                payload.push(TypeArena::UNKNOWN);
            } else if success != TypeArena::NOTHING {
                payload.push(success);
            }
            is_result_variant(name)
        }
        _ => false,
    };
    if is_fitting {
        return Some(Signature {
            kind: SignatureKind::Variant,
            name: String::from(name),
            parameters: payload,
            result: subject,
            fails: Vec::new(),
        });
    }
    let owner = if is_option_variant(name) {
        "an `Option`"
    } else if is_result_variant(name) {
        "the result of `try`"
    } else {
        return None;
    };
    check.report(
        &parsed.source,
        DiagnosticCode::TypeMismatch,
        span.start,
        format!(
            "`{name}` is a variant of {owner}, and the matched value is `{}`",
            type_text(arena, names, subject)
        ),
    );
    None
}

fn variant_of_enumeration(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    subject: CheckedTypeId,
    path: &[Span],
) -> Option<Signature> {
    let last = path.len() - 1;
    let type_name = names.type_at_path(check.module, parsed, &path[..last]);
    let owner = types.declared.arena.add_named(type_name, &[]);
    let expected = Expected::Type(subject);
    let start = path[0].start;
    settled_type(check, types, names, parsed, start, owner, expected);
    let variant = parsed.source.text_of(path[last]);
    let owner_type = types.declared.arena.checked_type(owner);
    let payload = types.declared.payload_of_variant(owner_type, variant)?;
    let owner_text = type_text(&types.declared.arena, names, owner);
    Some(Signature {
        kind: SignatureKind::Variant,
        name: format!("{owner_text}.{variant}"),
        parameters: payload,
        result: owner,
        fails: Vec::new(),
    })
}

fn check_count(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    variant: Option<&Signature>,
    name: Span,
    bindings: &[Binding],
) {
    let Some(variant) = variant else {
        return;
    };
    if variant.parameters.len() == bindings.len() || is_discarded_success(parsed, variant, bindings)
    {
        return;
    }
    check.report(
        &parsed.source,
        DiagnosticCode::WrongArgumentCount,
        name.start,
        wrong_count_message(variant, bindings.len()),
    );
}

fn is_discarded_success(parsed: &ParsedSource, variant: &Signature, bindings: &[Binding]) -> bool {
    variant.parameters.is_empty()
        && is_result_variant(&variant.name)
        && bindings.len() == 1
        && parsed.source.text_of(bindings[0].name) == DISCARD
}

fn payload_at(variant: Option<&Signature>, count: usize, index: usize) -> CheckedTypeId {
    match variant {
        Some(variant) if variant.parameters.len() == count => variant.parameters[index],
        _ => TypeArena::UNKNOWN,
    }
}

fn type_of_binding(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    subject: CheckedTypeId,
    binding: &Binding,
) -> Option<CheckedTypeId> {
    let reference = binding.declared_type?;
    let declared = check_type_reference(check, types, names, parsed, reference);
    if declared == TypeArena::UNKNOWN {
        return None;
    }
    let CheckedType::Outcome { errors, .. } = types.declared.arena.checked_type(subject) else {
        return None;
    };
    let errors = types.declared.arena.error_set(errors);
    if !errors.is_empty() && !errors.contains(&declared) && !errors.contains(&TypeArena::UNKNOWN) {
        let message = foreign_error_message(types, names, declared, errors);
        report_foreign_error(check, parsed, reference, message);
    }
    Some(declared)
}

fn foreign_error_message(
    types: &ProgramTypes,
    names: &ProgramNames,
    declared: CheckedTypeId,
    errors: &[CheckedTypeId],
) -> String {
    let arena = &types.declared.arena;
    let mut given = Vec::new();
    for error in errors {
        given.push(format!("`{}`", type_text(arena, names, *error)));
    }
    format!(
        "the call never fails with `{}`: its errors are {}",
        type_text(arena, names, declared),
        given.join(", ")
    )
}

fn report_foreign_error(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    reference: TypeId,
    message: String,
) {
    check.report(
        &parsed.source,
        DiagnosticCode::TypeMismatch,
        parsed.tree.type_reference(reference).span.start,
        message,
    );
}

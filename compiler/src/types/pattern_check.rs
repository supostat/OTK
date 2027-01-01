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
use crate::types::bound_name::BoundName;
use crate::types::callee::Callee;
use crate::types::checked_pattern::CheckedPattern;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::declaration_check::check_type_reference;
use crate::types::denoted_value::wrong_count_message;
use crate::types::literal_check::{type_of_integer, type_of_literal};
use crate::types::literal_value::{value_of_integer, value_of_literal};
use crate::types::matched_subject::MatchedSubject;
use crate::types::matched_values::MatchedValues;
use crate::types::option_check::VARIANT_WITH_A_VALUE;
use crate::types::program_types::ProgramTypes;
use crate::types::signature::Signature;
use crate::types::signature_kind::SignatureKind;
use crate::types::signature_parameter::SignatureParameter;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_mismatch::settled_type_of_its_own;
use crate::types::type_text::type_text;

const VARIANT_WITH_AN_ERROR: &str = "Err";

pub fn check_pattern(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    subject: MatchedSubject,
    pattern: &Pattern,
) -> CheckedPattern {
    let expected = subject.expected();
    let source = &parsed.source;
    let span = pattern.span;
    let mistakes = check.count_of_mistakes();
    let mut checked = CheckedPattern {
        offset: span.start,
        text: String::from(source.text_of(span)),
        matched: MatchedValues::Everything,
        bound_names: Vec::new(),
    };
    match &pattern.kind {
        PatternKind::Anything => {}
        PatternKind::Literal(literal) => {
            let found = type_of_literal(check, types, names, parsed, literal, span, expected);
            settled_type_of_its_own(check, types, names, parsed, span.start, found, expected);
            checked.matched = value_of_literal(literal, source.text_of(span));
        }
        PatternKind::NegativeInteger { integer } => {
            let literal = IntegerLiteral {
                digits: *integer,
                is_negative: true,
                offset: span.start,
            };
            let found = type_of_integer(check, types, source, literal, expected);
            settled_type_of_its_own(check, types, names, parsed, span.start, found, expected);
            checked.matched = value_of_integer(source.text_of(*integer), true);
        }
        PatternKind::Variant { path, bindings } => {
            checked = check_variant(check, types, names, parsed, subject, path, bindings);
        }
    }
    if check.count_of_mistakes() > mistakes {
        checked.matched = MatchedValues::Unknown;
    }
    checked
}

fn check_variant(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    subject: MatchedSubject,
    path: &[Span],
    bindings: &[Binding],
) -> CheckedPattern {
    let mistakes = check.count_of_mistakes();
    let last = path[path.len() - 1];
    let variant = if path.len() == 1 {
        built_in_variant(check, types, names, parsed, subject, last)
    } else {
        variant_of_enumeration(check, types, names, parsed, subject, path)
    };
    check_count(check, parsed, variant.as_ref(), last, bindings);
    let is_fitting = variant.is_some() && check.count_of_mistakes() == mistakes;
    let name = parsed.source.text_of(last);
    let is_error = is_pattern_of_an_error(parsed, path);
    let mut matched = MatchedValues::Unknown;
    if is_fitting && !is_error {
        matched = MatchedValues::Variant(String::from(name));
    }
    let mut bound_names = Vec::new();
    for (index, binding) in bindings.iter().enumerate() {
        let declared = match binding.declared_type {
            Some(reference) => check_type_reference(check, types, names, parsed, reference),
            None => TypeArena::UNKNOWN,
        };
        let mut bound_type = payload_at(variant.as_ref(), bindings.len(), index);
        if is_error {
            bound_type = declared;
        }
        if is_fitting && is_error {
            let outcome = subject.subject_type;
            let is_right =
                check_type_of_error(check, types, names, parsed, outcome, binding, declared);
            if is_right && declared != TypeArena::UNKNOWN {
                matched = MatchedValues::ErrorOfType(declared);
            }
        } else if is_fitting && declared != TypeArena::UNKNOWN {
            report_type_of_payload(check, parsed, binding);
        }
        let bound_name = parsed.source.text_of(binding.name);
        if bound_name != DISCARD {
            bound_names.push(BoundName {
                name: String::from(bound_name),
                offset: binding.name.start,
                bound_type,
            });
        }
    }
    CheckedPattern {
        offset: path[0].start,
        text: text_of_variant(parsed, path, bindings),
        matched,
        bound_names,
    }
}

fn is_pattern_of_an_error(parsed: &ParsedSource, path: &[Span]) -> bool {
    path.len() == 1 && parsed.source.text_of(path[0]) == VARIANT_WITH_AN_ERROR
}

fn text_of_variant(parsed: &ParsedSource, path: &[Span], bindings: &[Binding]) -> String {
    let source = &parsed.source;
    if is_pattern_of_an_error(parsed, path)
        && let [binding] = bindings
        && let Some(reference) = binding.declared_type
    {
        let name = source.text_of(binding.name);
        let declared_type = source.text_of(parsed.tree.type_reference(reference).span);
        return format!("{VARIANT_WITH_AN_ERROR}({name}: {declared_type})");
    }
    let without_bindings = Span {
        start: path[0].start,
        end: path[path.len() - 1].end,
    };
    String::from(source.text_of(without_bindings))
}

fn built_in_variant(
    check: &mut TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    subject: MatchedSubject,
    span: Span,
) -> Option<Signature> {
    let name = parsed.source.text_of(span);
    let arena = &types.declared.arena;
    let mut payload = Vec::new();
    let is_fitting = match arena.checked_type(subject.subject_type) {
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
        check.givers.share_type_of(subject.giver);
        return Some(Signature {
            kind: SignatureKind::Variant,
            callee: Callee::WithoutBody,
            name: String::from(name),
            parameters: SignatureParameter::without_names(payload),
            result: subject.subject_type,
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
    let message = format!(
        "`{name}` is a variant of {owner}, and the matched value is `{}`",
        type_text(arena, names, subject.subject_type)
    );
    let source = &parsed.source;
    check.report_beside(source, subject.giver, span.start, message.clone(), message);
    None
}

fn variant_of_enumeration(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    subject: MatchedSubject,
    path: &[Span],
) -> Option<Signature> {
    let last = path.len() - 1;
    let type_name = names.type_at_path(check.module, parsed, &path[..last]);
    let owner = types.declared.arena.add_named(type_name, &[]);
    let expected = subject.expected();
    let start = path[0].start;
    settled_type_of_its_own(check, types, names, parsed, start, owner, expected);
    let variant = parsed.source.text_of(path[last]);
    let owner_type = types.declared.arena.checked_type(owner);
    let payload = types.declared.payload_of_variant(owner_type, variant)?;
    let owner_text = type_text(&types.declared.arena, names, owner);
    Some(Signature {
        kind: SignatureKind::Variant,
        callee: Callee::WithoutBody,
        name: format!("{owner_text}.{variant}"),
        parameters: SignatureParameter::without_names(payload),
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
        Some(variant) if variant.parameters.len() == count => {
            variant.parameters[index].declared_type
        }
        _ => TypeArena::UNKNOWN,
    }
}

fn check_type_of_error(
    check: &mut TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    subject: CheckedTypeId,
    binding: &Binding,
    declared: CheckedTypeId,
) -> bool {
    let arena = &types.declared.arena;
    let CheckedType::Outcome { errors, .. } = arena.checked_type(subject) else {
        return true;
    };
    let errors = arena.error_set(errors);
    let name = parsed.source.text_of(binding.name);
    if errors.is_empty() && (binding.declared_type.is_some() || name == DISCARD) {
        return true;
    }
    let Some(reference) = binding.declared_type else {
        let mut message = format!("the type of the error is missing: write `Err({name}: Type)`");
        if !errors.is_empty() && !errors.contains(&TypeArena::UNKNOWN) {
            let given = error_texts(types, names, errors);
            message = format!("{message}; the errors of the call are {given}");
        }
        check.report(
            &parsed.source,
            DiagnosticCode::InvalidPattern,
            binding.name.start,
            message,
        );
        return false;
    };
    let is_known = declared != TypeArena::UNKNOWN && !errors.contains(&TypeArena::UNKNOWN);
    if !is_known || errors.contains(&declared) {
        return true;
    }
    check.report_unless_the_called_function_is_doubtful(
        &parsed.source,
        DiagnosticCode::TypeMismatch,
        parsed.tree.type_reference(reference).span.start,
        format!(
            "the call never fails with `{}`: its errors are {}",
            type_text(arena, names, declared),
            error_texts(types, names, errors)
        ),
        subject,
    );
    false
}

fn error_texts(types: &ProgramTypes, names: &ProgramNames, errors: &[CheckedTypeId]) -> String {
    let mut texts = Vec::new();
    for error in errors {
        texts.push(format!(
            "`{}`",
            type_text(&types.declared.arena, names, *error)
        ));
    }
    texts.join(", ")
}

fn report_type_of_payload(check: &mut TypeCheck, parsed: &ParsedSource, binding: &Binding) {
    let name = parsed.source.text_of(binding.name);
    check.report(
        &parsed.source,
        DiagnosticCode::InvalidPattern,
        binding.name.start,
        format!("write `{name}` without a type: only the error of `Err` has one in a pattern"),
    );
}

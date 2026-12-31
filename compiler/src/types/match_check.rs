use crate::diagnostic_code::DiagnosticCode;
use crate::effects::missing_value::MissingValue;
use crate::effects::waiting_match::WaitingMatch;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::expression_id::ExpressionId;
use crate::types::alternative_check::check_alternatives;
use crate::types::checked_pattern::CheckedPattern;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::covered_values::CoveredValues;
use crate::types::matched_values::MatchedValues;
use crate::types::program_types::ProgramTypes;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_text::type_text;

const VARIANTS_OF_AN_OPTION: [&str; 2] = ["Some", "None"];
const VARIANT_OF_A_SUCCESS: &str = "Ok";
const UNKNOWN_ERROR: MatchedValues = MatchedValues::ErrorOfType(TypeArena::UNKNOWN);

pub fn check_patterns_of_match(
    check: &mut TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: ExpressionId,
    subject: CheckedTypeId,
    arms: &[Vec<CheckedPattern>],
) -> bool {
    let listed = listed_values(types, subject);
    let mut covered = CoveredValues::none_of(&listed);
    check_order_of_patterns(check, types, names, parsed, subject, arms, &mut covered);
    let has_a_wrong_pattern = arms
        .iter()
        .flatten()
        .any(|pattern| pattern.matched == MatchedValues::Unknown);
    if has_a_wrong_pattern {
        return false;
    }
    if covered.are_complete() {
        check.control_flow.add_complete_match(id);
        return false;
    }
    if has_unlisted_values(types, subject, &listed) {
        let subject = type_text(&types.declared.arena, names, subject);
        let message = format!(
            "this `match` needs an arm `_`: its arms do not name every value of `{subject}`"
        );
        report_incomplete(check, parsed, id, message);
        return true;
    }
    let missing = missing_values(types, names, subject, &listed, &covered);
    if missing.is_empty() {
        if !has_unknown_values(types, subject) {
            check.control_flow.add_complete_match(id);
        }
        return false;
    }
    if is_outcome(types, subject) {
        check.facts.waiting_matches.push(WaitingMatch {
            offset: parsed.tree.expression(id).span.start,
            outcome: subject,
            missing,
        });
    } else {
        let texts = Vec::from_iter(missing.iter().map(|value| value.text.as_str()));
        report_incomplete(check, parsed, id, message_about_missing_arms(&texts));
    }
    true
}

pub fn message_about_missing_arms(values: &[&str]) -> String {
    format!("this `match` has no arm for {}", values.join(", "))
}

fn report_incomplete(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    id: ExpressionId,
    message: String,
) {
    check.report(
        &parsed.source,
        DiagnosticCode::NonExhaustiveMatch,
        parsed.tree.expression(id).span.start,
        message,
    );
}

fn check_order_of_patterns<'a>(
    check: &mut TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    subject: CheckedTypeId,
    arms: &'a [Vec<CheckedPattern>],
    covered: &mut CoveredValues<'a>,
) {
    for alternatives in arms {
        let mut reached = Vec::new();
        for pattern in alternatives {
            if pattern.matched == MatchedValues::Unknown {
                continue;
            }
            if covered.are_complete() {
                let message =
                    unreachable_message(pattern, "the patterns before it match every value");
                if may_match_a_missing_error(types, subject, pattern, covered) {
                    check.report_unless_the_called_function_is_doubtful(
                        &parsed.source,
                        DiagnosticCode::UnreachableCode,
                        pattern.offset,
                        message,
                        subject,
                    );
                } else {
                    report_unreachable(check, parsed, pattern, message);
                }
                return;
            }
            if let Some(first) = covered.first_pattern_with(&pattern.matched) {
                let line = parsed.source.line_of(first.offset);
                let reason = format!("a pattern on line {line} matches the same values");
                report_unreachable(
                    check,
                    parsed,
                    pattern,
                    unreachable_message(pattern, &reason),
                );
            } else {
                reached.push(pattern);
                covered.add(pattern);
            }
        }
        check_alternatives(check, types, names, parsed, &reached);
    }
}

fn has_unknown_values(types: &ProgramTypes, subject: CheckedTypeId) -> bool {
    let arena = &types.declared.arena;
    match arena.checked_type(subject) {
        CheckedType::Unknown => true,
        CheckedType::Outcome { errors, .. } => {
            arena.error_set(errors).contains(&TypeArena::UNKNOWN)
        }
        _ => false,
    }
}

fn may_match_a_missing_error(
    types: &ProgramTypes,
    subject: CheckedTypeId,
    pattern: &CheckedPattern,
    covered: &CoveredValues,
) -> bool {
    is_outcome(types, subject)
        && pattern.matched == MatchedValues::Everything
        && covered
            .first_pattern_with(&MatchedValues::Everything)
            .is_none()
}

fn is_outcome(types: &ProgramTypes, subject: CheckedTypeId) -> bool {
    let arena = &types.declared.arena;
    matches!(arena.checked_type(subject), CheckedType::Outcome { .. })
}

fn unreachable_message(pattern: &CheckedPattern, reason: &str) -> String {
    format!("the pattern `{}` is never reached: {reason}", pattern.text)
}

fn report_unreachable(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    pattern: &CheckedPattern,
    message: String,
) {
    check.report(
        &parsed.source,
        DiagnosticCode::UnreachableCode,
        pattern.offset,
        message,
    );
}

fn listed_values(types: &ProgramTypes, subject: CheckedTypeId) -> Vec<MatchedValues> {
    let arena = &types.declared.arena;
    let checked_type = arena.checked_type(subject);
    match checked_type {
        CheckedType::Boolean => vec![MatchedValues::Boolean(true), MatchedValues::Boolean(false)],
        CheckedType::Option(_) => VARIANTS_OF_AN_OPTION
            .map(|variant| MatchedValues::Variant(String::from(variant)))
            .to_vec(),
        CheckedType::Outcome { errors, .. } => {
            let success = String::from(VARIANT_OF_A_SUCCESS);
            let mut listed = vec![MatchedValues::Variant(success)];
            let errors = arena.error_set(errors);
            if errors.is_empty() {
                listed.push(UNKNOWN_ERROR);
            }
            for error in errors {
                listed.push(MatchedValues::ErrorOfType(*error));
            }
            listed
        }
        _ => {
            let mut listed = Vec::new();
            for variant in types.declared.variants_of(checked_type) {
                listed.push(MatchedValues::Variant(variant.name.clone()));
            }
            listed
        }
    }
}

fn has_unlisted_values(
    types: &ProgramTypes,
    subject: CheckedTypeId,
    listed: &[MatchedValues],
) -> bool {
    let checked_type = types.declared.arena.checked_type(subject);
    listed.is_empty() && !matches!(checked_type, CheckedType::Unknown | CheckedType::Never)
}

fn missing_values(
    types: &ProgramTypes,
    names: &ProgramNames,
    subject: CheckedTypeId,
    listed: &[MatchedValues],
    covered: &CoveredValues,
) -> Vec<MissingValue> {
    let mut missing = Vec::new();
    for values in listed {
        if *values != UNKNOWN_ERROR && covered.lacks(values) {
            let error = match values {
                MatchedValues::ErrorOfType(error) => Some(*error),
                _ => None,
            };
            missing.push(MissingValue {
                text: missing_text(types, names, subject, values),
                error,
            });
        }
    }
    missing
}

fn missing_text(
    types: &ProgramTypes,
    names: &ProgramNames,
    subject: CheckedTypeId,
    values: &MatchedValues,
) -> String {
    let arena = &types.declared.arena;
    match values {
        MatchedValues::Boolean(value) => format!("`{value}`"),
        MatchedValues::ErrorOfType(error) => {
            format!("`Err(_: {})`", type_text(arena, names, *error))
        }
        MatchedValues::Variant(variant) => match arena.checked_type(subject) {
            CheckedType::Option(_) | CheckedType::Outcome { .. } => format!("`{variant}`"),
            _ => format!("`{}.{variant}`", type_text(arena, names, subject)),
        },
        MatchedValues::Everything
        | MatchedValues::Integer(_)
        | MatchedValues::Text(_)
        | MatchedValues::Unknown => String::from("`_`"),
    }
}

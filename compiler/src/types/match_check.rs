use crate::diagnostic_code::DiagnosticCode;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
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
    match_start: usize,
    subject: CheckedTypeId,
    arms: &[Vec<CheckedPattern>],
) {
    let listed = listed_values(types, subject);
    let mut covered = CoveredValues::none_of(&listed);
    for alternatives in arms {
        let mut reached = Vec::new();
        for pattern in alternatives {
            if pattern.matched == MatchedValues::Unknown {
                continue;
            }
            if covered.are_complete() {
                let reason = String::from("the patterns before it match every value");
                report_unreachable(check, parsed, pattern, &reason);
                return;
            }
            if let Some(first) = covered.first_pattern_with(&pattern.matched) {
                let line = parsed.source.line_of(first.without_bindings.start);
                let reason = format!("a pattern on line {line} matches the same values");
                report_unreachable(check, parsed, pattern, &reason);
            } else {
                reached.push(pattern);
                covered.add(pattern);
            }
        }
        check_alternatives(check, types, names, parsed, &reached);
    }
    let has_a_wrong_pattern = arms
        .iter()
        .flatten()
        .any(|pattern| pattern.matched == MatchedValues::Unknown);
    if has_a_wrong_pattern || covered.are_complete() {
        return;
    }
    if let Some(message) = incomplete_message(types, names, subject, &listed, &covered) {
        check.report(
            &parsed.source,
            DiagnosticCode::NonExhaustiveMatch,
            match_start,
            message,
        );
    }
}

fn report_unreachable(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    pattern: &CheckedPattern,
    reason: &str,
) {
    check.report(
        &parsed.source,
        DiagnosticCode::UnreachableCode,
        pattern.without_bindings.start,
        format!(
            "the pattern `{}` is never reached: {reason}",
            parsed.source.text_of(pattern.without_bindings)
        ),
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

fn incomplete_message(
    types: &ProgramTypes,
    names: &ProgramNames,
    subject: CheckedTypeId,
    listed: &[MatchedValues],
    covered: &CoveredValues,
) -> Option<String> {
    let arena = &types.declared.arena;
    let subject_text = type_text(arena, names, subject);
    if listed.is_empty() {
        return match arena.checked_type(subject) {
            CheckedType::Unknown | CheckedType::Never => None,
            _ => Some(format!(
                "this `match` needs an arm `_`: its arms do not name every value of `{subject_text}`"
            )),
        };
    }
    let mut missing = Vec::new();
    for values in listed {
        if *values != UNKNOWN_ERROR && covered.lacks(values) {
            missing.push(missing_text(types, names, subject, values));
        }
    }
    if missing.is_empty() {
        return None;
    }
    Some(format!(
        "this `match` has no arm for {}",
        missing.join(", ")
    ))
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

use crate::diagnostic_code::DiagnosticCode;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::types::checked_pattern::CheckedPattern;
use crate::types::program_types::ProgramTypes;
use crate::types::type_check::TypeCheck;
use crate::types::type_fit::fits;
use crate::types::type_text::type_text;

pub fn check_alternatives(
    check: &mut TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    alternatives: &[&CheckedPattern],
) {
    if !report_missing_name(check, parsed, alternatives) {
        report_different_types(check, types, names, parsed, alternatives);
    }
}

fn report_missing_name(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    alternatives: &[&CheckedPattern],
) -> bool {
    for pattern in alternatives {
        for (lacking, binding) in [(pattern, &alternatives[0]), (&alternatives[0], pattern)] {
            let Some(name) = missing_name(lacking, binding) else {
                continue;
            };
            check.report(
                &parsed.source,
                DiagnosticCode::InvalidPattern,
                lacking.without_bindings.start,
                format!(
                    "`{}` does not bind `{name}`, and `{}` does: the alternatives of an arm bind the same names",
                    parsed.source.text_of(lacking.without_bindings),
                    parsed.source.text_of(binding.without_bindings)
                ),
            );
            return true;
        }
    }
    false
}

fn missing_name<'a>(lacking: &CheckedPattern, binding: &'a CheckedPattern) -> Option<&'a str> {
    for bound in &binding.bound_names {
        if lacking.bound_name(&bound.name).is_none() {
            return Some(&bound.name);
        }
    }
    None
}

fn report_different_types(
    check: &mut TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    alternatives: &[&CheckedPattern],
) {
    let arena = &types.declared.arena;
    for (index, pattern) in alternatives.iter().enumerate() {
        for bound in &pattern.bound_names {
            for earlier in &alternatives[..index] {
                let Some(first) = earlier.bound_name(&bound.name) else {
                    continue;
                };
                if fits(arena, bound.bound_type, first.bound_type) {
                    continue;
                }
                check.report(
                    &parsed.source,
                    DiagnosticCode::InvalidPattern,
                    bound.offset,
                    format!(
                        "`{}` is `{}` in `{}` and `{}` in `{}`: the alternatives of an arm bind a name with one type",
                        bound.name,
                        type_text(arena, names, first.bound_type),
                        parsed.source.text_of(earlier.without_bindings),
                        type_text(arena, names, bound.bound_type),
                        parsed.source.text_of(pattern.without_bindings)
                    ),
                );
                return;
            }
        }
    }
}

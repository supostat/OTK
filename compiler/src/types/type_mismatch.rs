use crate::diagnostic_code::DiagnosticCode;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::expected::Expected;
use crate::types::program_types::ProgramTypes;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_fit::fits;
use crate::types::type_text::{type_text, type_text_with_modules};

pub fn settled_type(
    check: &mut TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    offset: usize,
    found: CheckedTypeId,
    expected: Expected,
) -> CheckedTypeId {
    let arena = &types.declared.arena;
    let message = match expected {
        Expected::Discarded => return found,
        Expected::Value => {
            if found != TypeArena::NOTHING {
                return found;
            }
            String::from("expected a value, found none")
        }
        Expected::Type(expected) => {
            if expected == TypeArena::UNKNOWN && found == TypeArena::NOTHING {
                return TypeArena::UNKNOWN;
            }
            if expected == TypeArena::UNKNOWN || found == TypeArena::NEVER {
                return found;
            }
            if found == TypeArena::NOTHING {
                format!(
                    "expected `{}`, found no value",
                    type_text(arena, names, expected)
                )
            } else if fits(arena, found, expected) {
                return known_type(found, expected);
            } else if types.holds_invalid_type(found) || types.holds_invalid_type(expected) {
                return TypeArena::UNKNOWN;
            } else {
                mismatch_message(arena, names, found, expected)
            }
        }
    };
    check.report(
        &parsed.source,
        DiagnosticCode::TypeMismatch,
        offset,
        message,
    );
    TypeArena::UNKNOWN
}

fn known_type(found: CheckedTypeId, expected: CheckedTypeId) -> CheckedTypeId {
    if found == TypeArena::UNKNOWN {
        found
    } else {
        expected
    }
}

fn mismatch_message(
    arena: &TypeArena,
    names: &ProgramNames,
    found: CheckedTypeId,
    expected: CheckedTypeId,
) -> String {
    let mut expected_text = type_text(arena, names, expected);
    let mut found_text = type_text(arena, names, found);
    if expected_text == found_text {
        expected_text = type_text_with_modules(arena, names, expected);
        found_text = type_text_with_modules(arena, names, found);
    }
    format!("expected `{expected_text}`, found `{found_text}`")
}

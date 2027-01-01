use crate::diagnostic_code::DiagnosticCode;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::expected::Expected;
use crate::types::program_types::ProgramTypes;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_fit::fits;
use crate::types::type_giver_id::TypeGiverId;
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
    let Some(wanted) = expected.expected_type() else {
        if expected == Expected::Discarded || found != TypeArena::NOTHING {
            return found;
        }
        let message = String::from("expected a value, found none");
        return without_a_value(check, parsed, offset, message);
    };
    if wanted == TypeArena::UNKNOWN && found == TypeArena::NOTHING {
        return TypeArena::UNKNOWN;
    }
    if wanted == TypeArena::UNKNOWN || found == TypeArena::NEVER {
        return found;
    }
    let arena = &types.declared.arena;
    if found == TypeArena::NOTHING {
        let wanted = type_text(arena, names, wanted);
        let message = format!("expected `{wanted}`, found no value");
        return without_a_value(check, parsed, offset, message);
    }
    if fits(arena, found, wanted) {
        return known_type(found, wanted);
    }
    if !types.holds_invalid_type(found) && !types.holds_invalid_type(wanted) {
        let message = mismatch_message(arena, names, found, wanted);
        report_mismatch(check, parsed, offset, message, expected.giver());
    }
    TypeArena::UNKNOWN
}

pub fn settled_type_of_its_own(
    check: &mut TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    offset: usize,
    found: CheckedTypeId,
    expected: Expected,
) -> CheckedTypeId {
    let settled = settled_type(check, types, names, parsed, offset, found, expected);
    if let Expected::TypeOfAValue { given, giver } = expected
        && settled == given
        && !types.holds_invalid_type(found)
    {
        check.givers.share_type_of(giver);
    }
    settled
}

fn without_a_value(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    offset: usize,
    message: String,
) -> CheckedTypeId {
    let code = DiagnosticCode::TypeMismatch;
    check.report(&parsed.source, code, offset, message);
    TypeArena::UNKNOWN
}

fn report_mismatch(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    offset: usize,
    message: String,
    giver: Option<TypeGiverId>,
) {
    let source = &parsed.source;
    let Some(giver) = giver else {
        check.report(source, DiagnosticCode::TypeMismatch, offset, message);
        return;
    };
    let place = source.position(check.givers.offset_of(giver));
    let message_with_the_giver = format!(
        "{message}; the type comes from the value at {}:{}",
        place.line, place.column
    );
    check.report_beside(source, giver, offset, message, message_with_the_giver);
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

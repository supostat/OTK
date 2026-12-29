use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::effects::body_facts::BodyFacts;
use crate::effects::call_mark::CallMark;
use crate::effects::misplaced_mark::MisplacedMark;
use crate::effects::recorded_call::RecordedCall;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::types::checked_type::CheckedType;
use crate::types::name_denotation::object_name;
use crate::types::program_types::ProgramTypes;
use crate::types::type_arena::TypeArena;
use crate::types::type_text::type_text;

pub fn wrong_marks(
    names: &ProgramNames,
    types: &ProgramTypes,
    parsed: &ParsedSource,
    body: &BodyFacts,
) -> Vec<Diagnostic> {
    let mut errors = Vec::new();
    for misplaced in &body.misplaced_marks {
        errors.push(Diagnostic::at(
            &parsed.source,
            DiagnosticCode::NotACall,
            misplaced.mark.offset,
            misplaced_message(parsed, misplaced),
        ));
    }
    for call in &body.calls {
        if call.mark.is_none() && !call.is_under_a_misplaced_mark && !call.fails.is_empty() {
            errors.push(Diagnostic::at(
                &parsed.source,
                DiagnosticCode::ErrorNotHandled,
                object_name(parsed, call.written_callee).start,
                bare_call_message(names, types, parsed, call),
            ));
        }
    }
    errors
}

pub fn needless_marks(
    types: &ProgramTypes,
    parsed: &ParsedSource,
    body: &BodyFacts,
) -> Vec<Diagnostic> {
    let mut errors = Vec::new();
    for call in &body.calls {
        if let Some(mark) = call.mark
            && call.fails.is_empty()
        {
            errors.push(Diagnostic::at(
                &parsed.source,
                DiagnosticCode::CallCannotFail,
                mark.offset,
                needless_message(types, parsed, call, mark),
            ));
        }
    }
    errors
}

fn misplaced_message(parsed: &ParsedSource, misplaced: &MisplacedMark) -> String {
    let mark = misplaced.mark.kind.text();
    let operand = parsed.source.text_of(misplaced.operand);
    let shown = match operand.split_once('\n') {
        Some((first_line, _)) => format!("{} ...", first_line.trim_end()),
        None => String::from(operand),
    };
    format!("`{mark}` applies only to a call, and `{shown}` is not one")
}

fn bare_call_message(
    names: &ProgramNames,
    types: &ProgramTypes,
    parsed: &ParsedSource,
    call: &RecordedCall,
) -> String {
    let name = written_name(parsed, call.written_callee);
    let mut problem = format!("`{name}` can fail");
    if !call.fails.contains(&TypeArena::UNKNOWN) {
        let mut errors = Vec::new();
        for error in &call.fails {
            let text = type_text(&types.declared.arena, names, *error);
            errors.push(format!("`{text}`"));
        }
        problem = format!("{problem} with {}", errors.join(", "));
    }
    let inspection = format!("`match try {name}(...)`");
    if call.is_in_condition {
        format!("{problem}, and a condition cannot: look at the error with {inspection}")
    } else {
        format!("{problem}: pass the error on with `{name}(...)?` or look at it with {inspection}")
    }
}

fn needless_message(
    types: &ProgramTypes,
    parsed: &ParsedSource,
    call: &RecordedCall,
    mark: CallMark,
) -> String {
    let name = written_name(parsed, call.written_callee);
    let removal = format!("`{name}` cannot fail: remove the `{}`", mark.kind.text());
    match types.declared.arena.checked_type(call.result) {
        CheckedType::Option(_) => {
            format!("{removal} and look at its `Option` with `match`, `is_some()` or `unwrap()`")
        }
        _ => removal,
    }
}

fn written_name(parsed: &ParsedSource, callee: ExpressionId) -> String {
    let mut names = vec![parsed.source.text_of(object_name(parsed, callee))];
    let mut link = callee;
    while let ExpressionKind::Member { object, .. } = parsed.tree.expression(link).kind {
        names.push(parsed.source.text_of(object_name(parsed, object)));
        link = object;
    }
    if !matches!(parsed.tree.expression(link).kind, ExpressionKind::Name) {
        names.truncate(1);
    }
    names.reverse();
    names.join(".")
}

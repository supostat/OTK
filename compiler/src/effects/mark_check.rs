use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::effects::body_facts::BodyFacts;
use crate::effects::call_mark::CallMark;
use crate::effects::callee_name::written_name;
use crate::effects::declared_effects::DeclaredEffects;
use crate::effects::mark_kind::MarkKind;
use crate::effects::misplaced_mark::MisplacedMark;
use crate::effects::reaching_names::ReachingNames;
use crate::effects::recorded_call::RecordedCall;
use crate::fix::Fix;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::source_file::BLANKS;
use crate::span::Span;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::name_denotation::object_name;
use crate::types::program_types::ProgramTypes;
use crate::types::type_arena::TypeArena;
use crate::types::type_text::type_text;

pub fn wrong_marks(
    names: &ProgramNames,
    types: &ProgramTypes,
    effects: &DeclaredEffects,
    reaching_errors: &ReachingNames<CheckedTypeId>,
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
        let is_bare = call.mark.is_none() && !call.is_under_a_misplaced_mark;
        let fails = reaching_errors.errors_of(call);
        if is_bare && !fails.is_empty() && !effects.is_effect_in_a_condition(call) {
            errors.push(Diagnostic::at(
                &parsed.source,
                DiagnosticCode::ErrorNotHandled,
                object_name(parsed, call.written_callee).start,
                bare_call_message(names, types, parsed, call, &fails),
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
            let gives_an_option = is_option(types, call);
            let mut diagnostic = Diagnostic::at(
                &parsed.source,
                DiagnosticCode::CallCannotFail,
                mark.offset,
                needless_message(parsed, call, mark, gives_an_option),
            );
            if mark.kind == MarkKind::Propagation && !gives_an_option {
                diagnostic.fix = fix_of_needless_propagation(parsed, call, mark);
            }
            errors.push(diagnostic);
        }
    }
    errors
}

fn fix_of_needless_propagation(
    parsed: &ParsedSource,
    call: &RecordedCall,
    mark: CallMark,
) -> Option<Fix> {
    let source = &parsed.source;
    let start_of_call = parsed.tree.expression(call.written_callee).span.start;
    let text_of_line = source.line_before(mark.offset).trim_start_matches(BLANKS);
    let start = start_of_call.max(mark.offset - text_of_line.len());
    let marked = Span {
        start,
        end: mark.offset + mark.kind.text().len(),
    };
    let without_mark = source.text_without_trailing_blanks(Span {
        start,
        end: mark.offset,
    });
    Fix::of_single_occurrence(source, marked, without_mark)
}

fn is_option(types: &ProgramTypes, call: &RecordedCall) -> bool {
    matches!(
        types.declared.arena.checked_type(call.result),
        CheckedType::Option(_)
    )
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
    fails: &[CheckedTypeId],
) -> String {
    let name = written_name(parsed, call.written_callee);
    let mut problem = format!("`{name}` can fail");
    if !fails.contains(&TypeArena::UNKNOWN) {
        let mut errors = Vec::new();
        for error in fails {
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
    parsed: &ParsedSource,
    call: &RecordedCall,
    mark: CallMark,
    gives_an_option: bool,
) -> String {
    let name = written_name(parsed, call.written_callee);
    let removal = format!("`{name}` cannot fail: remove the `{}`", mark.kind.text());
    if gives_an_option {
        format!("{removal} and look at its `Option` with `match`, `is_some()` or `unwrap()`")
    } else {
        removal
    }
}

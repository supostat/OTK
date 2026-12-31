use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::effects::body_facts::BodyFacts;
use crate::effects::missing_value::MissingValue;
use crate::effects::reaching_names::ReachingNames;
use crate::effects::recorded_call::RecordedCall;
use crate::effects::waiting_match::WaitingMatch;
use crate::parsed_source::ParsedSource;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::match_check::message_about_missing_arms;
use crate::types::program_types::ProgramTypes;

pub fn incomplete_matches(
    types: &ProgramTypes,
    reaching_errors: &ReachingNames<CheckedTypeId>,
    parsed: &ParsedSource,
    body: &BodyFacts,
) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for waiting in &body.waiting_matches {
        let calls = calls_that_give(types, waiting, body);
        let mut missing = Vec::new();
        for value in &waiting.missing {
            if comes_from_all(&calls, reaching_errors, value) {
                missing.push(value.text.as_str());
            }
        }
        if !missing.is_empty() {
            found.push(Diagnostic::at(
                &parsed.source,
                DiagnosticCode::NonExhaustiveMatch,
                waiting.offset,
                message_about_missing_arms(&missing),
            ));
        }
    }
    found
}

fn calls_that_give<'body>(
    types: &ProgramTypes,
    waiting: &WaitingMatch,
    body: &'body BodyFacts,
) -> Vec<&'body RecordedCall> {
    let arena = &types.declared.arena;
    let mut calls = Vec::from_iter(&body.calls);
    calls.retain(|call| {
        call.is_tried() && arena.is_outcome(waiting.outcome, call.result, &call.fails)
    });
    calls
}

fn comes_from_all(
    calls: &[&RecordedCall],
    reaching_errors: &ReachingNames<CheckedTypeId>,
    value: &MissingValue,
) -> bool {
    let Some(error) = value.error else {
        return true;
    };
    calls
        .iter()
        .all(|call| reaching_errors.may_come_from(call.callee, error))
}

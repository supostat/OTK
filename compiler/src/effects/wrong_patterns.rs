use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::effects::body_facts::BodyFacts;
use crate::effects::recorded_call::RecordedCall;
use crate::names::declaration_id::DeclarationId;
use crate::types::callee::Callee;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::program_types::ProgramTypes;

pub fn wrong_patterns(
    types: &ProgramTypes,
    body: &BodyFacts,
    doubtful_functions: &BTreeSet<DeclarationId>,
) -> Vec<Diagnostic> {
    let mut doubtful_calls = Vec::new();
    for call in &body.calls {
        if let Callee::Declared(function) = call.callee
            && doubtful_functions.contains(&function)
            && call.propagation().is_none()
        {
            doubtful_calls.push(call);
        }
    }
    let mut errors = Vec::new();
    for waiting in &body.waiting_patterns {
        if !is_outcome_of_one(types, waiting.outcome, &doubtful_calls) {
            errors.push(waiting.diagnostic.clone());
        }
    }
    errors
}

fn is_outcome_of_one(
    types: &ProgramTypes,
    outcome: CheckedTypeId,
    calls: &[&RecordedCall],
) -> bool {
    let arena = &types.declared.arena;
    for call in calls {
        if arena.is_outcome(outcome, call.result, &call.fails) {
            return true;
        }
    }
    false
}

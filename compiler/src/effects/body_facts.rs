use crate::effects::effect::Effect;
use crate::effects::misplaced_mark::MisplacedMark;
use crate::effects::raised_error::RaisedError;
use crate::effects::recorded_call::RecordedCall;
use crate::effects::recorded_failure::RecordedFailure;
use crate::effects::waiting_match::WaitingMatch;
use crate::effects::waiting_pattern::WaitingPattern;
use crate::types::callee::Callee;
use crate::types::checked_type_id::CheckedTypeId;

#[derive(Default)]
pub struct BodyFacts {
    pub calls: Vec<RecordedCall>,
    pub failures: Vec<RecordedFailure>,
    pub misplaced_marks: Vec<MisplacedMark>,
    pub waiting_matches: Vec<WaitingMatch>,
    pub waiting_patterns: Vec<WaitingPattern>,
    pub has_a_value_without_a_type: bool,
    pub has_a_misused_bare_call: bool,
}

impl BodyFacts {
    pub fn raised_errors(&self) -> Vec<RaisedError<'_>> {
        let mut raised = Vec::new();
        for failure in &self.failures {
            if !failure.is_in_condition {
                raised.push(RaisedError {
                    offset: failure.offset,
                    error: failure.error,
                    propagated_from: None,
                });
            }
        }
        for call in &self.calls {
            if let Some(mark) = call.propagation()
                && !call.is_in_condition
            {
                for error in &call.fails {
                    raised.push(RaisedError {
                        offset: mark.offset,
                        error: *error,
                        propagated_from: Some(call),
                    });
                }
            }
        }
        raised.sort_by_key(|raised| raised.offset);
        raised
    }

    pub fn effects_of_the_library(&self) -> Vec<Effect> {
        let mut effects = Vec::new();
        for call in &self.calls {
            if let Callee::WithEffect(effect) = call.callee
                && !call.is_in_condition
            {
                effects.push(effect);
            }
        }
        effects
    }

    pub fn errors_of_its_own(&self) -> Vec<CheckedTypeId> {
        let mut errors = Vec::new();
        for failure in &self.failures {
            if !failure.is_in_condition {
                errors.push(failure.error);
            }
        }
        for call in &self.calls {
            let is_declared = matches!(call.callee, Callee::Declared(_));
            if !is_declared && !call.is_in_condition && !call.is_tried() {
                errors.extend(&call.fails);
            }
        }
        errors
    }
}

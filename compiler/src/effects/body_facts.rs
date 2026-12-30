use crate::effects::misplaced_mark::MisplacedMark;
use crate::effects::raised_error::RaisedError;
use crate::effects::recorded_call::RecordedCall;
use crate::effects::recorded_failure::RecordedFailure;
use crate::effects::waiting_pattern::WaitingPattern;

#[derive(Default)]
pub struct BodyFacts {
    pub calls: Vec<RecordedCall>,
    pub failures: Vec<RecordedFailure>,
    pub misplaced_marks: Vec<MisplacedMark>,
    pub waiting_patterns: Vec<WaitingPattern>,
    pub has_a_variable_without_a_type: bool,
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
}

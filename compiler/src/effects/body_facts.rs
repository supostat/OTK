use crate::effects::misplaced_mark::MisplacedMark;
use crate::effects::recorded_call::RecordedCall;
use crate::effects::recorded_failure::RecordedFailure;

#[derive(Default)]
pub struct BodyFacts {
    pub calls: Vec<RecordedCall>,
    pub failures: Vec<RecordedFailure>,
    pub misplaced_marks: Vec<MisplacedMark>,
}

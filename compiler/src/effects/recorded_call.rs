use crate::effects::call_mark::CallMark;
use crate::effects::mark_kind::MarkKind;
use crate::syntax::expression_id::ExpressionId;
use crate::types::callee::Callee;
use crate::types::checked_type_id::CheckedTypeId;

pub struct RecordedCall {
    pub callee: Callee,
    pub written_callee: ExpressionId,
    pub result: CheckedTypeId,
    pub fails: Vec<CheckedTypeId>,
    pub mark: Option<CallMark>,
    pub is_in_condition: bool,
    pub is_under_a_misplaced_mark: bool,
}

impl RecordedCall {
    pub fn is_tried(&self) -> bool {
        self.mark.is_some_and(|mark| mark.kind == MarkKind::Try)
    }

    pub fn propagation(&self) -> Option<CallMark> {
        self.mark
            .filter(|mark| mark.kind == MarkKind::Propagation && !self.is_under_a_misplaced_mark)
    }
}

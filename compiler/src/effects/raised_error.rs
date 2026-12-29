use crate::effects::recorded_call::RecordedCall;
use crate::types::checked_type_id::CheckedTypeId;

pub struct RaisedError<'body> {
    pub offset: usize,
    pub error: CheckedTypeId,
    pub propagated_from: Option<&'body RecordedCall>,
}

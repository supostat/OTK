use crate::types::checked_type_id::CheckedTypeId;

pub struct RecordedFailure {
    pub offset: usize,
    pub error: CheckedTypeId,
    pub is_in_condition: bool,
}

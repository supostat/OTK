use crate::effects::missing_value::MissingValue;
use crate::types::checked_type_id::CheckedTypeId;

pub struct WaitingMatch {
    pub offset: usize,
    pub outcome: CheckedTypeId,
    pub missing: Vec<MissingValue>,
}

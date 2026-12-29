use crate::types::checked_type_id::CheckedTypeId;

pub struct CallTypes {
    pub result: CheckedTypeId,
    pub fails: Vec<CheckedTypeId>,
}

impl CallTypes {
    pub fn without_errors(result: CheckedTypeId) -> CallTypes {
        CallTypes {
            result,
            fails: Vec::new(),
        }
    }
}

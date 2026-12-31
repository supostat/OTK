use crate::types::checked_type_id::CheckedTypeId;

pub struct MissingValue {
    pub text: String,
    pub error: Option<CheckedTypeId>,
}

use crate::types::checked_type_id::CheckedTypeId;

pub struct BoundName {
    pub name: String,
    pub offset: usize,
    pub bound_type: CheckedTypeId,
}

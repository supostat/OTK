use crate::types::checked_type_id::CheckedTypeId;

#[derive(Debug)]
pub struct VariantTypes {
    pub name: String,
    pub payload: Vec<CheckedTypeId>,
}

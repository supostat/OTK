use crate::types::checked_type_id::CheckedTypeId;

#[derive(Debug)]
pub struct FieldType {
    pub name: String,
    pub declared_type: CheckedTypeId,
}

use crate::syntax::passing_mode::PassingMode;
use crate::types::checked_type_id::CheckedTypeId;

#[derive(Debug)]
pub struct ParameterType {
    pub mode: PassingMode,
    pub name: String,
    pub declared_type: CheckedTypeId,
}

use crate::names::declaration_id::DeclarationId;
use crate::types::checked_type_id::CheckedTypeId;

#[derive(Debug, Default)]
pub struct PartAnswers {
    pub refusing: Option<CheckedTypeId>,
    pub declared: Vec<DeclarationId>,
}

use crate::diagnostic::Diagnostic;
use crate::types::checked_type_id::CheckedTypeId;

pub struct WaitingPattern {
    pub outcome: CheckedTypeId,
    pub diagnostic: Diagnostic,
}

use crate::diagnostic::Diagnostic;

pub struct HeldMismatch {
    pub diagnostic: Diagnostic,
    pub message_with_the_giver: String,
}

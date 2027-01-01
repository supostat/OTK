use crate::diagnostic::Diagnostic;
use crate::types::held_mismatch::HeldMismatch;

pub struct TypeGiver {
    pub offset: usize,
    pub is_type_shared: bool,
    pub mismatches: Vec<HeldMismatch>,
}

impl TypeGiver {
    pub fn into_diagnostics(self) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        for mismatch in self.mismatches {
            let mut diagnostic = mismatch.diagnostic;
            if !self.is_type_shared {
                diagnostic.message = mismatch.message_with_the_giver;
            }
            diagnostics.push(diagnostic);
        }
        if !self.is_type_shared {
            diagnostics.sort_by_key(Diagnostic::position);
            diagnostics.truncate(1);
        }
        diagnostics
    }
}

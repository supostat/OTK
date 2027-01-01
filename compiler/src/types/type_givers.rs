use crate::diagnostic::Diagnostic;
use crate::types::held_mismatch::HeldMismatch;
use crate::types::type_giver::TypeGiver;
use crate::types::type_giver_id::TypeGiverId;

#[derive(Default)]
pub struct TypeGivers {
    open: Vec<TypeGiver>,
    count_of_silent_mismatches: usize,
}

impl TypeGivers {
    pub fn open(&mut self, offset: usize) -> TypeGiverId {
        self.open.push(TypeGiver {
            offset,
            is_type_shared: false,
            mismatches: Vec::new(),
        });
        TypeGiverId(self.open.len() - 1)
    }

    pub fn offset_of(&self, giver: TypeGiverId) -> usize {
        self.open[giver.0].offset
    }

    pub fn share_type_of(&mut self, giver: TypeGiverId) {
        self.open[giver.0].is_type_shared = true;
    }

    pub fn hold(&mut self, giver: TypeGiverId, mismatch: HeldMismatch) {
        self.count_of_silent_mismatches += 1;
        self.open[giver.0].mismatches.push(mismatch);
    }

    pub fn close(&mut self, giver: TypeGiverId) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        for giver in self.open.split_off(giver.0) {
            diagnostics.extend(giver.into_diagnostics());
        }
        self.count_of_silent_mismatches -= diagnostics.len();
        diagnostics
    }

    pub fn count_of_silent_mismatches(&self) -> usize {
        self.count_of_silent_mismatches
    }
}

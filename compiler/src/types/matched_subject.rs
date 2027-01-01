use crate::types::checked_type_id::CheckedTypeId;
use crate::types::expected::Expected;
use crate::types::type_giver_id::TypeGiverId;

#[derive(Clone, Copy)]
pub struct MatchedSubject {
    pub subject_type: CheckedTypeId,
    pub giver: TypeGiverId,
}

impl MatchedSubject {
    pub fn expected(self) -> Expected {
        Expected::given_by(self.giver, self.subject_type)
    }
}

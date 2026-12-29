use crate::types::checked_type_id::CheckedTypeId;
use crate::types::signature_kind::SignatureKind;

pub struct Signature {
    pub kind: SignatureKind,
    pub name: String,
    pub parameters: Vec<CheckedTypeId>,
    pub result: CheckedTypeId,
    pub fails: Vec<CheckedTypeId>,
}

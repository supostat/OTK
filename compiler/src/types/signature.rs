use crate::types::callee::Callee;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::signature_kind::SignatureKind;
use crate::types::signature_parameter::SignatureParameter;

pub struct Signature {
    pub kind: SignatureKind,
    pub callee: Callee,
    pub name: String,
    pub parameters: Vec<SignatureParameter>,
    pub result: CheckedTypeId,
    pub fails: Vec<CheckedTypeId>,
}

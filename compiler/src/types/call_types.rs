use crate::types::callee::Callee;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::signature::Signature;
use crate::types::type_arena::TypeArena;

pub struct CallTypes {
    pub callee: Callee,
    pub result: CheckedTypeId,
    pub fails: Vec<CheckedTypeId>,
}

impl CallTypes {
    pub fn of_unknown_callee() -> CallTypes {
        CallTypes {
            callee: Callee::Unknown,
            result: TypeArena::UNKNOWN,
            fails: Vec::new(),
        }
    }

    pub fn without_errors(result: CheckedTypeId) -> CallTypes {
        CallTypes {
            callee: Callee::WithoutBody,
            result,
            fails: Vec::new(),
        }
    }

    pub fn of_signature(signature: Signature) -> CallTypes {
        CallTypes {
            callee: signature.callee,
            result: signature.result,
            fails: signature.fails,
        }
    }
}

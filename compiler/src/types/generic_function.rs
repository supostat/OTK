use crate::types::built_in_function::BuiltInFunction;
use crate::types::callee::Callee;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::operation_condition::OperationCondition;

#[derive(Clone, Copy)]
pub struct GenericFunction {
    pub receiver: CheckedTypeId,
    pub condition: OperationCondition,
    pub callee: Callee,
    pub function: &'static BuiltInFunction,
}

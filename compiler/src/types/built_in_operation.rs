use crate::syntax::passing_mode::PassingMode;
use crate::types::built_in_function::BuiltInFunction;
use crate::types::operation_condition::OperationCondition;

pub struct BuiltInOperation {
    pub receiver: Option<PassingMode>,
    pub condition: OperationCondition,
    pub function: BuiltInFunction,
}

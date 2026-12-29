use crate::types::checked_type_id::CheckedTypeId;
use crate::types::parameter_type::ParameterType;

#[derive(Debug)]
pub struct FunctionTypes {
    pub parameters: Vec<ParameterType>,
    pub result: Option<CheckedTypeId>,
    pub fails: Vec<CheckedTypeId>,
}

use crate::types::built_in_parameter::BuiltInParameter;
use crate::types::type_form::TypeForm;

pub struct BuiltInFunction {
    pub name: &'static str,
    pub parameters: &'static [BuiltInParameter],
    pub result: Option<TypeForm>,
    pub fails: &'static [TypeForm],
}

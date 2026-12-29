use crate::types::built_in_function::BuiltInFunction;
use crate::types::built_in_parameter::BuiltInParameter;
use crate::types::type_form::TypeForm;

pub const BUILT_IN_FUNCTIONS: [BuiltInFunction; 2] = [
    BuiltInFunction {
        name: "panic",
        parameters: &[BuiltInParameter::read_only("message", TypeForm::Text)],
        result: None,
        fails: &[],
    },
    BuiltInFunction {
        name: "debug",
        parameters: &[BuiltInParameter::read_only("value", TypeForm::Argument(0))],
        result: None,
        fails: &[],
    },
];

pub fn built_in_function(name: &str) -> Option<&'static BuiltInFunction> {
    let mut found = None;
    for function in &BUILT_IN_FUNCTIONS {
        if function.name == name {
            found = Some(function);
        }
    }
    found
}

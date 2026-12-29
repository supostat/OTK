use crate::built_in_type::BuiltInType;
use crate::types::built_in_functions::built_in_function;

const OPTION_VARIANTS: [&str; 2] = ["Some", "None"];
const RESULT_VARIANTS: [&str; 2] = ["Ok", "Err"];

pub fn is_primitive_type(name: &str) -> bool {
    match BuiltInType::of_name(name) {
        Some(built_in_type) => built_in_type.is_primitive(),
        None => false,
    }
}

pub fn is_built_in_type(name: &str) -> bool {
    BuiltInType::of_name(name).is_some()
}

pub fn is_built_in_function(name: &str) -> bool {
    built_in_function(name).is_some()
}

pub fn is_option_variant(name: &str) -> bool {
    OPTION_VARIANTS.contains(&name)
}

pub fn is_result_variant(name: &str) -> bool {
    RESULT_VARIANTS.contains(&name)
}

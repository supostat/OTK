use crate::built_in_generic_type::is_built_in_generic_type;

const PRIMITIVE_TYPES: [&str; 6] = ["i64", "u8", "u32", "u64", "f64", "bool"];
const TEXT_TYPE: &str = "Str";
const FUNCTIONS: [&str; 2] = ["panic", "debug"];
const OPTION_VARIANTS: [&str; 2] = ["Some", "None"];
const RESULT_VARIANTS: [&str; 2] = ["Ok", "Err"];

pub fn is_primitive_type(name: &str) -> bool {
    PRIMITIVE_TYPES.contains(&name)
}

pub fn is_built_in_type(name: &str) -> bool {
    is_primitive_type(name) || name == TEXT_TYPE || is_built_in_generic_type(name)
}

pub fn is_built_in_function(name: &str) -> bool {
    FUNCTIONS.contains(&name)
}

pub fn is_option_variant(name: &str) -> bool {
    OPTION_VARIANTS.contains(&name)
}

pub fn is_result_variant(name: &str) -> bool {
    RESULT_VARIANTS.contains(&name)
}

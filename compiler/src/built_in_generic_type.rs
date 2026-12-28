const BUILT_IN_GENERIC_TYPES: [&str; 5] = ["Vec", "Map", "Pool", "Option", "Id"];

pub fn is_built_in_generic_type(name: &str) -> bool {
    BUILT_IN_GENERIC_TYPES.contains(&name)
}

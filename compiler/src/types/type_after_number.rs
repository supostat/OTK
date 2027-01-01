use crate::integer_type::IntegerType;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::expected::Expected;
use crate::types::program_types::ProgramTypes;
use crate::types::type_check::TypeCheck;
use crate::types::type_mismatch::settled_type;

pub fn is_type_of_numbers(types: &ProgramTypes, found: CheckedTypeId) -> bool {
    types.declared.without_refinement(found).has_arithmetic()
}

pub fn type_after_a_number(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    offset: usize,
    found: CheckedTypeId,
) -> CheckedTypeId {
    let found = check.value_type(found);
    if is_type_of_numbers(types, found) {
        return found;
    }
    let integer = CheckedType::Integer(IntegerType::I64);
    let default_type = types.declared.arena.add(integer);
    let expected = Expected::Type(default_type);
    settled_type(check, types, names, parsed, offset, found, expected);
    default_type
}

use crate::types::checked_type_id::CheckedTypeId;
use crate::types::type_arena::TypeArena;

pub fn fits(arena: &TypeArena, found: CheckedTypeId, expected: CheckedTypeId) -> bool {
    let mut found_parts = vec![found];
    let mut expected_parts = vec![expected];
    while let Some(found) = found_parts.pop()
        && let Some(expected) = expected_parts.pop()
    {
        if found == expected || found == TypeArena::UNKNOWN || expected == TypeArena::UNKNOWN {
            continue;
        }
        let found = arena.checked_type(found);
        let expected = arena.checked_type(expected);
        let found_arguments = found.arguments();
        if found_arguments.is_empty() || found.built_in_type() != expected.built_in_type() {
            return false;
        }
        found_parts.extend(found_arguments);
        expected_parts.extend(expected.arguments());
    }
    true
}

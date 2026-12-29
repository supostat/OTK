use crate::modules::module_id::ModuleId;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::refinement::Refinement;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::type_arena::TypeArena;
use crate::types::type_references::type_of_reference;

pub fn base_of_refinement(
    arena: &mut TypeArena,
    names: &ProgramNames,
    module: ModuleId,
    parsed: &ParsedSource,
    refinement: &Refinement,
) -> CheckedTypeId {
    let base = type_of_reference(arena, names, module, parsed, refinement.base);
    if arena.checked_type(base).is_refinement_base() {
        base
    } else {
        TypeArena::UNKNOWN
    }
}

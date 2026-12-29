use crate::modules::module_id::ModuleId;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::type_id::TypeId;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::type_arena::TypeArena;

pub fn type_of_reference(
    arena: &mut TypeArena,
    names: &ProgramNames,
    module: ModuleId,
    parsed: &ParsedSource,
    id: TypeId,
) -> CheckedTypeId {
    let reference = parsed.tree.type_reference(id);
    let mut arguments = Vec::new();
    for argument in &reference.arguments {
        arguments.push(type_of_reference(arena, names, module, parsed, *argument));
    }
    let name = names.type_at_path(module, parsed, &reference.path);
    arena.add_named(name, &arguments)
}

pub fn type_of_name(
    arena: &mut TypeArena,
    names: &ProgramNames,
    module: ModuleId,
    parsed: &ParsedSource,
    name: Span,
) -> CheckedTypeId {
    let name = names.type_at_path(module, parsed, &[name]);
    arena.add_named(name, &[])
}

use crate::modules::module_id::ModuleId;
use crate::modules::standard_module::STANDARD_MODULES;
use crate::names::imported_module::ImportedModule;
use crate::names::meaning::Meaning;
use crate::names::module_member::ModuleMember;
use crate::names::program_names::ProgramNames;
use crate::names::type_name::TypeName;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::program_types::ProgramTypes;
use crate::types::type_text::type_text;

pub struct PlainName {
    pub name: String,
    pub missing_import: Option<String>,
}

impl PlainName {
    pub fn of(
        names: &ProgramNames,
        types: &ProgramTypes,
        module: ModuleId,
        id: CheckedTypeId,
    ) -> Option<PlainName> {
        let checked_type = types.declared.arena.checked_type(id);
        if !checked_type.arguments().is_empty() {
            return None;
        }
        let type_name = type_name_of(checked_type)?;
        let name = type_text(&types.declared.arena, names, id);
        let missing_import = match names.type_named(module, &name) {
            Some(found) if found == type_name => None,
            Some(_) => return None,
            None if names.module(module).declarations.contains_key(&name) => return None,
            None => Some(import_path(names, type_name, &name)?),
        };
        Some(PlainName {
            name,
            missing_import,
        })
    }
}

fn type_name_of(checked_type: CheckedType) -> Option<TypeName> {
    match checked_type {
        CheckedType::Standard(standard) => Some(TypeName::Standard(standard)),
        CheckedType::Declared(id) => Some(TypeName::Declared(id)),
        _ => checked_type.built_in_type().map(TypeName::BuiltIn),
    }
}

fn import_path(names: &ProgramNames, type_name: TypeName, name: &str) -> Option<String> {
    let mut modules = Vec::new();
    if let TypeName::Declared(id) = type_name {
        modules.push(ImportedModule::Program(id.module));
    }
    for module in &STANDARD_MODULES {
        modules.push(ImportedModule::Standard(module));
    }
    for module in modules {
        if let ModuleMember::Public(Meaning::Type(found)) = names.member_of(module, name)
            && found == type_name
        {
            return Some(format!("{}.{name}", names.name_of_module(module)));
        }
    }
    None
}

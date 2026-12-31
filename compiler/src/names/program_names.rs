use crate::built_in_type::BuiltInType;
use crate::modules::import_path::ImportPath;
use crate::modules::import_target::ImportTarget;
use crate::modules::module_graph::ModuleGraph;
use crate::modules::module_id::ModuleId;
use crate::modules::standard_module::standard_module;
use crate::names::built_in_name::is_built_in_type;
use crate::names::declaration_id::DeclarationId;
use crate::names::declared_name::DeclaredName;
use crate::names::import_binding::ImportBinding;
use crate::names::imported_module::ImportedModule;
use crate::names::meaning::Meaning;
use crate::names::module_member::ModuleMember;
use crate::names::module_names::ModuleNames;
use crate::names::type_name::TypeName;
use crate::parsed_source::ParsedSource;
use crate::span::Span;

pub struct ProgramNames {
    modules: Vec<ModuleNames>,
}

impl ProgramNames {
    pub fn of(graph: &ModuleGraph) -> ProgramNames {
        let mut modules = Vec::new();
        for module in &graph.modules {
            modules.push(ModuleNames::without_imports(module));
        }
        let mut names = ProgramNames { modules };
        for index in 0..graph.modules.len() {
            names.bind_imports(graph, ModuleId(index));
        }
        names
    }

    fn bind_imports(&mut self, graph: &ModuleGraph, module: ModuleId) {
        let Ok(parsed) = &graph.module(module).parsed else {
            return;
        };
        for import in &parsed.tree.imports {
            let path = ImportPath::of(&parsed.source, import);
            let meaning = self.meaning_of_import(graph, &path);
            let imports = &mut self.modules[module.0].imports;
            match imports.get_mut(path.last()) {
                Some(earlier) => earlier.meaning = Meaning::Unknown,
                None => {
                    let binding = ImportBinding {
                        offset: path.start_of_last,
                        is_of_type: path.ends_like_a_type(),
                        meaning,
                    };
                    imports.insert(String::from(path.last()), binding);
                }
            }
        }
    }

    fn meaning_of_import(&self, graph: &ModuleGraph, path: &ImportPath) -> Meaning {
        match graph.target_of(path) {
            ImportTarget::StandardLibrary => meaning_in_standard_library(path),
            ImportTarget::Module(module) if graph.module(module).parsed.is_ok() => {
                Meaning::Module(ImportedModule::Program(module))
            }
            ImportTarget::NameIn(module) => match self.declared_type(module, path.last()) {
                Some(type_name) => Meaning::Type(type_name),
                None => Meaning::Unknown,
            },
            ImportTarget::Module(_) | ImportTarget::Missing => Meaning::Unknown,
        }
    }

    pub fn module(&self, id: ModuleId) -> &ModuleNames {
        &self.modules[id.0]
    }

    pub fn declared(&self, id: DeclarationId) -> &DeclaredName {
        &self.module(id.module).declared[id.index]
    }

    pub fn method_of(&self, owner: DeclarationId, name: &str) -> Option<DeclarationId> {
        let receivers = self.module(owner.module).methods.get(name)?;
        let index = receivers.get(&self.declared(owner).name)?;
        Some(DeclarationId {
            module: owner.module,
            index: *index,
        })
    }

    pub fn methods_named(&self, module: ModuleId, name: &str) -> Vec<DeclarationId> {
        let mut methods = Vec::new();
        if let Some(receivers) = self.module(module).methods.get(name) {
            for index in receivers.values() {
                methods.push(DeclarationId {
                    module,
                    index: *index,
                });
            }
        }
        methods
    }

    pub fn type_named(&self, module: ModuleId, name: &str) -> Option<TypeName> {
        let candidates = [
            self.declared_type(module, name),
            self.imported_type(module, name),
            built_in_type(name),
        ];
        let mut found = None;
        for candidate in candidates {
            if found.is_none() {
                found = candidate;
            } else if candidate.is_some() {
                found = Some(TypeName::Unknown);
            }
        }
        found
    }

    pub fn type_at_path(&self, module: ModuleId, parsed: &ParsedSource, path: &[Span]) -> TypeName {
        let name = parsed.source.text_of(path[0]);
        if path.len() == 1 {
            return self.type_named(module, name).unwrap_or(TypeName::Unknown);
        }
        let Some(import) = self.module(module).imports.get(name) else {
            return TypeName::Unknown;
        };
        let Meaning::Module(imported) = import.meaning else {
            return TypeName::Unknown;
        };
        match self.member_of(imported, parsed.source.text_of(path[1])) {
            ModuleMember::Public(Meaning::Type(type_name)) if path.len() == 2 => type_name,
            _ => TypeName::Unknown,
        }
    }

    fn declared_type(&self, module: ModuleId, name: &str) -> Option<TypeName> {
        let names = self.module(module);
        let declaration = names.declarations.get(name)?;
        if declaration.is_ambiguous {
            return Some(TypeName::Unknown);
        }
        if !names.declared[declaration.first].kind.is_type() {
            return None;
        }
        Some(TypeName::Declared(DeclarationId {
            module,
            index: declaration.first,
        }))
    }

    fn imported_type(&self, module: ModuleId, name: &str) -> Option<TypeName> {
        match self.module(module).imports.get(name)?.meaning {
            Meaning::Type(type_name) => Some(type_name),
            Meaning::Unknown => Some(TypeName::Unknown),
            Meaning::Module(_) if is_built_in_type(name) => Some(TypeName::Unknown),
            Meaning::Module(_) | Meaning::Value => None,
        }
    }

    pub fn name_of_module(&self, module: ImportedModule) -> String {
        match module {
            ImportedModule::Program(id) => self.module(id).module_name.dotted(),
            ImportedModule::Standard(standard) => String::from(standard.name),
        }
    }

    pub fn member_of(&self, module: ImportedModule, name: &str) -> ModuleMember {
        match module {
            ImportedModule::Program(id) => self.member_of_program_module(id, name),
            ImportedModule::Standard(standard) => {
                if let Some(standard_type) = standard.type_named(name) {
                    ModuleMember::Public(Meaning::Type(TypeName::Standard(standard_type)))
                } else if standard.function_named(name).is_some() {
                    ModuleMember::Public(Meaning::Value)
                } else {
                    ModuleMember::Missing
                }
            }
        }
    }

    fn member_of_program_module(&self, id: ModuleId, name: &str) -> ModuleMember {
        let names = self.module(id);
        let Some(declaration) = names.declarations.get(name) else {
            return if names.methods.contains_key(name) {
                ModuleMember::Method
            } else {
                ModuleMember::Missing
            };
        };
        if declaration.is_ambiguous {
            ModuleMember::Public(Meaning::Unknown)
        } else if !names.declared[declaration.first].is_public {
            ModuleMember::Private
        } else if let Some(type_name) = self.declared_type(id, name) {
            ModuleMember::Public(Meaning::Type(type_name))
        } else {
            ModuleMember::Public(Meaning::Value)
        }
    }
}

fn built_in_type(name: &str) -> Option<TypeName> {
    let built_in_type = BuiltInType::of_name(name)?;
    Some(TypeName::BuiltIn(built_in_type))
}

fn meaning_in_standard_library(path: &ImportPath) -> Meaning {
    if let Some(module) = standard_module(&path.whole().dotted()) {
        return Meaning::Module(ImportedModule::Standard(module));
    }
    if let Some(module) = standard_module(&path.before_last().dotted())
        && let Some(standard_type) = module.type_named(path.last())
    {
        return Meaning::Type(TypeName::Standard(standard_type));
    }
    Meaning::Unknown
}

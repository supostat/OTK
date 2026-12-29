use std::collections::{BTreeMap, BTreeSet};

use crate::modules::module::Module;
use crate::modules::module_name::ModuleName;
use crate::names::declared_kind::DeclaredKind;
use crate::names::declared_name::DeclaredName;
use crate::names::import_binding::ImportBinding;
use crate::names::named_declaration::NamedDeclaration;
use crate::parsed_source::ParsedSource;
use crate::syntax::declaration::Declaration;
use crate::syntax::declaration_kind::DeclarationKind;
use crate::syntax::function::Function;

const RECEIVER: &str = "self";

pub struct ModuleNames {
    pub module_name: ModuleName,
    pub declared: Vec<DeclaredName>,
    pub declarations: BTreeMap<String, NamedDeclaration>,
    pub methods: BTreeMap<String, BTreeMap<String, usize>>,
    pub imports: BTreeMap<String, ImportBinding>,
}

impl ModuleNames {
    pub fn without_imports(module: &Module) -> ModuleNames {
        let mut names = ModuleNames {
            module_name: module.name.clone(),
            declared: Vec::new(),
            declarations: BTreeMap::new(),
            methods: BTreeMap::new(),
            imports: BTreeMap::new(),
        };
        if let Ok(parsed) = &module.parsed {
            for declaration in &parsed.tree.declarations {
                names.add(parsed, declaration);
            }
        }
        names
    }

    fn add(&mut self, parsed: &ParsedSource, declaration: &Declaration) {
        let Some(name_span) = declaration.kind.name() else {
            return;
        };
        let index = self.declared.len();
        let name = String::from(parsed.source.text_of(name_span));
        let receiver = receiver_of(parsed, &declaration.kind);
        match receiver {
            Some(type_name) => {
                let types = self.methods.entry(name.clone()).or_default();
                types.entry(type_name).or_insert(index);
            }
            None => self.add_declaration(&name, index),
        }
        self.declared.push(DeclaredName {
            name,
            offset: name_span.start,
            is_public: declaration.is_public,
            kind: declared_kind(parsed, &declaration.kind),
        });
    }

    fn add_declaration(&mut self, name: &str, index: usize) {
        match self.declarations.get_mut(name) {
            Some(earlier) => earlier.is_ambiguous = true,
            None => {
                let declaration = NamedDeclaration {
                    first: index,
                    is_ambiguous: false,
                };
                self.declarations.insert(String::from(name), declaration);
            }
        }
    }

    pub fn declared_as(&self, name: &str) -> Option<&DeclaredName> {
        match self.declarations.get(name) {
            Some(declaration) => Some(&self.declared[declaration.first]),
            None => None,
        }
    }

    pub fn module_import(&self, name: &str) -> Option<&ImportBinding> {
        let import = self.imports.get(name)?;
        if import.is_of_type {
            None
        } else {
            Some(import)
        }
    }

    pub fn has_function(&self, name: &str) -> bool {
        match self.declared_as(name) {
            Some(declared) => matches!(declared.kind, DeclaredKind::Function),
            None => false,
        }
    }

    pub fn enumeration_with_variant(&self, variant: &str) -> Option<&str> {
        for declared in &self.declared {
            if let DeclaredKind::Enumeration { variants } = &declared.kind
                && variants.contains(variant)
            {
                return Some(&declared.name);
            }
        }
        None
    }
}

pub fn receiver_type(parsed: &ParsedSource, function: &Function) -> Option<String> {
    let first = function.parameters.first()?;
    if parsed.source.text_of(first.name) != RECEIVER {
        return None;
    }
    let path = &parsed.tree.type_reference(first.declared_type).path;
    Some(parsed.source.dotted_text(path))
}

fn receiver_of(parsed: &ParsedSource, declaration: &DeclarationKind) -> Option<String> {
    match declaration {
        DeclarationKind::Function(function) => receiver_type(parsed, function),
        _ => None,
    }
}

fn declared_kind(parsed: &ParsedSource, declaration: &DeclarationKind) -> DeclaredKind {
    let mut members = BTreeSet::new();
    match declaration {
        DeclarationKind::Structure(structure) => {
            for field in &structure.fields {
                members.insert(String::from(parsed.source.text_of(field.name)));
            }
            DeclaredKind::Structure { fields: members }
        }
        DeclarationKind::Enumeration(enumeration) => {
            for variant in &enumeration.variants {
                members.insert(String::from(parsed.source.text_of(variant.name)));
            }
            DeclaredKind::Enumeration { variants: members }
        }
        DeclarationKind::Refinement(_) => DeclaredKind::Refinement,
        DeclarationKind::Constant(_) => DeclaredKind::Constant,
        DeclarationKind::Function(_) if receiver_of(parsed, declaration).is_some() => {
            DeclaredKind::Method
        }
        DeclarationKind::Function(_) | DeclarationKind::Test(_) => DeclaredKind::Function,
    }
}

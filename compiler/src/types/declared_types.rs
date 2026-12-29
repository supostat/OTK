use std::collections::BTreeMap;

use crate::modules::module_graph::ModuleGraph;
use crate::modules::module_id::ModuleId;
use crate::modules::standard_module::STANDARD_MODULES;
use crate::modules::standard_type::StandardType;
use crate::names::declaration_id::DeclarationId;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::declaration_kind::DeclarationKind;
use crate::syntax::enumeration::Enumeration;
use crate::syntax::function::Function;
use crate::syntax::refinement::Refinement;
use crate::syntax::structure::Structure;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::declaration_types::DeclarationTypes;
use crate::types::field_type::FieldType;
use crate::types::function_types::FunctionTypes;
use crate::types::parameter_type::ParameterType;
use crate::types::part_answers::PartAnswers;
use crate::types::refinement_base::base_of_refinement;
use crate::types::type_answer::TypeAnswer;
use crate::types::type_arena::TypeArena;
use crate::types::type_question::TypeQuestion;
use crate::types::type_references::{type_of_name, type_of_reference};
use crate::types::variant_types::VariantTypes;

pub struct DeclaredTypes {
    pub arena: TypeArena,
    modules: Vec<Vec<DeclarationTypes>>,
    standard: BTreeMap<&'static StandardType, Vec<VariantTypes>>,
}

impl DeclaredTypes {
    pub fn of(graph: &ModuleGraph, names: &ProgramNames) -> DeclaredTypes {
        let mut types = DeclaredTypes {
            arena: TypeArena::with_types_of_no_value(),
            modules: Vec::new(),
            standard: BTreeMap::new(),
        };
        for module in &STANDARD_MODULES {
            for standard in module.types {
                types.add_standard_type(standard);
            }
        }
        for (index, module) in graph.modules.iter().enumerate() {
            let mut declarations = Vec::new();
            if let Ok(parsed) = &module.parsed {
                for declaration in &parsed.tree.declarations {
                    declarations.extend(types.types_of_declaration(
                        names,
                        ModuleId(index),
                        parsed,
                        &declaration.kind,
                    ));
                }
            }
            types.modules.push(declarations);
        }
        types
    }

    fn add_standard_type(&mut self, standard: &'static StandardType) {
        let receiver = self.arena.add(CheckedType::Standard(standard));
        let mut variants = Vec::new();
        for variant in standard.variants {
            let mut payload = Vec::new();
            for form in variant.payload {
                payload.push(self.arena.add_form(*form, receiver, &[]));
            }
            variants.push(VariantTypes {
                name: String::from(variant.name),
                payload,
            });
        }
        self.standard.insert(standard, variants);
    }

    fn types_of_declaration(
        &mut self,
        names: &ProgramNames,
        module: ModuleId,
        parsed: &ParsedSource,
        declaration: &DeclarationKind,
    ) -> Option<DeclarationTypes> {
        let types = match declaration {
            DeclarationKind::Constant(constant) => DeclarationTypes::Constant(type_of_reference(
                &mut self.arena,
                names,
                module,
                parsed,
                constant.declared_type,
            )),
            DeclarationKind::Structure(structure) => {
                self.types_of_structure(names, module, parsed, structure)
            }
            DeclarationKind::Enumeration(enumeration) => {
                self.types_of_enumeration(names, module, parsed, enumeration)
            }
            DeclarationKind::Refinement(refinement) => {
                self.types_of_refinement(names, module, parsed, refinement)
            }
            DeclarationKind::Function(function) => {
                self.types_of_function(names, module, parsed, function)
            }
            DeclarationKind::Test(_) => return None,
        };
        Some(types)
    }

    fn types_of_structure(
        &mut self,
        names: &ProgramNames,
        module: ModuleId,
        parsed: &ParsedSource,
        structure: &Structure,
    ) -> DeclarationTypes {
        let mut fields = Vec::new();
        for field in &structure.fields {
            fields.push(FieldType {
                name: String::from(parsed.source.text_of(field.name)),
                declared_type: type_of_reference(
                    &mut self.arena,
                    names,
                    module,
                    parsed,
                    field.declared_type,
                ),
            });
        }
        DeclarationTypes::Structure(fields)
    }

    fn types_of_enumeration(
        &mut self,
        names: &ProgramNames,
        module: ModuleId,
        parsed: &ParsedSource,
        enumeration: &Enumeration,
    ) -> DeclarationTypes {
        let mut variants = Vec::new();
        for variant in &enumeration.variants {
            let mut payload = Vec::new();
            for part in &variant.payload {
                payload.push(type_of_reference(
                    &mut self.arena,
                    names,
                    module,
                    parsed,
                    *part,
                ));
            }
            variants.push(VariantTypes {
                name: String::from(parsed.source.text_of(variant.name)),
                payload,
            });
        }
        DeclarationTypes::Enumeration(variants)
    }

    fn types_of_refinement(
        &mut self,
        names: &ProgramNames,
        module: ModuleId,
        parsed: &ParsedSource,
        refinement: &Refinement,
    ) -> DeclarationTypes {
        DeclarationTypes::Refinement(base_of_refinement(
            &mut self.arena,
            names,
            module,
            parsed,
            refinement,
        ))
    }

    fn types_of_function(
        &mut self,
        names: &ProgramNames,
        module: ModuleId,
        parsed: &ParsedSource,
        function: &Function,
    ) -> DeclarationTypes {
        let mut parameters = Vec::new();
        for parameter in &function.parameters {
            parameters.push(ParameterType {
                mode: parameter.mode,
                name: String::from(parsed.source.text_of(parameter.name)),
                declared_type: type_of_reference(
                    &mut self.arena,
                    names,
                    module,
                    parsed,
                    parameter.declared_type,
                ),
            });
        }
        let mut result = None;
        if let Some(reference) = function.result {
            result = Some(type_of_reference(
                &mut self.arena,
                names,
                module,
                parsed,
                reference,
            ));
        }
        let mut fails = Vec::new();
        for name in function.error_names() {
            fails.push(type_of_name(&mut self.arena, names, module, parsed, *name));
        }
        DeclarationTypes::Function(FunctionTypes {
            parameters,
            result,
            fails,
        })
    }

    pub fn declaration(&self, id: DeclarationId) -> &DeclarationTypes {
        &self.modules[id.module.0][id.index]
    }

    pub fn variants_of(&self, owner: CheckedType) -> &[VariantTypes] {
        match owner {
            CheckedType::Standard(standard) => self.variants_of_standard_type(standard),
            CheckedType::Declared(id) => match self.declaration(id) {
                DeclarationTypes::Enumeration(variants) => variants,
                _ => &[],
            },
            _ => &[],
        }
    }

    pub fn payload_of_variant(&self, owner: CheckedType, name: &str) -> Option<Vec<CheckedTypeId>> {
        for variant in self.variants_of(owner) {
            if variant.name == name {
                return Some(variant.payload.clone());
            }
        }
        None
    }

    pub fn errors_of(&self, function: DeclarationId) -> &[CheckedTypeId] {
        match self.declaration(function) {
            DeclarationTypes::Function(function) => &function.fails,
            _ => &[],
        }
    }

    pub fn fields_of(&self, owner: CheckedType) -> &[FieldType] {
        if let CheckedType::Declared(id) = owner
            && let DeclarationTypes::Structure(fields) = self.declaration(id)
        {
            return fields;
        }
        &[]
    }

    pub fn type_of_field(&self, owner: CheckedType, name: &str) -> Option<CheckedTypeId> {
        for field in self.fields_of(owner) {
            if field.name == name {
                return Some(field.declared_type);
            }
        }
        None
    }

    pub fn without_refinement(&self, id: CheckedTypeId) -> CheckedType {
        let checked_type = self.arena.checked_type(id);
        if let CheckedType::Declared(declaration) = checked_type
            && let DeclarationTypes::Refinement(base) = self.declaration(declaration)
        {
            return self.arena.checked_type(*base);
        }
        checked_type
    }

    pub fn declarations_of_types(&self) -> Vec<DeclarationId> {
        let mut found = Vec::new();
        for (module, declarations) in self.modules.iter().enumerate() {
            for (index, declaration) in declarations.iter().enumerate() {
                if declaration.is_type() {
                    found.push(DeclarationId {
                        module: ModuleId(module),
                        index,
                    });
                }
            }
        }
        found
    }

    pub fn variants_of_standard_type(&self, standard: &'static StandardType) -> &[VariantTypes] {
        &self.standard[standard]
    }

    pub fn ask(&self, question: TypeQuestion, types: Vec<CheckedTypeId>) -> PartAnswers {
        let mut answers = PartAnswers::default();
        let mut waiting = types;
        waiting.reverse();
        while let Some(id) = waiting.pop() {
            let checked_type = self.arena.checked_type(id);
            match question.answer(checked_type) {
                TypeAnswer::Yes => {}
                TypeAnswer::No => {
                    answers.refusing.get_or_insert(id);
                }
                TypeAnswer::AsItsKey => waiting.push(checked_type.arguments()[0]),
                TypeAnswer::AsItsParts => {
                    if let CheckedType::Declared(declaration) = checked_type {
                        answers.declared.push(declaration);
                    } else {
                        waiting.extend(self.parts_of(checked_type).into_iter().rev());
                    }
                }
            }
        }
        answers
    }

    fn parts_of(&self, checked_type: CheckedType) -> Vec<CheckedTypeId> {
        let CheckedType::Standard(standard) = checked_type else {
            return checked_type.arguments();
        };
        let mut parts = Vec::new();
        for variant in self.variants_of_standard_type(standard) {
            parts.extend_from_slice(&variant.payload);
        }
        parts
    }
}

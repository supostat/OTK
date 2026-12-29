use std::collections::{BTreeMap, BTreeSet};

use crate::modules::module_graph::ModuleGraph;
use crate::names::declaration_id::DeclarationId;
use crate::names::program_names::ProgramNames;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::declared_types::DeclaredTypes;
use crate::types::recursive_types::cycles_of_types;
use crate::types::type_question::TypeQuestion;
use crate::types::type_refusals::refusing_parts;

pub struct ProgramTypes {
    pub declared: DeclaredTypes,
    cycles: BTreeMap<DeclarationId, Vec<DeclarationId>>,
    refusals: BTreeMap<TypeQuestion, BTreeMap<DeclarationId, CheckedTypeId>>,
}

impl ProgramTypes {
    pub fn of(graph: &ModuleGraph, names: &ProgramNames) -> ProgramTypes {
        let mut declared = DeclaredTypes::of(graph, names);
        let cycles = cycles_of_types(&declared);
        let mut recursive = BTreeSet::new();
        for cycle in cycles.values() {
            recursive.extend(cycle);
        }
        let mut refusals = BTreeMap::new();
        for question in TypeQuestion::ABOUT_DECLARED_TYPES {
            refusals.insert(
                question,
                refusing_parts(&mut declared, question, &recursive),
            );
        }
        ProgramTypes {
            declared,
            cycles,
            refusals,
        }
    }

    pub fn cycle_from(&self, first: DeclarationId) -> Option<&Vec<DeclarationId>> {
        self.cycles.get(&first)
    }

    pub fn holds_without_indirection(&self, id: CheckedTypeId, held: DeclarationId) -> bool {
        let answers = self.declared.ask(TypeQuestion::HasFiniteSize, vec![id]);
        answers.declared.contains(&held)
    }

    pub fn is_copyable(&self, id: CheckedTypeId) -> bool {
        self.refusing_part(TypeQuestion::IsCopyable, id).is_none()
    }

    pub fn has_clone(&self, id: CheckedTypeId) -> bool {
        self.refusing_part(TypeQuestion::HasClone, id).is_none()
    }

    pub fn has_equality(&self, id: CheckedTypeId) -> bool {
        !self.holds_pool(id)
    }

    pub fn holds_pool(&self, id: CheckedTypeId) -> bool {
        self.refusing_part(TypeQuestion::HasEquality, id).is_some()
    }

    pub fn is_ordered(&self, id: CheckedTypeId) -> bool {
        self.declared.arena.checked_type(id).is_ordered()
    }

    pub fn part_refused_as_key(&self, id: CheckedTypeId) -> Option<CheckedTypeId> {
        self.refusing_part(TypeQuestion::IsMapKey, id)
    }

    fn refusing_part(&self, question: TypeQuestion, id: CheckedTypeId) -> Option<CheckedTypeId> {
        let answers = self.declared.ask(question, vec![id]);
        if answers.refusing.is_some() {
            return answers.refusing;
        }
        for declaration in &answers.declared {
            if let Some(refusing) = self.refusals[&question].get(declaration) {
                return Some(*refusing);
            }
        }
        None
    }
}

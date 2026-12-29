use std::collections::BTreeSet;

use crate::connected_groups::connected_groups;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::name_use::NameUse;
use crate::names::declaration_id::DeclarationId;
use crate::names::program_names::ProgramNames;
use crate::types::callee::Callee;

pub struct FunctionGroup<Name> {
    pub members: Vec<usize>,
    pub functions: BTreeSet<DeclarationId>,
    pub passes_names_to_itself: bool,
    used: BTreeSet<Name>,
}

impl<Name: Ord> FunctionGroup<Name> {
    pub fn all_in(
        facts: &[DeclarationFacts],
        called: &[Vec<usize>],
        uses_in: impl Fn(&DeclarationFacts) -> Vec<NameUse<Name>>,
    ) -> Vec<FunctionGroup<Name>> {
        let mut groups = Vec::new();
        for members in connected_groups(called) {
            let mut group = FunctionGroup {
                functions: members.iter().filter_map(|node| facts[*node].id).collect(),
                passes_names_to_itself: false,
                used: BTreeSet::new(),
                members,
            };
            for node in group.members.clone() {
                for found in uses_in(&facts[node]) {
                    group.add(found);
                }
            }
            groups.push(group);
        }
        groups
    }

    fn add(&mut self, found: NameUse<Name>) {
        match found.callee {
            Some(Callee::Declared(id)) if self.functions.contains(&id) => {
                self.passes_names_to_itself = true;
            }
            _ => {
                self.used.insert(found.name);
            }
        }
    }

    pub fn uses(&self, name: &Name) -> bool {
        self.used.contains(name)
    }

    pub fn starts_with(&self, function: Option<DeclarationId>) -> bool {
        self.functions.first().copied() == function
    }

    pub fn text(&self, names: &ProgramNames) -> String {
        let mut functions = Vec::new();
        for function in &self.functions {
            functions.push(format!("`{}`", names.declared(*function).name));
        }
        functions.join(", ")
    }
}

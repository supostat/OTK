use std::collections::{BTreeMap, BTreeSet};

use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::name_use::NameUse;
use crate::names::declaration_id::DeclarationId;
use crate::names::program_names::ProgramNames;
use crate::types::callee::Callee;

pub struct FunctionGroup<Name> {
    functions: BTreeSet<DeclarationId>,
    used: BTreeSet<Name>,
    declared_by: BTreeMap<Name, BTreeSet<DeclarationId>>,
    passed_by: BTreeMap<Name, BTreeSet<DeclarationId>>,
}

impl<Name: Ord> FunctionGroup<Name> {
    pub fn of(
        members: &[usize],
        facts: &[DeclarationFacts],
        names_declared_by: impl Fn(DeclarationId) -> Vec<Name>,
        uses_in: impl Fn(&DeclarationFacts) -> Vec<NameUse<Name>>,
    ) -> FunctionGroup<Name> {
        let mut group = FunctionGroup {
            functions: members.iter().filter_map(|node| facts[*node].id).collect(),
            used: BTreeSet::new(),
            declared_by: BTreeMap::new(),
            passed_by: BTreeMap::new(),
        };
        for node in members {
            let declaration = &facts[*node];
            for found in uses_in(declaration) {
                group.add_use(declaration.id, found);
            }
            if let Some(function) = declaration.id {
                for name in names_declared_by(function) {
                    group.declared_by.entry(name).or_default().insert(function);
                }
            }
        }
        group
    }

    fn add_use(&mut self, user: Option<DeclarationId>, found: NameUse<Name>) {
        match (found.callee, user) {
            (Some(Callee::Declared(callee)), Some(user)) if self.functions.contains(&callee) => {
                self.passed_by.entry(found.name).or_default().insert(user);
            }
            _ => {
                self.used.insert(found.name);
            }
        }
    }

    pub fn uses(&self, name: &Name) -> bool {
        self.used.contains(name)
    }

    pub fn first_with(&self, name: &Name) -> Option<DeclarationId> {
        self.declared_by.get(name)?.first().copied()
    }

    pub fn is_declared_by_several(&self, name: &Name) -> bool {
        self.declared_by
            .get(name)
            .is_some_and(|functions| functions.len() > 1)
    }

    pub fn is_passed_by(&self, function: Option<DeclarationId>, name: &Name) -> bool {
        match (self.passed_by.get(name), function) {
            (Some(functions), Some(function)) => functions.contains(&function),
            _ => false,
        }
    }

    pub fn functions_with(&self, names: &ProgramNames, name: &Name) -> String {
        let mut functions = Vec::new();
        for function in self.declared_by.get(name).into_iter().flatten() {
            functions.push(format!("`{}`", names.declared(*function).name));
        }
        functions.join(", ")
    }
}

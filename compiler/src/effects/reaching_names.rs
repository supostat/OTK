use std::collections::{BTreeMap, BTreeSet};

use crate::connected_groups::{sources_of, visit_from};
use crate::effects::call_graph::{declarations_that_give_effects, declarations_that_give_errors};
use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::declared_effects::DeclaredEffects;
use crate::effects::effect::Effect;
use crate::effects::recorded_call::RecordedCall;
use crate::names::declaration_id::DeclarationId;
use crate::types::callee::Callee;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::program_types::ProgramTypes;

pub struct ReachingNames<Name> {
    listed: BTreeSet<(DeclarationId, Name)>,
}

impl<Name: Ord + Copy> ReachingNames<Name> {
    fn of(
        facts: &[DeclarationFacts],
        has_unknown_facts: &[bool],
        called: &[Vec<usize>],
        names_listed_by: impl Fn(DeclarationId) -> Vec<Name>,
        names_brought_by: impl Fn(&DeclarationFacts) -> Vec<Name>,
    ) -> ReachingNames<Name> {
        let mut functions_that_list: BTreeMap<Name, Vec<(usize, DeclarationId)>> = BTreeMap::new();
        let mut declarations_that_bring: BTreeMap<Name, Vec<usize>> = BTreeMap::new();
        for (node, declaration) in facts.iter().enumerate() {
            for name in names_brought_by(declaration) {
                declarations_that_bring.entry(name).or_default().push(node);
            }
            if let Some(function) = declaration.id {
                for name in names_listed_by(function) {
                    let functions = functions_that_list.entry(name).or_default();
                    functions.push((node, function));
                }
            }
        }
        let callers = sources_of(called);
        let mut listed = BTreeSet::new();
        for (name, functions) in functions_that_list {
            let mut is_reached = has_unknown_facts.to_vec();
            for node in declarations_that_bring.get(&name).into_iter().flatten() {
                visit_from(*node, &callers, &mut is_reached);
            }
            for (node, function) in functions {
                if is_reached[node] {
                    listed.insert((function, name));
                }
            }
        }
        ReachingNames { listed }
    }

    pub fn may_come_from(&self, callee: Callee, name: Name) -> bool {
        match callee {
            Callee::Declared(function) => self.listed.contains(&(function, name)),
            Callee::Unknown | Callee::WithoutBody | Callee::WithEffect(_) => true,
        }
    }
}

impl ReachingNames<Effect> {
    pub fn among_effects(
        effects: &DeclaredEffects,
        facts: &[DeclarationFacts],
        has_unknown_facts: &[bool],
    ) -> ReachingNames<Effect> {
        let called = declarations_that_give_effects(facts);
        let listed_by = |function| Vec::from_iter(effects.of_function(function).iter().copied());
        ReachingNames::of(
            facts,
            has_unknown_facts,
            &called,
            listed_by,
            |declaration| declaration.body.effects_of_the_library(),
        )
    }
}

impl ReachingNames<CheckedTypeId> {
    pub fn among_errors(
        types: &ProgramTypes,
        facts: &[DeclarationFacts],
        has_unknown_facts: &[bool],
    ) -> ReachingNames<CheckedTypeId> {
        let called = declarations_that_give_errors(facts);
        let listed_by = |function| types.declared.errors_of(function).to_vec();
        ReachingNames::of(
            facts,
            has_unknown_facts,
            &called,
            listed_by,
            |declaration| declaration.body.errors_of_its_own(),
        )
    }

    pub fn errors_of(&self, call: &RecordedCall) -> Vec<CheckedTypeId> {
        let mut errors = call.fails.clone();
        errors.retain(|error| self.may_come_from(call.callee, *error));
        errors
    }
}

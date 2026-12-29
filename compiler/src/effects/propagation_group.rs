use std::collections::BTreeSet;

use crate::connected_groups::connected_groups;
use crate::effects::call_graph::declarations_with_propagated_errors;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::raised_error::RaisedError;
use crate::names::declaration_id::DeclarationId;
use crate::types::callee::Callee;
use crate::types::checked_type_id::CheckedTypeId;

pub struct PropagationGroup {
    pub members: Vec<usize>,
    pub functions: BTreeSet<DeclarationId>,
    pub passes_errors_to_itself: bool,
    raised: BTreeSet<CheckedTypeId>,
}

impl PropagationGroup {
    pub fn all_in(facts: &[DeclarationFacts]) -> Vec<PropagationGroup> {
        let mut groups = Vec::new();
        for members in connected_groups(&declarations_with_propagated_errors(facts)) {
            groups.push(PropagationGroup::of(facts, members));
        }
        groups
    }

    fn of(facts: &[DeclarationFacts], members: Vec<usize>) -> PropagationGroup {
        let mut group = PropagationGroup {
            functions: members.iter().filter_map(|node| facts[*node].id).collect(),
            passes_errors_to_itself: false,
            raised: BTreeSet::new(),
            members,
        };
        for node in &group.members {
            for raised in facts[*node].body.raised_errors() {
                if comes_from(&raised, &group.functions) {
                    group.passes_errors_to_itself = true;
                } else {
                    group.raised.insert(raised.error);
                }
            }
        }
        group
    }

    pub fn raises(&self, error: CheckedTypeId) -> bool {
        self.raised.contains(&error)
    }
}

fn comes_from(raised: &RaisedError, functions: &BTreeSet<DeclarationId>) -> bool {
    match raised.propagated_from.map(|call| call.callee) {
        Some(Callee::Declared(id)) => functions.contains(&id),
        _ => false,
    }
}

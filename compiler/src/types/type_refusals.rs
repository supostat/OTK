use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::names::declaration_id::DeclarationId;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::declaration_types::DeclarationTypes;
use crate::types::declared_types::DeclaredTypes;
use crate::types::type_question::TypeQuestion;

pub fn refusing_parts(
    types: &mut DeclaredTypes,
    question: TypeQuestion,
    recursive: &BTreeSet<DeclarationId>,
) -> BTreeMap<DeclarationId, CheckedTypeId> {
    let mut refusals = BTreeMap::new();
    let mut waiting = VecDeque::new();
    let mut holders: BTreeMap<DeclarationId, Vec<DeclarationId>> = BTreeMap::new();
    for declaration in types.declarations_of_types() {
        if recursive.contains(&declaration) {
            continue;
        }
        if question == TypeQuestion::IsMapKey && is_refinement(types, declaration) {
            let refinement = types.arena.add(CheckedType::Declared(declaration));
            refusals.insert(declaration, refinement);
            waiting.push_back(declaration);
            continue;
        }
        let answers = types.ask(question, types.declaration(declaration).parts());
        if let Some(refusing) = answers.refusing {
            refusals.insert(declaration, refusing);
            waiting.push_back(declaration);
        }
        for held in answers.declared {
            holders.entry(held).or_default().push(declaration);
        }
    }
    while let Some(refused) = waiting.pop_front() {
        let refusing = refusals[&refused];
        let Some(holders_of_refused) = holders.get(&refused) else {
            continue;
        };
        for holder in holders_of_refused {
            if !refusals.contains_key(holder) {
                refusals.insert(*holder, refusing);
                waiting.push_back(*holder);
            }
        }
    }
    refusals
}

fn is_refinement(types: &DeclaredTypes, declaration: DeclarationId) -> bool {
    matches!(
        types.declaration(declaration),
        DeclarationTypes::Refinement(_)
    )
}

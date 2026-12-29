use std::collections::BTreeMap;

use crate::names::declaration_cycles::cycles_of_declarations;
use crate::names::declaration_id::DeclarationId;
use crate::types::declared_types::DeclaredTypes;
use crate::types::type_question::TypeQuestion;

pub fn cycles_of_types(types: &DeclaredTypes) -> BTreeMap<DeclarationId, Vec<DeclarationId>> {
    let declarations = types.declarations_of_types();
    let mut held = Vec::new();
    for declaration in &declarations {
        let parts = types.declaration(*declaration).parts();
        held.push(types.ask(TypeQuestion::HasFiniteSize, parts).declared);
    }
    cycles_of_declarations(&declarations, &held)
}

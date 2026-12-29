use std::collections::BTreeMap;

use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::recorded_call::RecordedCall;
use crate::types::callee::Callee;

pub fn called_declarations(facts: &[DeclarationFacts]) -> Vec<Vec<usize>> {
    declarations_called_by(facts, |_| true)
}

pub fn declarations_with_propagated_errors(facts: &[DeclarationFacts]) -> Vec<Vec<usize>> {
    declarations_called_by(facts, |call| call.propagation().is_some())
}

fn declarations_called_by(
    facts: &[DeclarationFacts],
    is_included: impl Fn(&RecordedCall) -> bool,
) -> Vec<Vec<usize>> {
    let mut nodes = BTreeMap::new();
    for (node, declaration) in facts.iter().enumerate() {
        if let Some(id) = declaration.id {
            nodes.insert(id, node);
        }
    }
    let mut called = Vec::new();
    for declaration in facts {
        let mut called_here = Vec::new();
        for call in &declaration.body.calls {
            if let Callee::Declared(id) = call.callee
                && is_included(call)
            {
                called_here.push(nodes[&id]);
            }
        }
        called.push(called_here);
    }
    called
}

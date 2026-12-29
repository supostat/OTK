use std::collections::BTreeMap;

use crate::effects::declaration_facts::DeclarationFacts;
use crate::types::callee::Callee;

pub fn called_declarations(facts: &[DeclarationFacts]) -> Vec<Vec<usize>> {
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
            if let Callee::Declared(id) = call.callee {
                called_here.push(nodes[&id]);
            }
        }
        called.push(called_here);
    }
    called
}

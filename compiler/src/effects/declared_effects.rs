use std::collections::{BTreeMap, BTreeSet};

use crate::effects::body_facts::BodyFacts;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::effect::Effect;
use crate::effects::reaching_names::ReachingNames;
use crate::effects::recorded_call::RecordedCall;
use crate::effects::used_effect::UsedEffect;
use crate::effects::written_effect::WrittenEffect;
use crate::modules::module_graph::ModuleGraph;
use crate::names::declaration_id::DeclarationId;
use crate::types::callee::Callee;

pub struct DeclaredEffects {
    of_functions: BTreeMap<DeclarationId, BTreeSet<Effect>>,
}

impl DeclaredEffects {
    pub fn of(graph: &ModuleGraph, facts: &[DeclarationFacts]) -> DeclaredEffects {
        let mut of_functions = BTreeMap::new();
        for declaration in facts {
            if let Some(id) = declaration.id
                && let Ok(parsed) = &graph.module(declaration.module).parsed
            {
                let written = WrittenEffect::known_in(parsed, declaration.position);
                let effects = written.iter().map(|written| written.effect);
                of_functions.insert(id, effects.collect());
            }
        }
        DeclaredEffects { of_functions }
    }

    pub fn that_may_come(&self, reaching: &ReachingNames<Effect>) -> DeclaredEffects {
        let mut of_functions = self.of_functions.clone();
        for (function, effects) in &mut of_functions {
            let callee = Callee::Declared(*function);
            effects.retain(|effect| reaching.may_come_from(callee, *effect));
        }
        DeclaredEffects { of_functions }
    }

    pub fn of_callee(&self, callee: Callee) -> BTreeSet<Effect> {
        match callee {
            Callee::Unknown | Callee::WithoutBody => BTreeSet::new(),
            Callee::WithEffect(effect) => BTreeSet::from([effect]),
            Callee::Declared(id) => self.of_function(id).clone(),
        }
    }

    pub fn of_function(&self, id: DeclarationId) -> &BTreeSet<Effect> {
        &self.of_functions[&id]
    }

    pub fn is_effect_in_a_condition(&self, call: &RecordedCall) -> bool {
        call.is_in_condition && !self.of_callee(call.callee).is_empty()
    }

    pub fn used_in<'body>(&self, body: &'body BodyFacts) -> Vec<UsedEffect<'body>> {
        let mut used = Vec::new();
        for call in &body.calls {
            if !call.is_in_condition {
                for effect in self.of_callee(call.callee) {
                    used.push(UsedEffect { effect, call });
                }
            }
        }
        used
    }
}

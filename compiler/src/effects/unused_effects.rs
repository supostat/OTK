use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::effects::call_graph::called_declarations;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::declared_effects::DeclaredEffects;
use crate::effects::effect::Effect;
use crate::effects::function_group::FunctionGroup;
use crate::effects::function_groups::FunctionGroups;
use crate::effects::name_use::NameUse;
use crate::effects::removal_fix::fix_of_remaining_names;
use crate::effects::written_effect::WrittenEffect;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::specification_key::SpecificationKey;

pub fn groups_by_effects(
    effects: &DeclaredEffects,
    facts: &[DeclarationFacts],
) -> FunctionGroups<Effect> {
    let called = called_declarations(facts);
    let declared_by = |function| Vec::from_iter(effects.of_function(function).iter().copied());
    FunctionGroups::of(facts, &called, declared_by, |declaration| {
        let mut uses = Vec::new();
        for used in effects.used_in(&declaration.body) {
            uses.push(NameUse {
                name: used.effect,
                callee: Some(used.call.callee),
            });
        }
        uses
    })
}

pub fn unused_effects(
    names: &ProgramNames,
    parsed: &ParsedSource,
    declaration: &DeclarationFacts,
    group: &FunctionGroup<Effect>,
) -> Vec<Diagnostic> {
    let mut earlier = BTreeSet::new();
    let mut found = Vec::new();
    for written in WrittenEffect::known_in(parsed, declaration.position) {
        let effect = written.effect;
        let is_repeated = !earlier.insert(effect);
        let is_used = group.uses(&effect);
        let message = match (is_used, is_repeated) {
            (true, true) => format!(
                "`{}` is written twice in `needs`: remove this one",
                effect.name()
            ),
            (false, false) if group.first_with(&effect) == declaration.id => {
                message_about(names, declaration, group, effect)
            }
            _ => continue,
        };
        let mut diagnostic = Diagnostic::at(
            &parsed.source,
            DiagnosticCode::UnusedEffect,
            written.name.start,
            message,
        );
        let effects = parsed.tree.declarations[declaration.position]
            .kind
            .effect_names();
        let mut remaining = parsed.source.texts_of(effects);
        if !is_used {
            remaining.remove(effect.name());
        }
        let key = SpecificationKey::Needs;
        diagnostic.fix = fix_of_remaining_names(parsed, declaration.position, key, remaining);
        found.push(diagnostic);
    }
    found
}

fn message_about(
    names: &ProgramNames,
    declaration: &DeclarationFacts,
    group: &FunctionGroup<Effect>,
    effect: Effect,
) -> String {
    let name = effect.name();
    if effect == Effect::Net {
        return format!("no function needs `{name}` yet: remove it from `needs`");
    }
    if group.is_declared_by_several(&effect) {
        return format!(
            "{} need `{name}` only to call each other, and nothing uses it: remove it from `needs` of each",
            group.functions_with(names, &effect)
        );
    }
    let owner = declaration.text(names);
    if group.is_passed_by(declaration.id, &effect) {
        format!(
            "{owner} needs `{name}` only to call itself, and nothing uses it: remove it from `needs`"
        )
    } else {
        format!("{owner} never uses `{name}`: remove it from `needs`")
    }
}

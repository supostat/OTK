use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::effects::call_graph::called_declarations;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::declared_effects::DeclaredEffects;
use crate::effects::effect::Effect;
use crate::effects::function_group::FunctionGroup;
use crate::effects::name_use::NameUse;
use crate::effects::written_effect::WrittenEffect;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;

pub fn groups_by_effects(
    effects: &DeclaredEffects,
    facts: &[DeclarationFacts],
) -> Vec<FunctionGroup<Effect>> {
    FunctionGroup::all_in(facts, &called_declarations(facts), |declaration| {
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
        let message = match (group.uses(&effect), is_repeated) {
            (true, true) => format!(
                "`{}` is written twice in `needs`: remove this one",
                effect.name()
            ),
            (false, false) if group.starts_with(declaration.id) => {
                message_about(names, declaration, group, effect)
            }
            _ => continue,
        };
        found.push(Diagnostic::at(
            &parsed.source,
            DiagnosticCode::UnusedEffect,
            written.name.start,
            message,
        ));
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
    if group.functions.len() > 1 {
        return format!(
            "{} need `{name}` only to call each other, and nothing uses it: remove it from `needs` of each",
            group.text(names)
        );
    }
    let owner = declaration.text(names);
    if group.passes_names_to_itself {
        format!(
            "{owner} needs `{name}` only to call itself, and nothing uses it: remove it from `needs`"
        )
    } else {
        format!("{owner} never uses `{name}`: remove it from `needs`")
    }
}

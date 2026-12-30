use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::effects::callee_name::written_name;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::declared_effects::DeclaredEffects;
use crate::effects::effect::Effect;
use crate::effects::function_group::FunctionGroup;
use crate::effects::recorded_call::RecordedCall;
use crate::effects::set_fix::fix_of_set;
use crate::effects::written_effect::WrittenEffect;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::specification_key::SpecificationKey;
use crate::types::name_denotation::object_name;

pub fn wrong_effects(
    names: &ProgramNames,
    effects: &DeclaredEffects,
    group: &FunctionGroup<Effect>,
    parsed: &ParsedSource,
    declaration: &DeclarationFacts,
) -> Vec<Diagnostic> {
    let mut found = effects_of_conditions(effects, parsed, declaration);
    let unknown = unknown_effects(parsed, declaration);
    if unknown.is_empty() {
        found.extend(missing_effects(names, effects, group, parsed, declaration));
    }
    found.extend(unknown);
    found
}

fn effects_of_conditions(
    effects: &DeclaredEffects,
    parsed: &ParsedSource,
    declaration: &DeclarationFacts,
) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for call in &declaration.body.calls {
        if effects.is_effect_in_a_condition(call) {
            let name = written_name(parsed, call.written_callee);
            let needed = effect_list(effects.of_callee(call.callee));
            found.push(Diagnostic::at(
                &parsed.source,
                DiagnosticCode::EffectInCondition,
                start_of_name(parsed, call),
                format!(
                    "`{name}` needs {needed}, and a condition calls only pure functions: move this call into a body"
                ),
            ));
        }
    }
    found
}

fn unknown_effects(parsed: &ParsedSource, declaration: &DeclarationFacts) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for span in parsed.tree.declarations[declaration.position]
        .kind
        .effect_names()
    {
        let name = parsed.source.text_of(*span);
        if Effect::of_name(name).is_none() {
            let known = effect_list(Effect::ALL);
            found.push(Diagnostic::at(
                &parsed.source,
                DiagnosticCode::UnknownEffect,
                span.start,
                format!("there is no effect `{name}`; the effects are {known}"),
            ));
        }
    }
    found
}

fn missing_effects(
    names: &ProgramNames,
    effects: &DeclaredEffects,
    group: &FunctionGroup<Effect>,
    parsed: &ParsedSource,
    declaration: &DeclarationFacts,
) -> Option<Diagnostic> {
    let mut known = BTreeSet::new();
    for written in WrittenEffect::known_in(parsed, declaration.position) {
        known.insert(written.effect);
    }
    let mut used = effects.used_in(&declaration.body);
    used.sort_by_key(|used| start_of_name(parsed, used.call));
    used.retain(|used| group.uses(&used.effect) && known.insert(used.effect));
    let first = used.first()?;
    let caller = declaration.text(names);
    let callee = written_name(parsed, first.call.written_callee);
    let effect = first.effect.name();
    let mut message =
        format!("{caller} calls `{callee}` but `{effect}` is not listed in `needs` of its @spec");
    let others: BTreeSet<Effect> = used[1..].iter().map(|used| used.effect).collect();
    if !others.is_empty() {
        message = format!("{message}; `needs` also lacks {}", effect_list(others));
    }
    let mut diagnostic = Diagnostic::at(
        &parsed.source,
        DiagnosticCode::EffectNotDeclared,
        start_of_name(parsed, first.call),
        message,
    );
    let needed = known.iter().map(|effect| effect.name()).collect();
    let key = SpecificationKey::Needs;
    diagnostic.fix = fix_of_set(parsed, declaration.position, key, needed);
    Some(diagnostic)
}

fn start_of_name(parsed: &ParsedSource, call: &RecordedCall) -> usize {
    object_name(parsed, call.written_callee).start
}

fn effect_list(effects: impl IntoIterator<Item = Effect>) -> String {
    let mut names = Vec::new();
    for effect in effects {
        names.push(format!("`{}`", effect.name()));
    }
    names.join(", ")
}

use crate::effects::effect::Effect;
use crate::parsed_source::ParsedSource;
use crate::span::Span;

pub struct WrittenEffect {
    pub name: Span,
    pub effect: Effect,
}

impl WrittenEffect {
    pub fn known_in(parsed: &ParsedSource, declaration: usize) -> Vec<WrittenEffect> {
        let mut known = Vec::new();
        for name in parsed.tree.declarations[declaration].kind.effect_names() {
            if let Some(effect) = Effect::of_name(parsed.source.text_of(*name)) {
                known.push(WrittenEffect {
                    name: *name,
                    effect,
                });
            }
        }
        known
    }
}

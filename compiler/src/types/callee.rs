use crate::effects::effect::Effect;
use crate::names::declaration_id::DeclarationId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callee {
    Unknown,
    WithoutBody,
    WithEffect(Effect),
    Declared(DeclarationId),
}

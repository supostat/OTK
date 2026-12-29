use crate::span::Span;
use crate::types::member_use::MemberUse;

#[derive(Clone, Copy)]
pub struct MemberAccess {
    pub name: Span,
    pub member_use: MemberUse,
}

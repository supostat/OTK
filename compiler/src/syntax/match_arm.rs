use crate::span::Span;
use crate::syntax::arm_body::ArmBody;
use crate::syntax::pattern::Pattern;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchArm {
    pub alternatives: Vec<Pattern>,
    pub body: ArmBody,
    pub span: Span,
}

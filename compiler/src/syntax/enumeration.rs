use crate::span::Span;
use crate::syntax::variant::Variant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enumeration {
    pub name: Span,
    pub variants: Vec<Variant>,
    pub body: Span,
}

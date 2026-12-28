use crate::span::Span;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameSet {
    pub names: Vec<Span>,
    pub body: Span,
}

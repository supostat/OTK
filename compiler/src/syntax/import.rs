use crate::span::Span;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Import {
    pub path: Vec<Span>,
    pub span: Span,
}

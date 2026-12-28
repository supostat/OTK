use crate::span::Span;
use crate::syntax::type_id::TypeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variant {
    pub documentation: Vec<Span>,
    pub name: Span,
    pub payload: Vec<TypeId>,
    pub span: Span,
}

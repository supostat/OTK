use crate::span::Span;
use crate::syntax::type_id::TypeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeReference {
    pub path: Vec<Span>,
    pub arguments: Vec<TypeId>,
    pub span: Span,
}

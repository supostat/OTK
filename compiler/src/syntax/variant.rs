use crate::span::Span;
use crate::syntax::type_id::TypeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variant {
    pub name: Span,
    pub payload: Vec<TypeId>,
    pub span: Span,
}

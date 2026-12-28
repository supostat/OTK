use crate::span::Span;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::type_id::TypeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Constant {
    pub name: Span,
    pub declared_type: TypeId,
    pub value: ExpressionId,
}

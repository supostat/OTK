use crate::span::Span;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::type_id::TypeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalVariable {
    pub name: Span,
    pub declared_type: Option<TypeId>,
    pub value: ExpressionId,
}

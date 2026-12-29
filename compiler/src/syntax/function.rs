use crate::span::Span;
use crate::syntax::block::Block;
use crate::syntax::parameter::Parameter;
use crate::syntax::specification::Specification;
use crate::syntax::type_id::TypeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub name: Span,
    pub specification: Option<Specification>,
    pub parameters: Vec<Parameter>,
    pub parameter_list: Span,
    pub result: Option<TypeId>,
    pub body: Block,
}

impl Function {
    pub fn error_names(&self) -> &[Span] {
        match &self.specification {
            Some(specification) => specification.error_names(),
            None => &[],
        }
    }
}

use crate::span::Span;
use crate::syntax::constant::Constant;
use crate::syntax::enumeration::Enumeration;
use crate::syntax::function::Function;
use crate::syntax::refinement::Refinement;
use crate::syntax::specification::Specification;
use crate::syntax::structure::Structure;
use crate::syntax::test_block::TestBlock;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclarationKind {
    Constant(Constant),
    Structure(Structure),
    Enumeration(Enumeration),
    Refinement(Refinement),
    Function(Function),
    Test(TestBlock),
}

impl DeclarationKind {
    pub fn name(&self) -> Option<Span> {
        match self {
            DeclarationKind::Constant(constant) => Some(constant.name),
            DeclarationKind::Structure(structure) => Some(structure.name),
            DeclarationKind::Enumeration(enumeration) => Some(enumeration.name),
            DeclarationKind::Refinement(refinement) => Some(refinement.name),
            DeclarationKind::Function(function) => Some(function.name),
            DeclarationKind::Test(_) => None,
        }
    }

    pub fn specification(&self) -> Option<&Specification> {
        match self {
            DeclarationKind::Function(function) => function.specification.as_ref(),
            DeclarationKind::Test(test) => test.specification.as_ref(),
            DeclarationKind::Constant(_)
            | DeclarationKind::Structure(_)
            | DeclarationKind::Enumeration(_)
            | DeclarationKind::Refinement(_) => None,
        }
    }

    pub fn effect_names(&self) -> &[Span] {
        match self.specification() {
            Some(specification) => specification.effect_names(),
            None => &[],
        }
    }

    pub fn error_names(&self) -> &[Span] {
        match self.specification() {
            Some(specification) => specification.error_names(),
            None => &[],
        }
    }
}

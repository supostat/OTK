use crate::span::Span;
use crate::syntax::argument::Argument;
use crate::syntax::binary_operator::BinaryOperator;
use crate::syntax::block::Block;
use crate::syntax::else_branch::ElseBranch;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::field_initializer::FieldInitializer;
use crate::syntax::literal::Literal;
use crate::syntax::match_arm::MatchArm;
use crate::syntax::type_id::TypeId;
use crate::syntax::unary_operator::UnaryOperator;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExpressionKind {
    Literal(Literal),
    Name,
    Type(TypeId),
    Vector(Vec<ExpressionId>),
    Parenthesized(ExpressionId),
    StructLiteral {
        name: Span,
        fields: Vec<FieldInitializer>,
        body: Span,
    },
    Binary {
        operator: BinaryOperator,
        left: ExpressionId,
        right: ExpressionId,
    },
    Unary {
        operator: UnaryOperator,
        operand: ExpressionId,
    },
    Call {
        callee: ExpressionId,
        arguments: Vec<Argument>,
        body: Span,
    },
    Member {
        object: ExpressionId,
        name: Span,
    },
    Index {
        collection: ExpressionId,
        index: ExpressionId,
    },
    Propagate(ExpressionId),
    Try(ExpressionId),
    If {
        condition: ExpressionId,
        then_block: Block,
        else_branch: Option<ElseBranch>,
    },
    Match {
        moves_subject: bool,
        subject: ExpressionId,
        arms: Vec<MatchArm>,
        body: Span,
    },
    Return(Option<ExpressionId>),
    Fail(ExpressionId),
    Break,
    Continue,
}

use std::collections::BTreeSet;

use crate::names::built_in_name::is_option_variant;
use crate::names::control_flow::{block_never_ends, never_returns};
use crate::parsed_source::ParsedSource;
use crate::syntax::argument::Argument;
use crate::syntax::arm_body::ArmBody;
use crate::syntax::block::Block;
use crate::syntax::else_branch::ElseBranch;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::literal::Literal;
use crate::syntax::match_arm::MatchArm;
use crate::syntax::statement_id::StatementId;
use crate::syntax::statement_kind::StatementKind;
use crate::syntax::unary_operator::UnaryOperator;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TypeStrength {
    NeverEnds,
    NeedsContext,
    HoldsNumbers,
    Number,
    Known,
}

pub fn strength_of_expression(
    parsed: &ParsedSource,
    loops_with_break: &BTreeSet<StatementId>,
    id: ExpressionId,
) -> TypeStrength {
    let expression = parsed.tree.expression(id);
    match &expression.kind {
        ExpressionKind::Return(_)
        | ExpressionKind::Fail(_)
        | ExpressionKind::Break
        | ExpressionKind::Continue => TypeStrength::NeverEnds,
        ExpressionKind::Literal(Literal::Integer) => TypeStrength::Number,
        ExpressionKind::Name if is_option_variant(parsed.source.text_of(expression.span)) => {
            TypeStrength::NeedsContext
        }
        ExpressionKind::Vector(elements) => {
            strength_of_container(parsed, loops_with_break, elements)
        }
        ExpressionKind::Parenthesized(inner)
        | ExpressionKind::Unary {
            operator: UnaryOperator::Negate,
            operand: inner,
        } => strength_of_expression(parsed, loops_with_break, *inner),
        ExpressionKind::Binary {
            operator,
            left,
            right,
        } if operator.is_arithmetic() => {
            let left_strength = strength_of_expression(parsed, loops_with_break, *left);
            left_strength.max(strength_of_expression(parsed, loops_with_break, *right))
        }
        ExpressionKind::Call {
            callee, arguments, ..
        } => strength_of_call(parsed, loops_with_break, *callee, arguments),
        ExpressionKind::If {
            then_block,
            else_branch: Some(else_branch),
            ..
        } => {
            let then_strength = strength_of_block(parsed, loops_with_break, then_block);
            then_strength.max(strength_of_else(parsed, loops_with_break, else_branch))
        }
        ExpressionKind::Match { arms, .. } => {
            let mut strongest = TypeStrength::NeverEnds;
            for arm in arms {
                strongest = strongest.max(strength_of_arm(parsed, loops_with_break, arm));
            }
            strongest
        }
        _ => TypeStrength::Known,
    }
}

pub fn strongest_of(strengths: &[TypeStrength]) -> Option<usize> {
    let mut strongest = None;
    let mut greatest = TypeStrength::NeverEnds;
    for (index, strength) in strengths.iter().enumerate() {
        if strongest.is_none() || *strength > greatest {
            strongest = Some(index);
            greatest = *strength;
        }
    }
    strongest
}

pub fn follows_a_number(strengths: &[TypeStrength], index: usize) -> bool {
    strengths[..index].contains(&TypeStrength::Number)
}

fn strength_of_container(
    parsed: &ParsedSource,
    loops_with_break: &BTreeSet<StatementId>,
    elements: &[ExpressionId],
) -> TypeStrength {
    let mut strongest = TypeStrength::NeedsContext;
    for element in elements {
        strongest = strongest.max(strength_of_expression(parsed, loops_with_break, *element));
    }
    if strongest == TypeStrength::Number {
        TypeStrength::HoldsNumbers
    } else {
        strongest
    }
}

fn strength_of_call(
    parsed: &ParsedSource,
    loops_with_break: &BTreeSet<StatementId>,
    callee: ExpressionId,
    arguments: &[Argument],
) -> TypeStrength {
    if never_returns(parsed, callee) {
        return TypeStrength::NeverEnds;
    }
    let callee = parsed.tree.expression(callee);
    if matches!(callee.kind, ExpressionKind::Name)
        && is_option_variant(parsed.source.text_of(callee.span))
        && arguments.len() == 1
    {
        return strength_of_container(parsed, loops_with_break, &[arguments[0].value]);
    }
    TypeStrength::Known
}

pub fn strength_of_else(
    parsed: &ParsedSource,
    loops_with_break: &BTreeSet<StatementId>,
    else_branch: &ElseBranch,
) -> TypeStrength {
    match else_branch {
        ElseBranch::Block(block) => strength_of_block(parsed, loops_with_break, block),
        ElseBranch::If(expression) => strength_of_expression(parsed, loops_with_break, *expression),
    }
}

pub fn strength_of_arm(
    parsed: &ParsedSource,
    loops_with_break: &BTreeSet<StatementId>,
    arm: &MatchArm,
) -> TypeStrength {
    match &arm.body {
        ArmBody::Expression(expression) => {
            strength_of_expression(parsed, loops_with_break, *expression)
        }
        ArmBody::Block(block) => strength_of_block(parsed, loops_with_break, block),
    }
}

pub fn strength_of_block(
    parsed: &ParsedSource,
    loops_with_break: &BTreeSet<StatementId>,
    block: &Block,
) -> TypeStrength {
    if block_never_ends(parsed, loops_with_break, block) {
        return TypeStrength::NeverEnds;
    }
    if let Some(last) = block.statements.last()
        && let StatementKind::Expression(expression) = parsed.tree.statement(*last).kind
    {
        return strength_of_expression(parsed, loops_with_break, expression);
    }
    TypeStrength::Known
}

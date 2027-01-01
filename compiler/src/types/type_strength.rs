use crate::names::built_in_name::is_option_variant;
use crate::parsed_source::ParsedSource;
use crate::syntax::argument::Argument;
use crate::syntax::arm_body::ArmBody;
use crate::syntax::block::Block;
use crate::syntax::else_branch::ElseBranch;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::literal::Literal;
use crate::syntax::match_arm::MatchArm;
use crate::syntax::statement_kind::StatementKind;
use crate::syntax::unary_operator::UnaryOperator;
use crate::types::code_end::CodeEnd;
use crate::types::control_flow::{ControlFlow, never_returns};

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
    control_flow: &ControlFlow,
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
        ExpressionKind::Vector(elements) => strength_of_container(parsed, control_flow, elements),
        ExpressionKind::Parenthesized(inner)
        | ExpressionKind::Unary {
            operator: UnaryOperator::Negate,
            operand: inner,
        } => strength_of_expression(parsed, control_flow, *inner),
        ExpressionKind::Binary {
            operator,
            left,
            right,
        } if operator.is_arithmetic() => {
            let left_strength = strength_of_expression(parsed, control_flow, *left);
            left_strength.max(strength_of_expression(parsed, control_flow, *right))
        }
        ExpressionKind::Call {
            callee, arguments, ..
        } => strength_of_call(parsed, control_flow, *callee, arguments),
        ExpressionKind::If {
            then_block,
            else_branch: Some(else_branch),
            ..
        } => {
            let then_strength = strength_of_block(parsed, control_flow, then_block);
            then_strength.max(strength_of_else(parsed, control_flow, else_branch))
        }
        ExpressionKind::Match { arms, .. } => {
            let mut strongest = TypeStrength::NeverEnds;
            for arm in arms {
                strongest = strongest.max(strength_of_arm(parsed, control_flow, arm));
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

pub fn first_number_before(strengths: &[TypeStrength], index: usize) -> Option<usize> {
    strengths[..index]
        .iter()
        .position(|strength| *strength == TypeStrength::Number)
}

fn strength_of_container(
    parsed: &ParsedSource,
    control_flow: &ControlFlow,
    elements: &[ExpressionId],
) -> TypeStrength {
    let mut strongest = TypeStrength::NeedsContext;
    for element in elements {
        strongest = strongest.max(strength_of_expression(parsed, control_flow, *element));
    }
    if strongest == TypeStrength::Number {
        TypeStrength::HoldsNumbers
    } else {
        strongest
    }
}

fn strength_of_call(
    parsed: &ParsedSource,
    control_flow: &ControlFlow,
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
        return strength_of_container(parsed, control_flow, &[arguments[0].value]);
    }
    TypeStrength::Known
}

pub fn strength_of_else(
    parsed: &ParsedSource,
    control_flow: &ControlFlow,
    else_branch: &ElseBranch,
) -> TypeStrength {
    match else_branch {
        ElseBranch::Block(block) => strength_of_block(parsed, control_flow, block),
        ElseBranch::If(expression) => strength_of_expression(parsed, control_flow, *expression),
    }
}

pub fn strength_of_arm(
    parsed: &ParsedSource,
    control_flow: &ControlFlow,
    arm: &MatchArm,
) -> TypeStrength {
    match &arm.body {
        ArmBody::Expression(expression) => {
            strength_of_expression(parsed, control_flow, *expression)
        }
        ArmBody::Block(block) => strength_of_block(parsed, control_flow, block),
    }
}

pub fn strength_of_block(
    parsed: &ParsedSource,
    control_flow: &ControlFlow,
    block: &Block,
) -> TypeStrength {
    let end = control_flow.end_of_block(parsed, block);
    if end != CodeEnd::NeverReached
        && let Some(last) = block.statements.last()
        && let StatementKind::Expression(expression) = parsed.tree.statement(*last).kind
    {
        return strength_of_expression(parsed, control_flow, expression);
    }
    if end == CodeEnd::Reached {
        TypeStrength::Known
    } else {
        TypeStrength::NeverEnds
    }
}

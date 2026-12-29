use std::collections::BTreeSet;

use crate::parsed_source::ParsedSource;
use crate::syntax::arm_body::ArmBody;
use crate::syntax::block::Block;
use crate::syntax::else_branch::ElseBranch;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::match_arm::MatchArm;
use crate::syntax::statement_id::StatementId;
use crate::syntax::statement_kind::StatementKind;

const ENDLESS_CONDITION: &str = "true";
const FUNCTION_THAT_NEVER_RETURNS: &str = "panic";

pub fn statement_never_ends(
    parsed: &ParsedSource,
    loops_with_break: &BTreeSet<StatementId>,
    id: StatementId,
) -> bool {
    match &parsed.tree.statement(id).kind {
        StatementKind::Let(variable) | StatementKind::Var(variable) => {
            expression_never_ends(parsed, loops_with_break, variable.value)
        }
        StatementKind::Assign { value, .. } => {
            expression_never_ends(parsed, loops_with_break, *value)
        }
        StatementKind::While { condition, .. } => {
            has_text(parsed, *condition, ENDLESS_CONDITION) && !loops_with_break.contains(&id)
        }
        StatementKind::For { .. } => false,
        StatementKind::Assert(expression) | StatementKind::Expression(expression) => {
            expression_never_ends(parsed, loops_with_break, *expression)
        }
    }
}

fn expression_never_ends(
    parsed: &ParsedSource,
    loops_with_break: &BTreeSet<StatementId>,
    id: ExpressionId,
) -> bool {
    match &parsed.tree.expression(id).kind {
        ExpressionKind::Return(_)
        | ExpressionKind::Fail(_)
        | ExpressionKind::Break
        | ExpressionKind::Continue => true,
        ExpressionKind::Parenthesized(inner) => {
            expression_never_ends(parsed, loops_with_break, *inner)
        }
        ExpressionKind::Call { callee, .. } => never_returns(parsed, *callee),
        ExpressionKind::If {
            then_block,
            else_branch,
            ..
        } => {
            let else_never_ends = match else_branch {
                Some(ElseBranch::Block(block)) => block_never_ends(parsed, loops_with_break, block),
                Some(ElseBranch::If(expression)) => {
                    expression_never_ends(parsed, loops_with_break, *expression)
                }
                None => false,
            };
            else_never_ends && block_never_ends(parsed, loops_with_break, then_block)
        }
        ExpressionKind::Match { arms, .. } => arms_never_end(parsed, loops_with_break, arms),
        _ => false,
    }
}

fn arms_never_end(
    parsed: &ParsedSource,
    loops_with_break: &BTreeSet<StatementId>,
    arms: &[MatchArm],
) -> bool {
    for arm in arms {
        let never_ends = match &arm.body {
            ArmBody::Expression(expression) => {
                expression_never_ends(parsed, loops_with_break, *expression)
            }
            ArmBody::Block(block) => block_never_ends(parsed, loops_with_break, block),
        };
        if !never_ends {
            return false;
        }
    }
    !arms.is_empty()
}

pub fn block_never_ends(
    parsed: &ParsedSource,
    loops_with_break: &BTreeSet<StatementId>,
    block: &Block,
) -> bool {
    for statement in &block.statements {
        if statement_never_ends(parsed, loops_with_break, *statement) {
            return true;
        }
    }
    false
}

pub fn never_returns(parsed: &ParsedSource, callee: ExpressionId) -> bool {
    has_text(parsed, callee, FUNCTION_THAT_NEVER_RETURNS)
}

fn has_text(parsed: &ParsedSource, id: ExpressionId, text: &str) -> bool {
    parsed.source.text_of(parsed.tree.expression(id).span) == text
}

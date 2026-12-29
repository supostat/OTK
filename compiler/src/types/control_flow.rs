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
use crate::types::code_end::CodeEnd;

const ENDLESS_CONDITION: &str = "true";
const FUNCTION_THAT_NEVER_RETURNS: &str = "panic";

pub struct ControlFlow {
    loops_with_break: BTreeSet<StatementId>,
    complete_matches: BTreeSet<ExpressionId>,
}

impl ControlFlow {
    pub fn with_loops(loops_with_break: BTreeSet<StatementId>) -> ControlFlow {
        ControlFlow {
            loops_with_break,
            complete_matches: BTreeSet::new(),
        }
    }

    pub fn add_complete_match(&mut self, id: ExpressionId) {
        self.complete_matches.insert(id);
    }

    pub fn end_of_block(&self, parsed: &ParsedSource, block: &Block) -> CodeEnd {
        let mut end = CodeEnd::Reached;
        for statement in &block.statements {
            end = end.max(self.end_of_statement(parsed, *statement));
        }
        end
    }

    pub fn end_of_statement(&self, parsed: &ParsedSource, id: StatementId) -> CodeEnd {
        match &parsed.tree.statement(id).kind {
            StatementKind::Let(variable) | StatementKind::Var(variable) => {
                self.end_of_expression(parsed, variable.value)
            }
            StatementKind::Assign { value, .. } => self.end_of_expression(parsed, *value),
            StatementKind::While { condition, .. } => {
                let is_endless = has_text(parsed, *condition, ENDLESS_CONDITION);
                if is_endless && !self.loops_with_break.contains(&id) {
                    CodeEnd::NeverReached
                } else {
                    CodeEnd::Reached
                }
            }
            StatementKind::For { .. } => CodeEnd::Reached,
            StatementKind::Assert(expression) | StatementKind::Expression(expression) => {
                self.end_of_expression(parsed, *expression)
            }
        }
    }

    fn end_of_expression(&self, parsed: &ParsedSource, id: ExpressionId) -> CodeEnd {
        match &parsed.tree.expression(id).kind {
            ExpressionKind::Return(_)
            | ExpressionKind::Fail(_)
            | ExpressionKind::Break
            | ExpressionKind::Continue => CodeEnd::NeverReached,
            ExpressionKind::Parenthesized(inner) => self.end_of_expression(parsed, *inner),
            ExpressionKind::Call { callee, .. } if never_returns(parsed, *callee) => {
                CodeEnd::NeverReached
            }
            ExpressionKind::If {
                then_block,
                else_branch: Some(else_branch),
                ..
            } => {
                let end_of_else = match else_branch {
                    ElseBranch::Block(block) => self.end_of_block(parsed, block),
                    ElseBranch::If(expression) => self.end_of_expression(parsed, *expression),
                };
                end_of_else.min(self.end_of_block(parsed, then_block))
            }
            ExpressionKind::Match { arms, .. } if self.complete_matches.contains(&id) => {
                self.end_of_arms(parsed, arms)
            }
            ExpressionKind::Match { arms, .. } => {
                self.end_of_arms(parsed, arms).min(CodeEnd::Undecided)
            }
            _ => CodeEnd::Reached,
        }
    }

    fn end_of_arms(&self, parsed: &ParsedSource, arms: &[MatchArm]) -> CodeEnd {
        let mut ends = Vec::new();
        for arm in arms {
            ends.push(match &arm.body {
                ArmBody::Expression(expression) => self.end_of_expression(parsed, *expression),
                ArmBody::Block(block) => self.end_of_block(parsed, block),
            });
        }
        ends.into_iter().min().unwrap_or(CodeEnd::Reached)
    }
}

pub fn never_returns(parsed: &ParsedSource, callee: ExpressionId) -> bool {
    has_text(parsed, callee, FUNCTION_THAT_NEVER_RETURNS)
}

fn has_text(parsed: &ParsedSource, id: ExpressionId, text: &str) -> bool {
    parsed.source.text_of(parsed.tree.expression(id).span) == text
}

use crate::parsed_source::ParsedSource;
use crate::syntax::arm_body::ArmBody;
use crate::syntax::block::Block;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::match_arm::MatchArm;
use crate::types::checked_pattern::CheckedPattern;
use crate::types::control_flow::ControlFlow;
use crate::types::type_strength::{
    TypeStrength, strength_of_arm, strength_of_block, strength_of_expression,
};

#[derive(Clone, Copy)]
pub enum ComparedValue<'tree> {
    Expression(ExpressionId),
    Block(&'tree Block),
    Arm {
        arm: &'tree MatchArm,
        patterns: &'tree [CheckedPattern],
    },
}

impl ComparedValue<'_> {
    pub fn strength(self, parsed: &ParsedSource, control_flow: &ControlFlow) -> TypeStrength {
        match self {
            ComparedValue::Expression(id) => strength_of_expression(parsed, control_flow, id),
            ComparedValue::Block(block) => strength_of_block(parsed, control_flow, block),
            ComparedValue::Arm { arm, .. } => strength_of_arm(parsed, control_flow, arm),
        }
    }

    pub fn start(self, parsed: &ParsedSource) -> usize {
        match self {
            ComparedValue::Expression(id) => parsed.tree.expression(id).span.start,
            ComparedValue::Block(block) => start_of_block_value(parsed, block),
            ComparedValue::Arm { arm, .. } => match &arm.body {
                ArmBody::Block(block) => start_of_block_value(parsed, block),
                ArmBody::Expression(id) => parsed.tree.expression(*id).span.start,
            },
        }
    }
}

fn start_of_block_value(parsed: &ParsedSource, block: &Block) -> usize {
    match block.statements.last() {
        Some(last) => parsed.tree.statement(*last).span.start,
        None => block.span.start,
    }
}

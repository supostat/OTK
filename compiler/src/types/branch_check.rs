use crate::diagnostic_code::DiagnosticCode;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::arm_body::ArmBody;
use crate::syntax::block::Block;
use crate::syntax::else_branch::ElseBranch;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::match_arm::MatchArm;
use crate::types::block_check::{check_block, check_unused_value};
use crate::types::checked_pattern::CheckedPattern;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::expected::Expected;
use crate::types::expression_check::{check_condition, check_expression, check_value};
use crate::types::marked_type::type_named_by_arms;
use crate::types::match_check::check_patterns_of_match;
use crate::types::pattern_check::check_pattern;
use crate::types::program_types::ProgramTypes;
use crate::types::type_after_number::type_after_a_number;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_strength::{
    TypeStrength, follows_a_number, strength_of_arm, strength_of_block, strength_of_else,
    strongest_of,
};

pub fn type_of_if(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: ExpressionId,
    expected: Expected,
) -> CheckedTypeId {
    let expression = parsed.tree.expression(id);
    let ExpressionKind::If {
        condition,
        then_block,
        else_branch,
    } = &expression.kind
    else {
        return TypeArena::UNKNOWN;
    };
    check_condition(check, types, names, parsed, *condition);
    let Some(else_branch) = else_branch else {
        if expected == Expected::Discarded {
            let left = check_block(check, types, names, parsed, then_block, expected);
            return joined_type(TypeArena::NOTHING, left);
        }
        check_block(check, types, names, parsed, then_block, Expected::ANYTHING);
        if expected != Expected::ANYTHING {
            check.report(
                &parsed.source,
                DiagnosticCode::TypeMismatch,
                expression.span.start,
                String::from("expected a value, and an `if` without `else` has none"),
            );
        }
        return TypeArena::UNKNOWN;
    };
    let then_strength = strength_of_block(parsed, &check.control_flow, then_block);
    let else_strength = strength_of_else(parsed, &check.control_flow, else_branch);
    if else_strength > then_strength {
        let mut found = check_else(check, types, names, parsed, else_branch, expected);
        if expected == Expected::Value && then_strength == TypeStrength::Number {
            let start = start_of_else_value(parsed, else_branch);
            found = type_after_a_number(check, types, names, parsed, start, found);
        }
        let expected = expected.beside(&types.declared.arena, found);
        let other = check_block(check, types, names, parsed, then_block, expected);
        return joined_type(found, other);
    }
    let found = check_block(check, types, names, parsed, then_block, expected);
    let expected = expected.beside(&types.declared.arena, found);
    let other = check_else(check, types, names, parsed, else_branch, expected);
    joined_type(found, other)
}

fn check_else(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    else_branch: &ElseBranch,
    expected: Expected,
) -> CheckedTypeId {
    match else_branch {
        ElseBranch::Block(block) => check_block(check, types, names, parsed, block, expected),
        ElseBranch::If(inner) => check_expression(check, types, names, parsed, *inner, expected),
    }
}

fn joined_type(found: CheckedTypeId, other: CheckedTypeId) -> CheckedTypeId {
    if found == TypeArena::NEVER || found == TypeArena::NOTHING && other != TypeArena::NEVER {
        other
    } else {
        found
    }
}

pub fn type_of_match(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: ExpressionId,
    expected: Expected,
) -> CheckedTypeId {
    let expression = parsed.tree.expression(id);
    let ExpressionKind::Match { subject, arms, .. } = &expression.kind else {
        return TypeArena::UNKNOWN;
    };
    let found = check_value(check, types, names, parsed, *subject);
    let subject = type_named_by_arms(check, types, parsed, *subject, arms).unwrap_or(found);
    let mut patterns = Vec::new();
    for arm in arms {
        patterns.push(check_patterns(check, types, names, parsed, subject, arm));
    }
    let lacks_an_arm = check_patterns_of_match(check, types, names, parsed, id, subject, &patterns);
    let mut strengths = Vec::new();
    for arm in arms {
        strengths.push(strength_of_arm(parsed, &check.control_flow, arm));
    }
    let Some(strongest) = strongest_of(&strengths) else {
        return TypeArena::UNKNOWN;
    };
    let gives_no_type = strengths[strongest] <= TypeStrength::NeedsContext;
    let expected = match expected {
        Expected::Value if lacks_an_arm && gives_no_type => Expected::ANYTHING,
        _ => expected,
    };
    let first = &arms[strongest];
    let patterns_of_arm = &patterns[strongest];
    let mut found = check_arm(
        check,
        types,
        names,
        parsed,
        first,
        patterns_of_arm,
        expected,
    );
    if expected == Expected::Value && follows_a_number(&strengths, strongest) {
        let start = start_of_arm_value(parsed, first);
        found = type_after_a_number(check, types, names, parsed, start, found);
    }
    let expected = expected.beside(&types.declared.arena, found);
    for (index, arm) in arms.iter().enumerate() {
        if index != strongest {
            let patterns_of_arm = &patterns[index];
            let other = check_arm(check, types, names, parsed, arm, patterns_of_arm, expected);
            found = joined_type(found, other);
        }
    }
    found
}

fn start_of_else_value(parsed: &ParsedSource, else_branch: &ElseBranch) -> usize {
    match else_branch {
        ElseBranch::Block(block) => start_of_block_value(parsed, block),
        ElseBranch::If(inner) => parsed.tree.expression(*inner).span.start,
    }
}

fn start_of_arm_value(parsed: &ParsedSource, arm: &MatchArm) -> usize {
    match &arm.body {
        ArmBody::Block(block) => start_of_block_value(parsed, block),
        ArmBody::Expression(expression) => parsed.tree.expression(*expression).span.start,
    }
}

fn start_of_block_value(parsed: &ParsedSource, block: &Block) -> usize {
    match block.statements.last() {
        Some(last) => parsed.tree.statement(*last).span.start,
        None => block.span.start,
    }
}

fn check_patterns(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    subject: CheckedTypeId,
    arm: &MatchArm,
) -> Vec<CheckedPattern> {
    let mut patterns = Vec::new();
    for pattern in &arm.alternatives {
        patterns.push(check_pattern(check, types, names, parsed, subject, pattern));
    }
    patterns
}

fn check_arm(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    arm: &MatchArm,
    patterns: &[CheckedPattern],
    expected: Expected,
) -> CheckedTypeId {
    let first_local = check.locals.count();
    for pattern in patterns {
        for bound in &pattern.bound_names {
            check.declare_local(names, &bound.name, bound.bound_type);
        }
    }
    let found = match &arm.body {
        ArmBody::Block(block) => check_block(check, types, names, parsed, block, expected),
        ArmBody::Expression(expression) if expected == Expected::Discarded => {
            check_unused_value(check, types, names, parsed, *expression, false)
        }
        ArmBody::Expression(expression) => {
            check_expression(check, types, names, parsed, *expression, expected)
        }
    };
    check.locals.close_from(first_local);
    found
}

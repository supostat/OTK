use crate::diagnostic_code::DiagnosticCode;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::else_branch::ElseBranch;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::match_arm::MatchArm;
use crate::types::block_check::check_block;
use crate::types::checked_pattern::CheckedPattern;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::compared_value::ComparedValue;
use crate::types::expected::Expected;
use crate::types::expression_check::{check_condition, check_value};
use crate::types::marked_type::type_named_by_arms;
use crate::types::match_check::check_patterns_of_match;
use crate::types::matched_subject::MatchedSubject;
use crate::types::pattern_check::check_pattern;
use crate::types::program_types::ProgramTypes;
use crate::types::shared_type::{joined_type, type_shared_by};
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_strength::TypeStrength;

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
    let mut branches = vec![ComparedValue::Block(then_block)];
    add_branches_of_else(check, types, names, parsed, else_branch, &mut branches);
    type_shared_by(check, types, names, parsed, &branches, expected)
}

fn add_branches_of_else<'tree>(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &'tree ParsedSource,
    else_branch: &'tree ElseBranch,
    branches: &mut Vec<ComparedValue<'tree>>,
) {
    let mut next = else_branch;
    while let ElseBranch::If(id) = next {
        let ExpressionKind::If {
            condition,
            then_block,
            else_branch: Some(else_branch),
        } = &parsed.tree.expression(*id).kind
        else {
            branches.push(ComparedValue::Expression(*id));
            return;
        };
        check_condition(check, types, names, parsed, *condition);
        branches.push(ComparedValue::Block(then_block));
        next = else_branch;
    }
    if let ElseBranch::Block(block) = next {
        branches.push(ComparedValue::Block(block));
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
    let named = type_named_by_arms(check, types, parsed, *subject, arms);
    let subject_type = named.unwrap_or(found);
    let subject = MatchedSubject {
        subject_type,
        giver: check
            .givers
            .open(parsed.tree.expression(*subject).span.start),
    };
    let mut patterns = Vec::new();
    for arm in arms {
        patterns.push(check_patterns(check, types, names, parsed, subject, arm));
    }
    check.close_giver(subject.giver);
    let lacks_an_arm =
        check_patterns_of_match(check, types, names, parsed, id, subject_type, &patterns);
    let mut values = Vec::new();
    for (arm, patterns) in arms.iter().zip(&patterns) {
        values.push(ComparedValue::Arm { arm, patterns });
    }
    let expected = match expected {
        Expected::Value if lacks_an_arm && !has_a_value_with_a_type(check, parsed, &values) => {
            Expected::ANYTHING
        }
        _ => expected,
    };
    type_shared_by(check, types, names, parsed, &values, expected)
}

fn has_a_value_with_a_type(
    check: &TypeCheck,
    parsed: &ParsedSource,
    values: &[ComparedValue],
) -> bool {
    values
        .iter()
        .any(|value| value.strength(parsed, &check.control_flow) > TypeStrength::NeedsContext)
}

fn check_patterns(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    subject: MatchedSubject,
    arm: &MatchArm,
) -> Vec<CheckedPattern> {
    let mut patterns = Vec::new();
    for pattern in &arm.alternatives {
        patterns.push(check_pattern(check, types, names, parsed, subject, pattern));
    }
    patterns
}

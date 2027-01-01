use crate::integer_type::IntegerType;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::arm_body::ArmBody;
use crate::syntax::match_arm::MatchArm;
use crate::types::block_check::{check_block, check_unused_value};
use crate::types::checked_pattern::CheckedPattern;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::compared_value::ComparedValue;
use crate::types::expected::Expected;
use crate::types::expression_check::check_expression;
use crate::types::program_types::ProgramTypes;
use crate::types::type_after_number::is_type_of_numbers;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_giver_id::TypeGiverId;
use crate::types::type_mismatch::settled_type;
use crate::types::type_strength::{first_number_before, strongest_of};

pub fn type_shared_by(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    values: &[ComparedValue],
    expected: Expected,
) -> CheckedTypeId {
    let mut strengths = Vec::new();
    for value in values {
        strengths.push(value.strength(parsed, &check.control_flow));
    }
    let Some(strongest) = strongest_of(&strengths) else {
        return TypeArena::UNKNOWN;
    };
    let first = values[strongest];
    let mut found = check_compared_value(check, types, names, parsed, first, expected);
    let mut number = first_number_before(&strengths, strongest);
    if expected != Expected::Value || is_type_of_numbers(types, found) {
        number = None;
    }
    let place = values[number.unwrap_or(strongest)].start(parsed);
    let giver = check.givers.open(place);
    if number.is_some() {
        let integer = CheckedType::Integer(IntegerType::I64);
        let given = types.declared.arena.add(integer);
        let start = first.start(parsed);
        let expected_after = Expected::given_by(giver, given);
        settled_type(check, types, names, parsed, start, found, expected_after);
        found = given;
    }
    let expected_beside = match expected {
        Expected::Value => expected_beside_a_value(&types.declared.arena, giver, found),
        _ => expected,
    };
    for (index, value) in values.iter().enumerate() {
        if index != strongest {
            let expected = if number == Some(index) {
                expected_beside.without_giver()
            } else {
                expected_beside
            };
            let other = check_compared_value(check, types, names, parsed, *value, expected);
            found = joined_type(found, other);
        }
    }
    check.close_giver(giver);
    found
}

fn expected_beside_a_value(
    arena: &TypeArena,
    giver: TypeGiverId,
    found: CheckedTypeId,
) -> Expected {
    if found == TypeArena::NEVER || arena.is_result_of_a_needless_try(found) {
        Expected::ANYTHING
    } else {
        Expected::given_by(giver, found)
    }
}

pub fn joined_type(found: CheckedTypeId, other: CheckedTypeId) -> CheckedTypeId {
    if found == TypeArena::NEVER || found == TypeArena::NOTHING && other != TypeArena::NEVER {
        other
    } else {
        found
    }
}

fn check_compared_value(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    value: ComparedValue,
    expected: Expected,
) -> CheckedTypeId {
    match value {
        ComparedValue::Expression(id) => {
            check_expression(check, types, names, parsed, id, expected)
        }
        ComparedValue::Block(block) => check_block(check, types, names, parsed, block, expected),
        ComparedValue::Arm { arm, patterns } => {
            check_arm(check, types, names, parsed, arm, patterns, expected)
        }
    }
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

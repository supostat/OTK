use crate::names::built_in_name::{is_option_variant, is_result_variant};
use crate::parsed_source::ParsedSource;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::match_arm::MatchArm;
use crate::syntax::pattern_kind::PatternKind;
use crate::types::built_in_operations::{TRY_OPERATIONS, operation_named, operation_of_type};
use crate::types::callee::Callee;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::program_types::ProgramTypes;
use crate::types::type_check::TypeCheck;

pub fn type_named_by_arms(
    check: &TypeCheck,
    types: &mut ProgramTypes,
    parsed: &ParsedSource,
    subject: ExpressionId,
    arms: &[MatchArm],
) -> Option<CheckedTypeId> {
    let meant = type_with_the_right_mark(check, types, parsed, subject)?;
    let is_variant = match types.declared.arena.checked_type(meant) {
        CheckedType::Outcome { .. } => is_result_variant,
        CheckedType::Option(_) => is_option_variant,
        _ => return None,
    };
    let mut patterns = arms.iter().flat_map(|arm| &arm.alternatives);
    let is_named = patterns.any(|pattern| match &pattern.kind {
        PatternKind::Variant { path, .. } => {
            path.len() == 1 && is_variant(parsed.source.text_of(path[0]))
        }
        _ => false,
    });
    is_named.then_some(meant)
}

pub fn type_with_the_method(
    check: &TypeCheck,
    types: &mut ProgramTypes,
    parsed: &ParsedSource,
    object: ExpressionId,
    found: CheckedTypeId,
    method: &str,
) -> Option<CheckedTypeId> {
    let meant = type_with_the_right_mark(check, types, parsed, object)?;
    let arena = &types.declared.arena;
    let has_the_method = |checked_type| operation_of_an_outcome_or_an_option(checked_type, method);
    let is_missing = !has_the_method(arena.checked_type(found));
    (is_missing && has_the_method(arena.checked_type(meant))).then_some(meant)
}

pub fn waits_for_the_right_mark(
    check: &TypeCheck,
    types: &mut ProgramTypes,
    parsed: &ParsedSource,
    id: ExpressionId,
    found: CheckedTypeId,
) -> bool {
    type_with_the_right_mark(check, types, parsed, id).is_some_and(|meant| meant != found)
}

fn operation_of_an_outcome_or_an_option(checked_type: CheckedType, method: &str) -> bool {
    match checked_type {
        CheckedType::Outcome { .. } => operation_named(&TRY_OPERATIONS, method).is_some(),
        CheckedType::Option(_) => checked_type
            .built_in_type()
            .is_some_and(|option| operation_of_type(option, method).is_some()),
        _ => false,
    }
}

fn type_with_the_right_mark(
    check: &TypeCheck,
    types: &mut ProgramTypes,
    parsed: &ParsedSource,
    id: ExpressionId,
) -> Option<CheckedTypeId> {
    let expression = parsed.tree.expression(id);
    let called = match expression.kind {
        ExpressionKind::Propagate(inner) | ExpressionKind::Try(inner) => inner,
        ExpressionKind::Name => {
            let kept = check
                .locals
                .type_of(parsed.source.text_of(expression.span))?;
            let arena = &types.declared.arena;
            return arena.is_result_of_a_needless_try(kept).then_some(kept);
        }
        _ => id,
    };
    let ExpressionKind::Call { callee, .. } = parsed.tree.expression(called).kind else {
        return None;
    };
    let call = check.facts.calls.last()?;
    if call.written_callee != callee || call.callee == Callee::Unknown {
        return None;
    }
    match (call.mark, call.fails.is_empty()) {
        (Some(_), true) => Some(call.result),
        (None, false) => {
            let errors = call.fails.clone();
            Some(types.declared.arena.add_outcome(call.result, errors))
        }
        _ => None,
    }
}

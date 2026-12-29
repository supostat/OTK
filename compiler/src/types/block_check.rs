use crate::diagnostic_code::DiagnosticCode;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::block::Block;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::statement_kind::StatementKind;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::code_end::CodeEnd;
use crate::types::expected::Expected;
use crate::types::expression_check::check_expression;
use crate::types::program_types::ProgramTypes;
use crate::types::statement_check::check_statement;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_text::type_text;

pub fn check_block(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    block: &Block,
    expected: Expected,
) -> CheckedTypeId {
    let first_local = check.locals.count();
    let mut left = TypeArena::NOTHING;
    let mut ends_with_an_expression = false;
    let mut end = CodeEnd::Reached;
    let mut is_end_reported = false;
    for (index, id) in block.statements.iter().enumerate() {
        if end == CodeEnd::NeverReached && !is_end_reported {
            check.report(
                &parsed.source,
                DiagnosticCode::UnreachableCode,
                parsed.tree.statement(*id).span.start,
                String::from("this code is never reached: the statement before it never ends"),
            );
            is_end_reported = true;
        }
        let is_last = index + 1 == block.statements.len();
        left = TypeArena::NOTHING;
        ends_with_an_expression = false;
        match &parsed.tree.statement(*id).kind {
            StatementKind::Expression(expression) => {
                ends_with_an_expression = true;
                left = if is_last && expected != Expected::Discarded {
                    check_expression(check, types, names, parsed, *expression, expected)
                } else {
                    let follows_a_line = index > 0;
                    check_unused_value(check, types, names, parsed, *expression, follows_a_line)
                };
            }
            _ => check_statement(check, types, names, parsed, *id),
        }
        end = end.max(check.control_flow.end_of_statement(parsed, *id));
    }
    check.locals.close_from(first_local);
    if end == CodeEnd::NeverReached || end == CodeEnd::Undecided && left == TypeArena::NOTHING {
        return TypeArena::NEVER;
    }
    if expected != Expected::Discarded && !ends_with_an_expression {
        report_missing_value(check, types, names, parsed, block, expected);
        return TypeArena::UNKNOWN;
    }
    left
}

fn report_missing_value(
    check: &mut TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    block: &Block,
    expected: Expected,
) {
    let wanted = match expected {
        Expected::ANYTHING => return,
        Expected::Type(wanted) => {
            format!(
                "a value of `{}`",
                type_text(&types.declared.arena, names, wanted)
            )
        }
        Expected::Value | Expected::Discarded => String::from("a value"),
    };
    check.report(
        &parsed.source,
        DiagnosticCode::TypeMismatch,
        block.span.end - 1,
        format!("expected {wanted} at the end of this block, found none"),
    );
}

pub fn check_unused_value(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: ExpressionId,
    follows_a_line: bool,
) -> CheckedTypeId {
    let found = check_expression(check, types, names, parsed, id, Expected::Discarded);
    if !is_known_value(found) || is_reported_in_branches(parsed, id) {
        return found;
    }
    let start = parsed.tree.expression(id).span.start;
    let message = if follows_a_line && parsed.source.text[start..].starts_with('-') {
        "nobody takes this value: a line that starts with `-` does not continue the line before it; write the `-` at the end of that line"
    } else {
        "nobody takes this value: give it back with `return` or discard it with `let _ = ...`"
    };
    check.report(
        &parsed.source,
        DiagnosticCode::UnusedValue,
        start,
        String::from(message),
    );
    found
}

fn is_known_value(found: CheckedTypeId) -> bool {
    found != TypeArena::UNKNOWN && found != TypeArena::NOTHING && found != TypeArena::NEVER
}

fn is_reported_in_branches(parsed: &ParsedSource, id: ExpressionId) -> bool {
    match &parsed.tree.expression(id).kind {
        ExpressionKind::If { .. } | ExpressionKind::Match { .. } => true,
        ExpressionKind::Parenthesized(inner) => is_reported_in_branches(parsed, *inner),
        _ => false,
    }
}

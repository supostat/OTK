use crate::diagnostic_code::DiagnosticCode;
use crate::names::control_flow::statement_never_ends;
use crate::names::expression_names::check_expression;
use crate::names::local_kind::LocalKind;
use crate::names::name_check::NameCheck;
use crate::names::program_names::ProgramNames;
use crate::names::type_names::check_type;
use crate::parsed_source::ParsedSource;
use crate::syntax::block::Block;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::iterated::Iterated;
use crate::syntax::local_variable::LocalVariable;
use crate::syntax::statement_id::StatementId;
use crate::syntax::statement_kind::StatementKind;

pub fn check_block(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    block: &Block,
) {
    let first_local = check.locals.count();
    let mut is_after_the_end = false;
    let mut is_reported = false;
    for id in &block.statements {
        if is_after_the_end && !is_reported {
            check.report(
                &parsed.source,
                DiagnosticCode::UnreachableCode,
                parsed.tree.statement(*id).span.start,
                String::from("this code is never reached: the statement before it never ends"),
            );
            is_reported = true;
        }
        check_statement(check, names, parsed, *id);
        is_after_the_end =
            is_after_the_end || statement_never_ends(parsed, &check.loops_with_break, *id);
    }
    check.close_scope(&parsed.source, first_local);
}

fn check_statement(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: StatementId,
) {
    match &parsed.tree.statement(id).kind {
        StatementKind::Let(variable) | StatementKind::Var(variable) => {
            check_variable(check, names, parsed, variable);
        }
        StatementKind::Assign { place, value } => {
            check_place(check, names, parsed, *place);
            check_expression(check, names, parsed, *value);
        }
        StatementKind::While { condition, body } => {
            check_expression(check, names, parsed, *condition);
            check.enclosing_loops.push(id);
            check_block(check, names, parsed, body);
            check.enclosing_loops.pop();
        }
        StatementKind::For {
            name,
            iterated,
            body,
        } => {
            check_iterated(check, names, parsed, iterated);
            let first_local = check.locals.count();
            check.declare_local(names, &parsed.source, *name, LocalKind::LoopVariable);
            check.enclosing_loops.push(id);
            check_block(check, names, parsed, body);
            check.enclosing_loops.pop();
            check.close_scope(&parsed.source, first_local);
        }
        StatementKind::Assert(expression) | StatementKind::Expression(expression) => {
            check_expression(check, names, parsed, *expression);
        }
    }
}

fn check_variable(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    variable: &LocalVariable,
) {
    if let Some(declared_type) = variable.declared_type {
        check_type(check, names, parsed, declared_type);
    }
    check_expression(check, names, parsed, variable.value);
    check.declare_local(names, &parsed.source, variable.name, LocalKind::Variable);
}

fn check_iterated(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    iterated: &Iterated,
) {
    match iterated {
        Iterated::Collection(collection) => check_expression(check, names, parsed, *collection),
        Iterated::Range { from, to } => {
            check_expression(check, names, parsed, *from);
            check_expression(check, names, parsed, *to);
        }
    }
}

fn check_place(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    place: ExpressionId,
) {
    if !is_part_of_a_local(check, parsed, place) {
        check_expression(check, names, parsed, place);
        return;
    }
    let mut part = place;
    loop {
        let expression = parsed.tree.expression(part);
        match &expression.kind {
            ExpressionKind::Member { object, .. } => part = *object,
            ExpressionKind::Index { collection, index } => {
                check_expression(check, names, parsed, *index);
                part = *collection;
            }
            _ => {
                check.locals.assign(parsed.source.text_of(expression.span));
                return;
            }
        }
    }
}

fn is_part_of_a_local(check: &NameCheck, parsed: &ParsedSource, place: ExpressionId) -> bool {
    let mut part = place;
    loop {
        let expression = parsed.tree.expression(part);
        match &expression.kind {
            ExpressionKind::Member { object, .. } => part = *object,
            ExpressionKind::Index { collection, .. } => part = *collection,
            _ => {
                let name = parsed.source.text_of(expression.span);
                return check.locals.index_of(name).is_some();
            }
        }
    }
}

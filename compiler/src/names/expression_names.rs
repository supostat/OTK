use crate::diagnostic_code::DiagnosticCode;
use crate::names::block_names::check_block;
use crate::names::built_in_name::{is_built_in_function, is_built_in_type, is_option_variant};
use crate::names::declared_kind::DeclaredKind;
use crate::names::meaning::Meaning;
use crate::names::name_check::NameCheck;
use crate::names::name_kind::looks_like_a_type;
use crate::names::pattern_names::check_arm;
use crate::names::program_names::ProgramNames;
use crate::names::seen_names::SeenNames;
use crate::names::type_name::TypeName;
use crate::names::type_names::{check_module_member, check_type, check_type_path};
use crate::names::unknown_name::report_unknown_name;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::argument::Argument;
use crate::syntax::else_branch::ElseBranch;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::field_initializer::FieldInitializer;
use crate::syntax::literal::Literal;
use crate::text_segment::TextSegment;

const REFINEMENT_CHECK: &str = "check";

pub fn check_expression(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: ExpressionId,
) {
    let expression = parsed.tree.expression(id);
    match &expression.kind {
        ExpressionKind::Literal(literal) => check_literal(check, names, parsed, literal),
        ExpressionKind::Name => check_bare_name(check, names, parsed, expression.span),
        ExpressionKind::Type(type_id) => {
            check_type(check, names, parsed, *type_id);
        }
        ExpressionKind::Vector(elements) => {
            for element in elements {
                check_expression(check, names, parsed, *element);
            }
        }
        ExpressionKind::Parenthesized(inner)
        | ExpressionKind::Unary { operand: inner, .. }
        | ExpressionKind::Propagate(inner)
        | ExpressionKind::Try(inner)
        | ExpressionKind::Fail(inner)
        | ExpressionKind::Return(Some(inner)) => check_expression(check, names, parsed, *inner),
        ExpressionKind::Return(None) => {}
        ExpressionKind::StructLiteral { name, fields, .. } => {
            check_struct_literal(check, names, parsed, *name, fields);
        }
        ExpressionKind::Binary { left, right, .. } => {
            check_expression(check, names, parsed, *left);
            check_expression(check, names, parsed, *right);
        }
        ExpressionKind::Call {
            callee, arguments, ..
        } => {
            check_callee(check, names, parsed, *callee, arguments);
            for argument in arguments {
                check_expression(check, names, parsed, argument.value);
            }
        }
        ExpressionKind::Member { object, name } => {
            check_member(check, names, parsed, *object, *name);
        }
        ExpressionKind::Index { collection, index } => {
            check_expression(check, names, parsed, *collection);
            check_expression(check, names, parsed, *index);
        }
        ExpressionKind::If {
            condition,
            then_block,
            else_branch,
        } => {
            check_expression(check, names, parsed, *condition);
            check_block(check, names, parsed, then_block);
            match else_branch {
                Some(ElseBranch::Block(block)) => check_block(check, names, parsed, block),
                Some(ElseBranch::If(inner)) => check_expression(check, names, parsed, *inner),
                None => {}
            }
        }
        ExpressionKind::Match { subject, arms, .. } => {
            check_expression(check, names, parsed, *subject);
            for arm in arms {
                check_arm(check, names, parsed, arm);
            }
        }
        ExpressionKind::Break => {
            if let Some(innermost_loop) = check.enclosing_loops.last() {
                check.loops_with_break.insert(*innermost_loop);
            } else {
                report_outside_of_loop(check, parsed, expression.span);
            }
        }
        ExpressionKind::Continue => {
            if check.enclosing_loops.is_empty() {
                report_outside_of_loop(check, parsed, expression.span);
            }
        }
    }
}

fn report_outside_of_loop(check: &mut NameCheck, parsed: &ParsedSource, jump: Span) {
    check.report(
        &parsed.source,
        DiagnosticCode::OutsideOfLoop,
        jump.start,
        format!(
            "`{}` stands in the body of a loop only",
            parsed.source.text_of(jump)
        ),
    );
}

fn check_literal(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    literal: &Literal,
) {
    let Literal::Text(segments) = literal else {
        return;
    };
    for segment in segments {
        if let TextSegment::Path(path) = segment {
            check_interpolated_path(check, names, parsed, *path);
        }
    }
}

fn check_interpolated_path(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    path: Span,
) {
    let mut start = path.start;
    let mut segments = Vec::new();
    for name in parsed.source.text_of(path).split('.') {
        let end = start + name.len();
        segments.push(Span { start, end });
        start = end + 1;
    }
    if segments.len() == 1 {
        check_bare_name(check, names, parsed, path);
        return;
    }
    let mut meaning = meaning_before_dot(check, names, parsed, segments[0]);
    for name in &segments[1..] {
        meaning = meaning_of_member(check, names, parsed, meaning, *name);
    }
}

fn check_bare_name(check: &mut NameCheck, names: &ProgramNames, parsed: &ParsedSource, span: Span) {
    let name = parsed.source.text_of(span);
    if check.is_in_ensures && name == "result" {
        return;
    }
    let is_reserved = check.is_in_ensures && name == "old";
    if !is_reserved && (check.locals.read(name) || is_known(check, names, name)) {
        return;
    }
    report_unknown_name(check, names, parsed, span.start, name);
}

fn is_known(check: &mut NameCheck, names: &ProgramNames, name: &str) -> bool {
    let own_names = names.module(check.module);
    if own_names.imports.contains_key(name) {
        check.use_import(name);
        return true;
    }
    own_names.declared_as(name).is_some()
        || is_built_in_type(name)
        || is_built_in_function(name)
        || is_option_variant(name)
}

fn check_callee(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    callee: ExpressionId,
    arguments: &[Argument],
) {
    let expression = parsed.tree.expression(callee);
    if !matches!(expression.kind, ExpressionKind::Name) {
        check_expression(check, names, parsed, callee);
        return;
    }
    let name = parsed.source.text_of(expression.span);
    let own_names = names.module(check.module);
    let is_word_of_ensures = check.is_in_ensures && (name == "old" || name == "result");
    if is_word_of_ensures || is_built_in_function(name) || own_names.has_function(name) {
        return;
    }
    if check.locals.read(name) || is_known(check, names, name) {
        return;
    }
    if own_names.methods.contains_key(name)
        && let Some(receiver) = arguments.first()
    {
        report_method_without_dot(check, parsed, expression.span, receiver, arguments.len());
        return;
    }
    report_unknown_name(check, names, parsed, expression.span.start, name);
}

fn report_method_without_dot(
    check: &mut NameCheck,
    parsed: &ParsedSource,
    method: Span,
    receiver: &Argument,
    argument_count: usize,
) {
    let name = parsed.source.text_of(method);
    let object = parsed.tree.expression(receiver.value);
    let object_text = match object.kind {
        ExpressionKind::Name => parsed.source.text_of(object.span),
        _ => "value",
    };
    let other_arguments = if argument_count > 1 { "..." } else { "" };
    check.report(
        &parsed.source,
        DiagnosticCode::UnknownName,
        method.start,
        format!(
            "`{name}` is a method and is called with a dot: `{object_text}.{name}({other_arguments})`"
        ),
    );
}

fn check_member(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    object: ExpressionId,
    name: Span,
) -> Meaning {
    let expression = parsed.tree.expression(object);
    let meaning = match &expression.kind {
        ExpressionKind::Name => meaning_before_dot(check, names, parsed, expression.span),
        ExpressionKind::Member { object, name } => {
            check_member(check, names, parsed, *object, *name)
        }
        ExpressionKind::Type(type_id) => Meaning::Type(check_type(check, names, parsed, *type_id)),
        _ => {
            check_expression(check, names, parsed, object);
            Meaning::Value
        }
    };
    meaning_of_member(check, names, parsed, meaning, name)
}

fn meaning_before_dot(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    span: Span,
) -> Meaning {
    let name = parsed.source.text_of(span);
    let is_returned_value = check.is_in_ensures && name == "result";
    if is_returned_value || check.locals.read(name) {
        return Meaning::Value;
    }
    if let Some(type_name) = names.type_named(check.module, name) {
        check.use_import(name);
        return Meaning::Type(type_name);
    }
    if let Some(import) = names.module(check.module).imports.get(name) {
        check.use_import(name);
        return import.meaning;
    }
    if names.module(check.module).declared_as(name).is_some() || is_option_variant(name) {
        return Meaning::Value;
    }
    if looks_like_a_type(name) {
        check_type_path(check, names, parsed, &[span]);
    } else {
        report_unknown_name(check, names, parsed, span.start, name);
    }
    Meaning::Unknown
}

fn meaning_of_member(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    object: Meaning,
    name: Span,
) -> Meaning {
    match object {
        Meaning::Value | Meaning::Unknown => object,
        Meaning::Module(module) => check_module_member(check, names, parsed, module, name),
        Meaning::Type(type_name) => {
            check_member_of_type(check, names, parsed, type_name, name);
            Meaning::Value
        }
    }
}

fn check_member_of_type(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    type_name: TypeName,
    span: Span,
) {
    let name = parsed.source.text_of(span);
    let message = match type_name {
        TypeName::BuiltIn | TypeName::Unknown => return,
        TypeName::Standard(standard) => {
            if standard.variants.contains(&name) {
                return;
            }
            no_variant_message(standard.name, name)
        }
        TypeName::Declared(id) => {
            let declared = names.declared(id);
            match &declared.kind {
                DeclaredKind::Enumeration { variants } if !variants.contains(name) => {
                    no_variant_message(&declared.name, name)
                }
                DeclaredKind::Refinement if name != REFINEMENT_CHECK => format!(
                    "the type `{0}` has no function `{name}`: `{0}.check(value)` creates a value of it",
                    declared.name
                ),
                DeclaredKind::Structure { .. } => format!(
                    "the type `{0}` has no function `{name}`: a literal `{0} {{ ... }}` or an ordinary function creates a value of it",
                    declared.name
                ),
                _ => return,
            }
        }
    };
    check.report(
        &parsed.source,
        DiagnosticCode::UnknownMember,
        span.start,
        message,
    );
}

pub fn no_variant_message(type_name: &str, variant: &str) -> String {
    format!("the type `{type_name}` has no variant `{variant}`")
}

fn check_struct_literal(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    name: Span,
    fields: &[FieldInitializer],
) {
    let type_name = check_type_path(check, names, parsed, &[name]);
    let mut seen = SeenNames::default();
    for field in fields {
        let field_name = parsed.source.text_of(field.name);
        let first_offset = seen.first_offset(field_name, field.name.start);
        if first_offset != field.name.start {
            check.report_duplicate(
                &parsed.source,
                field.name.start,
                field_name,
                "given",
                first_offset,
            );
        } else if let TypeName::Declared(id) = type_name
            && let DeclaredKind::Structure { fields } = &names.declared(id).kind
            && !fields.contains(field_name)
        {
            check.report(
                &parsed.source,
                DiagnosticCode::UnknownMember,
                field.name.start,
                format!(
                    "the type `{}` has no field `{field_name}`",
                    names.declared(id).name
                ),
            );
        }
        check_expression(check, names, parsed, field.value);
    }
}

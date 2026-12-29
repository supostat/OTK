use std::collections::BTreeSet;

use crate::diagnostic_code::DiagnosticCode;
use crate::names::arm_names::ArmNames;
use crate::names::block_names::check_block;
use crate::names::built_in_name::{is_option_variant, is_result_variant};
use crate::names::declared_kind::DeclaredKind;
use crate::names::expression_names::{check_expression, no_variant_message};
use crate::names::local_kind::LocalKind;
use crate::names::name_check::{DISCARD, NameCheck};
use crate::names::name_kind::looks_like_a_type;
use crate::names::program_names::ProgramNames;
use crate::names::type_name::TypeName;
use crate::names::type_names::{check_type, check_type_path};
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::arm_body::ArmBody;
use crate::syntax::binding::Binding;
use crate::syntax::match_arm::MatchArm;
use crate::syntax::pattern_kind::PatternKind;

pub fn check_arm(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    arm: &MatchArm,
) {
    let first_local = check.locals.count();
    let mut arm_names = ArmNames {
        first_local,
        of_alternative: BTreeSet::new(),
        rejected: BTreeSet::new(),
    };
    for pattern in &arm.alternatives {
        if let PatternKind::Variant { path, bindings } = &pattern.kind {
            check_variant_path(check, names, parsed, path);
            arm_names.of_alternative.clear();
            for binding in bindings {
                check_binding(check, names, parsed, binding, &mut arm_names);
            }
        }
    }
    match &arm.body {
        ArmBody::Expression(expression) => check_expression(check, names, parsed, *expression),
        ArmBody::Block(block) => check_block(check, names, parsed, block),
    }
    check.close_scope(&parsed.source, first_local);
}

fn check_variant_path(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    path: &[Span],
) {
    let last = path[path.len() - 1];
    if path.len() == 1 {
        check_bare_variant(check, names, parsed, last);
        return;
    }
    let type_name = check_type_path(check, names, parsed, &path[..path.len() - 1]);
    let variant = parsed.source.text_of(last);
    let message = match type_name {
        TypeName::BuiltIn(_) | TypeName::Unknown => return,
        TypeName::Standard(standard) => {
            if standard.has_variant(variant) {
                return;
            }
            no_variant_message(standard.name, variant)
        }
        TypeName::Declared(id) => {
            let declared = names.declared(id);
            if let DeclaredKind::Enumeration { variants } = &declared.kind
                && variants.contains(variant)
            {
                return;
            }
            no_variant_message(&declared.name, variant)
        }
    };
    check.report(
        &parsed.source,
        DiagnosticCode::UnknownMember,
        last.start,
        message,
    );
}

fn check_bare_variant(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    span: Span,
) {
    let name = parsed.source.text_of(span);
    if is_option_variant(name) || is_result_variant(name) {
        return;
    }
    let own_names = names.module(check.module);
    let message = if let Some(enumeration) = own_names.enumeration_with_variant(name) {
        format!("a variant is written with its type: `{enumeration}.{name}`")
    } else if looks_like_a_type(name) {
        format!("there is no variant `{name}`; a variant is written with its type: `Type.{name}`")
    } else {
        if check.locals.index_of(name).is_none() && own_names.declared_as(name).is_none() {
            check.locals.declare(name, span.start, LocalKind::Implicit);
        }
        format!(
            "`{name}` is not a pattern: a pattern is a literal, a variant or `_`; compare other values in an `if`"
        )
    };
    check.report(
        &parsed.source,
        DiagnosticCode::UnknownName,
        span.start,
        message,
    );
}

fn check_binding(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    binding: &Binding,
    arm_names: &mut ArmNames,
) {
    if let Some(declared_type) = binding.declared_type {
        check_type(check, names, parsed, declared_type);
    }
    let name = parsed.source.text_of(binding.name);
    if name == DISCARD {
        return;
    }
    let is_new_in_alternative = arm_names.of_alternative.insert(String::from(name));
    match check.locals.index_of(name) {
        None => check.declare_local(names, &parsed.source, binding.name, LocalKind::PatternName),
        Some(earlier) => {
            let is_bound_by_earlier_alternative =
                is_new_in_alternative && earlier >= arm_names.first_local;
            if !is_bound_by_earlier_alternative && arm_names.rejected.insert(String::from(name)) {
                check.report_shadowing(&parsed.source, binding.name, earlier);
            }
        }
    }
}

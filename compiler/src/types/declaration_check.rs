use std::collections::BTreeSet;
use std::mem;

use crate::diagnostic_code::DiagnosticCode;
use crate::modules::module_id::ModuleId;
use crate::modules::module_report::ModuleReport;
use crate::names::declaration_id::DeclarationId;
use crate::names::module_names::receiver_type;
use crate::names::program_names::ProgramNames;
use crate::names::type_name::TypeName;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::constant::Constant;
use crate::syntax::declaration_kind::DeclarationKind;
use crate::syntax::function::Function;
use crate::syntax::refinement::Refinement;
use crate::syntax::type_id::TypeId;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::constant_value::constants_in_value;
use crate::types::program_types::ProgramTypes;
use crate::types::type_check::TypeCheck;
use crate::types::type_references::type_of_reference;
use crate::types::type_text::type_text;

pub fn check_declared_types(
    types: &mut ProgramTypes,
    names: &ProgramNames,
    module: ModuleId,
    parsed: &ParsedSource,
    report: &mut ModuleReport,
) {
    let mut check = TypeCheck::of_module(module, BTreeSet::new());
    let mut next_named = 0;
    for (index, declaration) in parsed.tree.declarations.iter().enumerate() {
        for reference in type_references_of(&declaration.kind) {
            check_type_reference(&mut check, types, names, parsed, reference);
        }
        for name in error_names_of(&declaration.kind) {
            let type_name = names.type_at_path(module, parsed, &[*name]);
            check_argument_count(&mut check, parsed, &[*name], type_name, 0);
        }
        let id = DeclarationId {
            module,
            index: next_named,
        };
        match &declaration.kind {
            DeclarationKind::Structure(_) | DeclarationKind::Enumeration(_) => {
                check_recursion(&mut check, types, names, parsed, id, &declaration.kind);
            }
            DeclarationKind::Refinement(refinement) => {
                check_refinement_base(&mut check, types, names, parsed, refinement);
            }
            DeclarationKind::Function(function) => {
                check_place_of_method(&mut check, types, names, parsed, function);
            }
            DeclarationKind::Constant(constant) => {
                if !report.has_errors_in(index) {
                    check_constant_value(&mut check, types, names, parsed, id, constant);
                }
            }
            DeclarationKind::Test(_) => {}
        }
        if declaration.kind.name().is_some() {
            next_named += 1;
        }
        report.add_errors_in(index, mem::take(&mut check.errors));
    }
}

fn type_references_of(declaration: &DeclarationKind) -> Vec<TypeId> {
    let mut references = Vec::new();
    match declaration {
        DeclarationKind::Constant(constant) => references.push(constant.declared_type),
        DeclarationKind::Structure(structure) => {
            for field in &structure.fields {
                references.push(field.declared_type);
            }
        }
        DeclarationKind::Enumeration(enumeration) => {
            for variant in &enumeration.variants {
                references.extend_from_slice(&variant.payload);
            }
        }
        DeclarationKind::Refinement(refinement) => references.push(refinement.base),
        DeclarationKind::Function(function) => {
            for parameter in &function.parameters {
                references.push(parameter.declared_type);
            }
            references.extend(function.result);
        }
        DeclarationKind::Test(_) => {}
    }
    references
}

fn error_names_of(declaration: &DeclarationKind) -> &[Span] {
    match declaration {
        DeclarationKind::Function(function) => function.error_names(),
        DeclarationKind::Test(test) => match &test.specification {
            Some(specification) => specification.error_names(),
            None => &[],
        },
        _ => &[],
    }
}

pub fn check_type_reference(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: TypeId,
) -> CheckedTypeId {
    let reference = parsed.tree.type_reference(id);
    let arguments = &reference.arguments;
    let type_name = names.type_at_path(check.module, parsed, &reference.path);
    check_argument_count(check, parsed, &reference.path, type_name, arguments.len());
    for argument in arguments {
        check_type_reference(check, types, names, parsed, *argument);
    }
    let checked_type = resolved(check, types, names, parsed, id);
    if let CheckedType::Map { key, .. } = types.declared.arena.checked_type(checked_type)
        && let Some(refused) = types.part_refused_as_key(key)
    {
        let offset = parsed.tree.type_reference(arguments[0]).span.start;
        let message = forbidden_key_message(types, names, key, refused);
        check.report(
            &parsed.source,
            DiagnosticCode::InvalidTypeArguments,
            offset,
            message,
        );
    }
    checked_type
}

fn resolved(
    check: &TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: TypeId,
) -> CheckedTypeId {
    type_of_reference(&mut types.declared.arena, names, check.module, parsed, id)
}

pub fn check_argument_count(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    path: &[Span],
    type_name: TypeName,
    count: usize,
) {
    let parameters = type_name.parameter_names();
    if matches!(type_name, TypeName::Unknown) || parameters.len() == count {
        return;
    }
    let name = parsed.source.dotted_text(path);
    let message = if parameters.is_empty() {
        format!(
            "`{name}` takes no type arguments: only `Vec`, `Map`, `Pool`, `Id` and `Option` have them"
        )
    } else {
        let noun = if parameters.len() == 1 {
            "argument"
        } else {
            "arguments"
        };
        format!(
            "`{name}<{}>` takes {} type {noun}, not {count}",
            parameters.join(", "),
            parameters.len()
        )
    };
    check.report(
        &parsed.source,
        DiagnosticCode::InvalidTypeArguments,
        path[0].start,
        message,
    );
}

fn forbidden_key_message(
    types: &ProgramTypes,
    names: &ProgramNames,
    key: CheckedTypeId,
    refused: CheckedTypeId,
) -> String {
    let arena = &types.declared.arena;
    let key_text = type_text(arena, names, key);
    let reason = if refused == key {
        String::new()
    } else {
        format!(", because it holds `{}`", type_text(arena, names, refused))
    };
    format!(
        "`{key_text}` cannot be the key of a `Map`{reason}: keys are integers, `bool`, `Str`, `Id<T>`, refinement types, and structs and enums built from them"
    )
}

fn check_recursion(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: DeclarationId,
    declaration: &DeclarationKind,
) {
    let Some(cycle) = types.cycle_from(id).cloned() else {
        return;
    };
    let next = cycle[1 % cycle.len()];
    for reference in type_references_of(declaration) {
        let part = resolved(check, types, names, parsed, reference);
        if types.holds_without_indirection(part, next) {
            check.report(
                &parsed.source,
                DiagnosticCode::RecursiveType,
                parsed.tree.type_reference(reference).span.start,
                recursion_message(names, &cycle),
            );
            return;
        }
    }
}

fn recursion_message(names: &ProgramNames, cycle: &[DeclarationId]) -> String {
    let first = &names.declared(cycle[0]).name;
    let problem = if cycle.len() == 1 {
        format!("the type `{first}` holds itself")
    } else {
        format!("types hold each other: `{}`", path_of_cycle(names, cycle))
    };
    format!(
        "{problem}; a type holds itself only through `Id<T>`, `Vec<T>`, `Pool<T>` or the values of a `Map`"
    )
}

fn path_of_cycle(names: &ProgramNames, cycle: &[DeclarationId]) -> String {
    let mut path = Vec::new();
    for declaration in cycle {
        path.push(names.declared(*declaration).name.as_str());
    }
    path.push(&names.declared(cycle[0]).name);
    path.join(" -> ")
}

fn check_constant_value(
    check: &mut TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: DeclarationId,
    constant: &Constant,
) {
    let references = match constants_in_value(names, check.module, parsed, constant.value) {
        Ok(references) => references,
        Err(forbidden) => {
            check.report(
                &parsed.source,
                DiagnosticCode::InvalidConstant,
                forbidden.offset,
                String::from(
                    "the value of a constant is made of literals, other constants and operators only",
                ),
            );
            return;
        }
    };
    let Some(cycle) = types.cycle_from(id) else {
        return;
    };
    let next = cycle[1 % cycle.len()];
    for reference in references {
        if reference.constant == next {
            check.report(
                &parsed.source,
                DiagnosticCode::InvalidConstant,
                reference.offset,
                message_about_constants(names, cycle),
            );
            return;
        }
    }
}

fn message_about_constants(names: &ProgramNames, cycle: &[DeclarationId]) -> String {
    if cycle.len() == 1 {
        let name = &names.declared(cycle[0]).name;
        return format!("the value of the constant `{name}` depends on itself");
    }
    format!(
        "constants depend on each other: `{}`",
        path_of_cycle(names, cycle)
    )
}

fn check_refinement_base(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    refinement: &Refinement,
) {
    let base = resolved(check, types, names, parsed, refinement.base);
    let arena = &types.declared.arena;
    if arena.checked_type(base).is_refinement_base() {
        return;
    }
    check.report(
        &parsed.source,
        DiagnosticCode::InvalidRefinementBase,
        parsed.tree.type_reference(refinement.base).span.start,
        format!(
            "the base of a refinement type is an integer type or `Str`, not `{}`",
            type_text(arena, names, base)
        ),
    );
}

fn check_place_of_method(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    function: &Function,
) {
    if receiver_type(parsed, function).is_none() {
        return;
    }
    let reference = function.parameters[0].declared_type;
    let receiver = resolved(check, types, names, parsed, reference);
    let arena = &types.declared.arena;
    let owner = match arena.checked_type(receiver) {
        CheckedType::Unknown => return,
        CheckedType::Declared(id) if id.module == check.module => return,
        CheckedType::Declared(id) => format!(
            "module `{}` declares that type",
            names.module(id.module).module_name.dotted()
        ),
        CheckedType::Standard(_) => String::from("the standard library declares that type"),
        _ => String::from("it is a type of the language"),
    };
    check.report(
        &parsed.source,
        DiagnosticCode::MisplacedMethod,
        parsed.tree.type_reference(reference).span.start,
        format!(
            "a method of `{}` cannot be declared here, because {owner}: write an ordinary function, whose first parameter is not `self`",
            type_text(arena, names, receiver)
        ),
    );
}

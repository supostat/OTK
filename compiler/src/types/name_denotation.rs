use crate::names::built_in_name::is_option_variant;
use crate::names::declaration_id::DeclarationId;
use crate::names::imported_module::ImportedModule;
use crate::names::meaning::Meaning;
use crate::names::module_member::ModuleMember;
use crate::names::program_names::ProgramNames;
use crate::names::type_name::TypeName;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::types::built_in_function::BuiltInFunction;
use crate::types::built_in_functions::built_in_function;
use crate::types::callee::Callee;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::declaration_check::{check_argument_count, check_type_reference};
use crate::types::declaration_types::DeclarationTypes;
use crate::types::denotation::Denotation;
use crate::types::denoted_value::value_of_denotation;
use crate::types::expected::Expected;
use crate::types::expression_check::check_value;
use crate::types::function_types::FunctionTypes;
use crate::types::generic_function::GenericFunction;
use crate::types::marked_type::type_with_the_method;
use crate::types::member_access::MemberAccess;
use crate::types::member_denotation::denotation_of_member;
use crate::types::member_use::MemberUse;
use crate::types::operation_condition::OperationCondition;
use crate::types::program_types::ProgramTypes;
use crate::types::signature::Signature;
use crate::types::signature_kind::SignatureKind;
use crate::types::signature_parameter::SignatureParameter;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_form::TypeForm;
use crate::types::type_mismatch::settled_type;

pub fn denotation_of(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: ExpressionId,
    member_use: MemberUse,
) -> Denotation {
    let expression = parsed.tree.expression(id);
    match &expression.kind {
        ExpressionKind::Name => {
            denotation_of_name(check, types, names, parsed.source.text_of(expression.span))
        }
        ExpressionKind::Member { object, name } => {
            let mut object_denotation = denotation_of_object(check, types, names, parsed, *object);
            if let Denotation::Value(found) = object_denotation {
                let method = parsed.source.text_of(*name);
                let meant = type_with_the_method(check, types, parsed, *object, found, method);
                object_denotation = Denotation::Value(meant.unwrap_or(found));
            }
            let access = MemberAccess {
                name: *name,
                member_use,
            };
            denotation_of_member(check, types, names, parsed, object_denotation, access)
        }
        ExpressionKind::Type(reference) => Denotation::Type(check_type_reference(
            check, types, names, parsed, *reference,
        )),
        _ => Denotation::Value(check_value(check, types, names, parsed, id)),
    }
}

pub fn denotation_of_callee(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    callee: ExpressionId,
) -> Denotation {
    let Some(span) = name_span(parsed, callee) else {
        return denotation_of(check, types, names, parsed, callee, MemberUse::Called);
    };
    let name = parsed.source.text_of(span);
    if !(check.is_in_ensures && name == "result") {
        if let Some(function) = built_in_function(name) {
            return denotation_of_function(types, Callee::WithoutBody, function);
        }
        let own_names = names.module(check.module);
        if own_names.has_function(name) {
            check.add_call_of(DeclarationId {
                module: check.module,
                index: own_names.declarations[name].first,
            });
            return denotation_of_declared(check, types, names, name);
        }
    }
    denotation_of_name(check, types, names, name)
}

fn denotation_of_object(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    object: ExpressionId,
) -> Denotation {
    if let Some(span) = name_span(parsed, object) {
        let name = parsed.source.text_of(span);
        if check.locals.index_of(name).is_none() && is_option_variant(name) {
            return Denotation::Value(check_value(check, types, names, parsed, object));
        }
        return denotation_of_first_name(check, types, names, parsed, span);
    }
    let denotation = denotation_of(check, types, names, parsed, object, MemberUse::Read);
    as_object(
        check,
        types,
        names,
        parsed,
        denotation,
        object_name(parsed, object),
    )
}

pub fn denotation_of_first_name(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    span: Span,
) -> Denotation {
    let name = parsed.source.text_of(span);
    let denotation = denotation_of_name(check, types, names, name);
    if matches!(denotation, Denotation::Type(TypeArena::UNKNOWN))
        && let Some(type_name) = names.type_named(check.module, name)
    {
        check_argument_count(check, parsed, &[span], type_name, 0);
        return Denotation::Unknown;
    }
    as_object(check, types, names, parsed, denotation, span)
}

fn as_object(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    denotation: Denotation,
    name: Span,
) -> Denotation {
    match denotation {
        Denotation::Type(_) | Denotation::Module(_) | Denotation::Unknown => denotation,
        Denotation::Value(_) | Denotation::Callable(_) | Denotation::Generic(_) => {
            let found = value_of_denotation(check, parsed, denotation, name);
            let expected = Expected::Value;
            Denotation::Value(settled_type(
                check, types, names, parsed, name.start, found, expected,
            ))
        }
    }
}

fn name_span(parsed: &ParsedSource, id: ExpressionId) -> Option<Span> {
    let expression = parsed.tree.expression(id);
    match expression.kind {
        ExpressionKind::Name => Some(expression.span),
        _ => None,
    }
}

pub fn object_name(parsed: &ParsedSource, id: ExpressionId) -> Span {
    let expression = parsed.tree.expression(id);
    match expression.kind {
        ExpressionKind::Member { name, .. } => name,
        _ => expression.span,
    }
}

pub fn denotation_of_name(
    check: &TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    name: &str,
) -> Denotation {
    if check.is_in_ensures && name == "result" {
        return Denotation::Value(check.returned_type);
    }
    if let Some(local_type) = check.locals.type_of(name) {
        if types.declared.arena.is_result_of_a_needless_try(local_type) {
            return Denotation::Value(TypeArena::UNKNOWN);
        }
        return Denotation::Value(local_type);
    }
    if let Some(type_name) = names.type_named(check.module, name) {
        return denotation_of_type(types, type_name);
    }
    if let Some(import) = names.module(check.module).imports.get(name) {
        return match import.meaning {
            Meaning::Module(module) => Denotation::Module(module),
            _ => Denotation::Unknown,
        };
    }
    if let Some(function) = built_in_function(name) {
        return denotation_of_function(types, Callee::WithoutBody, function);
    }
    denotation_of_declared(check, types, names, name)
}

fn denotation_of_type(types: &mut ProgramTypes, type_name: TypeName) -> Denotation {
    match type_name {
        TypeName::Unknown => Denotation::Unknown,
        _ => Denotation::Type(types.declared.arena.add_named(type_name, &[])),
    }
}

fn denotation_of_declared(
    check: &TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    name: &str,
) -> Denotation {
    let Some(declaration) = names.module(check.module).declarations.get(name) else {
        return Denotation::Unknown;
    };
    if declaration.is_ambiguous {
        return Denotation::Unknown;
    }
    let id = DeclarationId {
        module: check.module,
        index: declaration.first,
    };
    denotation_of_declaration(types, names, id)
}

fn denotation_of_declaration(
    types: &ProgramTypes,
    names: &ProgramNames,
    id: DeclarationId,
) -> Denotation {
    match types.declared.declaration(id) {
        DeclarationTypes::Constant(declared_type) => Denotation::Value(*declared_type),
        DeclarationTypes::Function(function) => {
            let name = &names.declared(id).name;
            Denotation::Callable(signature_of(name, Callee::Declared(id), function, 0))
        }
        DeclarationTypes::Structure(_)
        | DeclarationTypes::Enumeration(_)
        | DeclarationTypes::Refinement(_) => Denotation::Unknown,
    }
}

pub fn signature_of(
    name: &str,
    callee: Callee,
    function: &FunctionTypes,
    first_parameter: usize,
) -> Signature {
    let mut parameter_names = Vec::new();
    let mut parameter_types = Vec::new();
    for parameter in &function.parameters[first_parameter..] {
        parameter_names.push(parameter.name.as_str());
        parameter_types.push(parameter.declared_type);
    }
    Signature {
        kind: SignatureKind::Function,
        callee,
        name: String::from(name),
        parameters: SignatureParameter::of_function(parameter_names, parameter_types),
        result: function.result.unwrap_or(TypeArena::NOTHING),
        fails: function.fails.clone(),
    }
}

pub fn denotation_of_module_member(
    types: &mut ProgramTypes,
    names: &ProgramNames,
    module: ImportedModule,
    name: &str,
) -> Denotation {
    let ModuleMember::Public(meaning) = names.member_of(module, name) else {
        return Denotation::Unknown;
    };
    match meaning {
        Meaning::Type(type_name) => denotation_of_type(types, type_name),
        Meaning::Value => match module {
            ImportedModule::Standard(standard) => match standard.function_named(name) {
                Some(function) => denotation_of_function(types, standard.callee(), function),
                None => Denotation::Unknown,
            },
            ImportedModule::Program(id) => match names.module(id).declarations.get(name) {
                Some(declaration) => {
                    let id = DeclarationId {
                        module: id,
                        index: declaration.first,
                    };
                    denotation_of_declaration(types, names, id)
                }
                None => Denotation::Unknown,
            },
        },
        Meaning::Module(_) | Meaning::Unknown => Denotation::Unknown,
    }
}

fn denotation_of_function(
    types: &mut ProgramTypes,
    callee: Callee,
    function: &'static BuiltInFunction,
) -> Denotation {
    denotation_of_built_in(
        types,
        GenericFunction {
            receiver: TypeArena::UNKNOWN,
            condition: OperationCondition::Always,
            callee,
            function,
        },
    )
}

pub fn denotation_of_built_in(types: &mut ProgramTypes, generic: GenericFunction) -> Denotation {
    let receiver_type = types.declared.arena.checked_type(generic.receiver);
    let arguments = type_arguments(receiver_type);
    if arguments.is_empty() && takes_any_type(generic.function) {
        return Denotation::Generic(generic);
    }
    Denotation::Callable(signature_of_built_in(types, generic, &arguments))
}

fn type_arguments(receiver_type: CheckedType) -> Vec<CheckedTypeId> {
    match receiver_type {
        CheckedType::Outcome { success, .. } => vec![success],
        _ => receiver_type.arguments(),
    }
}

fn takes_any_type(function: &BuiltInFunction) -> bool {
    for parameter in function.parameters {
        if parameter.form == TypeForm::Argument(0) {
            return true;
        }
    }
    false
}

pub fn signature_of_built_in(
    types: &mut ProgramTypes,
    generic: GenericFunction,
    arguments: &[CheckedTypeId],
) -> Signature {
    let arena = &mut types.declared.arena;
    let mut parameter_names = Vec::new();
    let mut parameter_types = Vec::new();
    for parameter in generic.function.parameters {
        parameter_names.push(parameter.name);
        parameter_types.push(arena.add_form(parameter.form, generic.receiver, arguments));
    }
    let mut fails = Vec::new();
    for form in generic.function.fails {
        fails.push(arena.add_form(*form, generic.receiver, arguments));
    }
    let result = match generic.function.result {
        Some(form) => arena.add_form(form, generic.receiver, arguments),
        None => TypeArena::NOTHING,
    };
    Signature {
        kind: SignatureKind::Function,
        callee: generic.callee,
        name: String::from(generic.function.name),
        parameters: SignatureParameter::of_function(parameter_names, parameter_types),
        result,
        fails,
    }
}

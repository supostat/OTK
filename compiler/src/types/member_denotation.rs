use crate::diagnostic_code::DiagnosticCode;
use crate::names::declaration_id::DeclarationId;
use crate::names::meaning::Meaning;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::types::built_in_operation::BuiltInOperation;
use crate::types::built_in_operations::{
    TRY_OPERATIONS, USER_TYPE_OPERATIONS, operation_named, operation_of_type,
};
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::declaration_types::DeclarationTypes;
use crate::types::denotation::Denotation;
use crate::types::generic_function::GenericFunction;
use crate::types::member_access::MemberAccess;
use crate::types::member_use::MemberUse;
use crate::types::name_denotation::{
    denotation_of_built_in, denotation_of_module_member, signature_of,
};
use crate::types::operation_condition::OperationCondition;
use crate::types::program_types::ProgramTypes;
use crate::types::signature::Signature;
use crate::types::signature_kind::SignatureKind;
use crate::types::type_check::TypeCheck;
use crate::types::type_text::type_text;

const RAW: &str = "raw";
const CHECK: &str = "check";

pub fn denotation_of_member(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    object: Denotation,
    access: MemberAccess,
) -> Denotation {
    match object {
        Denotation::Module(module) => {
            let name = parsed.source.text_of(access.name);
            denotation_of_module_member(types, names, module, name)
        }
        Denotation::Type(owner) => {
            denotation_of_member_of_type(check, types, names, parsed, owner, access.name)
        }
        Denotation::Value(object_type) => {
            denotation_of_member_of_value(check, types, names, parsed, object_type, access)
        }
        Denotation::Unknown | Denotation::Callable(_) | Denotation::Generic(_) => {
            Denotation::Unknown
        }
    }
}

fn denotation_of_member_of_type(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    owner: CheckedTypeId,
    span: Span,
) -> Denotation {
    let name = parsed.source.text_of(span);
    let checked_type = types.declared.arena.checked_type(owner);
    let Some(built_in_type) = checked_type.built_in_type() else {
        return denotation_of_member_of_declared_type(types, names, owner, name);
    };
    let operation = operation_of_type(built_in_type, name);
    if let Some(operation) = operation
        && operation.receiver.is_none()
    {
        return denotation_of_built_in(types, generic_of(operation, owner));
    }
    let owner_text = type_text(&types.declared.arena, names, owner);
    let message = if operation.is_some() {
        format!("`{name}` is a method: it is called on a value of `{owner_text}`, not on the type")
    } else {
        format!("the type `{owner_text}` has no function `{name}`")
    };
    check.report(
        &parsed.source,
        DiagnosticCode::UnknownMember,
        span.start,
        message,
    );
    Denotation::Unknown
}

fn denotation_of_member_of_declared_type(
    types: &mut ProgramTypes,
    names: &ProgramNames,
    owner: CheckedTypeId,
    name: &str,
) -> Denotation {
    let checked_type = types.declared.arena.checked_type(owner);
    if let CheckedType::Declared(id) = checked_type
        && let DeclarationTypes::Refinement(base) = types.declared.declaration(id)
    {
        if name != CHECK {
            return Denotation::Unknown;
        }
        let base = *base;
        let result = types.declared.arena.add(CheckedType::Option(owner));
        return Denotation::Callable(signature_without_errors(name, vec![base], result));
    }
    let Some(payload) = types.declared.payload_of_variant(checked_type, name) else {
        return Denotation::Unknown;
    };
    let owner_text = type_text(&types.declared.arena, names, owner);
    Denotation::Callable(Signature {
        kind: SignatureKind::Variant,
        name: format!("{owner_text}.{name}"),
        parameters: payload,
        result: owner,
        fails: Vec::new(),
    })
}

fn generic_of(operation: &'static BuiltInOperation, receiver: CheckedTypeId) -> GenericFunction {
    GenericFunction {
        receiver,
        condition: operation.condition,
        function: &operation.function,
    }
}

fn signature_without_errors(
    name: &str,
    parameters: Vec<CheckedTypeId>,
    result: CheckedTypeId,
) -> Signature {
    Signature {
        kind: SignatureKind::Function,
        name: String::from(name),
        parameters,
        result,
        fails: Vec::new(),
    }
}

fn denotation_of_member_of_value(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    object_type: CheckedTypeId,
    access: MemberAccess,
) -> Denotation {
    let checked_type = types.declared.arena.checked_type(object_type);
    if checked_type == CheckedType::Unknown {
        return Denotation::Unknown;
    }
    let name = parsed.source.text_of(access.name);
    let field = types.declared.type_of_field(checked_type, name);
    if access.member_use == MemberUse::Read
        && let Some(field_type) = field
    {
        return Denotation::Value(field_type);
    }
    let method = method_of_value(check, types, names, parsed, object_type, access.name);
    if let Some(method) = method {
        return method;
    }
    if let Some(field_type) = field {
        return Denotation::Value(field_type);
    }
    let message = unknown_member_message(check, types, names, parsed, object_type, access);
    check.report(
        &parsed.source,
        DiagnosticCode::UnknownMember,
        access.name.start,
        message,
    );
    Denotation::Unknown
}

fn unknown_member_message(
    check: &TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    object_type: CheckedTypeId,
    access: MemberAccess,
) -> String {
    let owner = type_text(&types.declared.arena, names, object_type);
    let member = match access.member_use {
        MemberUse::Called => "method",
        MemberUse::Read => "field",
    };
    let name = parsed.source.text_of(access.name);
    let mut message = format!("the type `{owner}` has no {member} `{name}`");
    if let Some(object) = access.object_name {
        let object = parsed.source.text_of(object);
        if let Some(import) = names.module(check.module).imports.get(object) {
            let imported = match import.meaning {
                Meaning::Module(module) => names.name_of_module(module),
                _ => String::from(object),
            };
            message.push_str(&format!(
                "; here `{object}` is a variable, which hides the import `{imported}`"
            ));
        }
    }
    message
}

fn method_of_value(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    receiver: CheckedTypeId,
    span: Span,
) -> Option<Denotation> {
    let name = parsed.source.text_of(span);
    let checked_type = types.declared.arena.checked_type(receiver);
    if let CheckedType::Declared(owner) = checked_type {
        if let Some(method) = names.method_of(owner, name) {
            return Some(declared_method(check, types, names, parsed, method, span));
        }
        if name == RAW
            && let DeclarationTypes::Refinement(base) = types.declared.declaration(owner)
        {
            let signature = signature_without_errors(name, Vec::new(), *base);
            return Some(Denotation::Callable(signature));
        }
    }
    let operation = match checked_type {
        CheckedType::Declared(_) | CheckedType::Standard(_) => {
            operation_named(&USER_TYPE_OPERATIONS, name)
        }
        CheckedType::Outcome { .. } => operation_named(&TRY_OPERATIONS, name),
        _ => operation_of_type(checked_type.built_in_type()?, name),
    }?;
    operation.receiver?;
    if let Some(message) = refusal_of(types, names, operation.condition, receiver) {
        check.report(
            &parsed.source,
            DiagnosticCode::UndefinedOperation,
            span.start,
            message,
        );
        return Some(Denotation::Unknown);
    }
    let generic = generic_of(operation, receiver);
    Some(denotation_of_built_in(types, generic))
}

fn declared_method(
    check: &mut TypeCheck,
    types: &ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    method: DeclarationId,
    span: Span,
) -> Denotation {
    let name = parsed.source.text_of(span);
    if method.module != check.module && !names.declared(method).is_public {
        check.report(
            &parsed.source,
            DiagnosticCode::PrivateName,
            span.start,
            format!(
                "the method `{name}` is private: module `{}` declares it without `pub`",
                names.module(method.module).module_name.dotted()
            ),
        );
        return Denotation::Unknown;
    }
    match types.declared.declaration(method) {
        DeclarationTypes::Function(function) => {
            Denotation::Callable(signature_of(name, function, 1))
        }
        _ => Denotation::Unknown,
    }
}

fn refusal_of(
    types: &ProgramTypes,
    names: &ProgramNames,
    condition: OperationCondition,
    receiver: CheckedTypeId,
) -> Option<String> {
    let arena = &types.declared.arena;
    let arguments = arena.checked_type(receiver).arguments();
    match condition {
        OperationCondition::Always | OperationCondition::IntegerArgument => None,
        OperationCondition::SortableElement => {
            let element = arguments[0];
            if arena.checked_type(element).is_sortable() {
                return None;
            }
            Some(format!(
                "`sort` orders integers and `Str`, and the elements here are `{}`",
                type_text(arena, names, element)
            ))
        }
        OperationCondition::CopyableValue => {
            let value = arguments[1];
            if types.is_copyable(value) {
                return None;
            }
            Some(format!(
                "`get` returns a copy, and a `{}` is not copyable: read the value in its place, `map[key]`",
                type_text(arena, names, value)
            ))
        }
        OperationCondition::ClonableParts => {
            let part = types.part_without_clone(receiver)?;
            Some(format!(
                "`{}` has no `clone`, because it holds `{}`",
                type_text(arena, names, receiver),
                type_text(arena, names, part)
            ))
        }
    }
}

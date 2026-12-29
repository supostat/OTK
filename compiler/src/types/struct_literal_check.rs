use crate::diagnostic_code::DiagnosticCode;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::field_initializer::FieldInitializer;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::declaration_check::check_argument_count;
use crate::types::declaration_types::DeclarationTypes;
use crate::types::expected::Expected;
use crate::types::expression_check::check_expression;
use crate::types::program_types::ProgramTypes;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_text::type_text;

pub fn type_of_struct_literal(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    name: Span,
    fields: &[FieldInitializer],
) -> CheckedTypeId {
    let type_name = names.type_at_path(check.module, parsed, &[name]);
    check_argument_count(check, parsed, &[name], type_name, 0);
    let created = types.declared.arena.add_named(type_name, &[]);
    let created_type = types.declared.arena.checked_type(created);
    let mut has_unknown_field = false;
    for field in fields {
        let field_name = parsed.source.text_of(field.name);
        let field_type = types.declared.type_of_field(created_type, field_name);
        has_unknown_field = has_unknown_field || field_type.is_none();
        let expected = Expected::Type(field_type.unwrap_or(TypeArena::UNKNOWN));
        check_expression(check, types, names, parsed, field.value, expected);
    }
    if created == TypeArena::UNKNOWN {
        return TypeArena::UNKNOWN;
    }
    let created_text = type_text(&types.declared.arena, names, created);
    if !is_struct(types, created_type) {
        check.report(
            &parsed.source,
            DiagnosticCode::UnknownMember,
            name.start,
            format!("the type `{created_text}` has no fields: only a struct has a literal"),
        );
        return TypeArena::UNKNOWN;
    }
    let missing = missing_fields(types, parsed, created_type, fields);
    if !missing.is_empty() && !has_unknown_field {
        let noun = if missing.len() == 1 {
            "the field"
        } else {
            "the fields"
        };
        check.report(
            &parsed.source,
            DiagnosticCode::MissingField,
            name.start,
            format!(
                "the literal of `{created_text}` lacks {noun} {}",
                missing.join(", ")
            ),
        );
    }
    created
}

fn is_struct(types: &ProgramTypes, created: CheckedType) -> bool {
    match created {
        CheckedType::Declared(id) => {
            matches!(
                types.declared.declaration(id),
                DeclarationTypes::Structure(_)
            )
        }
        _ => false,
    }
}

fn missing_fields(
    types: &ProgramTypes,
    parsed: &ParsedSource,
    created: CheckedType,
    given: &[FieldInitializer],
) -> Vec<String> {
    let mut missing = Vec::new();
    for field in types.declared.fields_of(created) {
        let mut is_given = false;
        for initializer in given {
            is_given = is_given || parsed.source.text_of(initializer.name) == field.name;
        }
        if !is_given {
            missing.push(format!("`{}`", field.name));
        }
    }
    missing
}

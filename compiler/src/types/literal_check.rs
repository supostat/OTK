use crate::diagnostic_code::DiagnosticCode;
use crate::integer_literal::{IntegerLiteral, integer_magnitude};
use crate::integer_type::IntegerType;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::syntax::literal::Literal;
use crate::text_segment::{TextSegment, has_interpolation};
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::denoted_value::value_of_denotation;
use crate::types::expected::Expected;
use crate::types::member_access::MemberAccess;
use crate::types::member_denotation::denotation_of_member;
use crate::types::member_use::MemberUse;
use crate::types::name_denotation::{denotation_of_first_name, denotation_of_name};
use crate::types::program_types::ProgramTypes;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;
use crate::types::type_text::type_text;

pub fn type_of_literal(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    literal: &Literal,
    span: Span,
    expected: Expected,
) -> CheckedTypeId {
    match literal {
        Literal::Integer => {
            let integer = IntegerLiteral {
                digits: span,
                is_negative: false,
                offset: span.start,
            };
            type_of_integer(check, types, &parsed.source, integer, expected)
        }
        Literal::Float => types.declared.arena.add(CheckedType::Float),
        Literal::Boolean => types.declared.arena.add(CheckedType::Boolean),
        Literal::Byte => {
            type_with_refinement(types, CheckedType::Integer(IntegerType::U8), expected)
        }
        Literal::Text(segments) => {
            for segment in segments {
                if let TextSegment::Path(path) = segment {
                    check_interpolated_path(check, types, names, parsed, *path);
                }
            }
            if has_interpolation(segments) {
                types.declared.arena.add(CheckedType::Text)
            } else {
                type_with_refinement(types, CheckedType::Text, expected)
            }
        }
    }
}

fn type_with_refinement(
    types: &mut ProgramTypes,
    literal_type: CheckedType,
    expected: Expected,
) -> CheckedTypeId {
    if let Expected::Type(expected) = expected
        && types.declared.without_refinement(expected) == literal_type
    {
        return expected;
    }
    types.declared.arena.add(literal_type)
}

pub fn type_of_integer(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    source: &SourceFile,
    literal: IntegerLiteral,
    expected: Expected,
) -> CheckedTypeId {
    let default_type = types
        .declared
        .arena
        .add(CheckedType::Integer(IntegerType::I64));
    let literal_type = match expected {
        Expected::Type(expected) => expected,
        Expected::Value | Expected::Discarded => default_type,
    };
    let integer_type = match types.declared.without_refinement(literal_type) {
        CheckedType::Integer(integer_type) => integer_type,
        CheckedType::Unknown => return TypeArena::UNKNOWN,
        _ => return default_type,
    };
    if is_in_range(source, literal, integer_type) {
        return literal_type;
    }
    let sign = if literal.is_negative { "-" } else { "" };
    check.report(
        source,
        DiagnosticCode::LiteralOutOfRange,
        literal.offset,
        format!(
            "`{sign}{}` does not fit `{}`, whose values are {} to {}",
            source.text_of(literal.digits),
            integer_type.name(),
            lowest_text(integer_type),
            integer_type.highest()
        ),
    );
    TypeArena::UNKNOWN
}

fn is_in_range(source: &SourceFile, literal: IntegerLiteral, integer_type: IntegerType) -> bool {
    let limit = if literal.is_negative {
        integer_type.magnitude_of_lowest()
    } else {
        integer_type.highest()
    };
    match integer_magnitude(source.text_of(literal.digits)) {
        Some(magnitude) => magnitude <= limit,
        None => false,
    }
}

fn lowest_text(integer_type: IntegerType) -> String {
    match integer_type.magnitude_of_lowest() {
        0 => String::from("0"),
        magnitude => format!("-{magnitude}"),
    }
}

fn check_interpolated_path(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    path: Span,
) {
    let found = type_of_path(check, types, names, parsed, path);
    let has_text_form = matches!(
        types.declared.arena.checked_type(found),
        CheckedType::Unknown
            | CheckedType::Integer(_)
            | CheckedType::Float
            | CheckedType::Boolean
            | CheckedType::Text
    );
    if !has_text_form {
        check.report(
            &parsed.source,
            DiagnosticCode::UndefinedOperation,
            path.start,
            format!(
                "a value in a string is an integer, an `f64`, a `bool` or a `Str`, and `{}` is `{}`",
                parsed.source.text_of(path),
                type_text(&types.declared.arena, names, found)
            ),
        );
    }
}

fn type_of_path(
    check: &mut TypeCheck,
    types: &mut ProgramTypes,
    names: &ProgramNames,
    parsed: &ParsedSource,
    path: Span,
) -> CheckedTypeId {
    let segments = segments_of(parsed.source.text_of(path), path.start);
    let last = segments[segments.len() - 1];
    if segments.len() == 1 {
        let denotation = denotation_of_name(check, types, names, parsed.source.text_of(last));
        return value_of_denotation(check, parsed, denotation, last);
    }
    let mut denotation = denotation_of_first_name(check, types, names, parsed, segments[0]);
    let mut object_name = Some(segments[0]);
    for name in &segments[1..] {
        let access = MemberAccess {
            object_name,
            name: *name,
            member_use: MemberUse::Read,
        };
        denotation = denotation_of_member(check, types, names, parsed, denotation, access);
        object_name = None;
    }
    value_of_denotation(check, parsed, denotation, last)
}

fn segments_of(path: &str, offset: usize) -> Vec<Span> {
    let mut start = offset;
    let mut segments = Vec::new();
    for name in path.split('.') {
        let end = start + name.len();
        segments.push(Span { start, end });
        start = end + 1;
    }
    segments
}

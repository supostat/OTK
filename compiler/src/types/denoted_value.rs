use crate::diagnostic_code::DiagnosticCode;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::denotation::Denotation;
use crate::types::signature::Signature;
use crate::types::signature_kind::SignatureKind;
use crate::types::type_arena::TypeArena;
use crate::types::type_check::TypeCheck;

pub fn value_of_denotation(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    denotation: Denotation,
    name: Span,
) -> CheckedTypeId {
    let text = parsed.source.text_of(name);
    let message = match denotation {
        Denotation::Unknown => return TypeArena::UNKNOWN,
        Denotation::Value(found) => return found,
        Denotation::Callable(signature) if signature.kind == SignatureKind::Variant => {
            return value_of_variant(check, parsed, &signature, name);
        }
        Denotation::Type(_) => format!("`{text}` is a type, not a value"),
        Denotation::Module(_) => format!("`{text}` is a module, not a value"),
        Denotation::Callable(_) | Denotation::Generic(_) => {
            format!("`{text}` is a function, not a value: only its call `{text}(...)` gives one")
        }
    };
    check.report(
        &parsed.source,
        DiagnosticCode::NotAValue,
        name.start,
        message,
    );
    TypeArena::UNKNOWN
}

fn value_of_variant(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    signature: &Signature,
    name: Span,
) -> CheckedTypeId {
    if signature.parameters.is_empty() {
        return signature.result;
    }
    check.report(
        &parsed.source,
        DiagnosticCode::WrongArgumentCount,
        name.start,
        wrong_count_message(signature, 0),
    );
    TypeArena::UNKNOWN
}

pub fn wrong_count_message(signature: &Signature, count: usize) -> String {
    let name = &signature.name;
    let taken = signature.parameters.len();
    let plural = if taken == 1 { "" } else { "s" };
    match signature.kind {
        SignatureKind::Function => {
            format!("`{name}` takes {taken} argument{plural}, not {count}")
        }
        SignatureKind::Variant if taken == 0 => {
            format!("the variant `{name}` carries no value: it is written without parentheses")
        }
        SignatureKind::Variant => {
            format!("the variant `{name}` carries {taken} value{plural}, not {count}")
        }
    }
}

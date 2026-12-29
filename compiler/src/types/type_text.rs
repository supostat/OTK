use crate::built_in_type::BuiltInType;
use crate::names::program_names::ProgramNames;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::type_arena::TypeArena;

enum TypeTextPart {
    Type(CheckedTypeId),
    Punctuation(&'static str),
}

pub fn type_text(arena: &TypeArena, names: &ProgramNames, id: CheckedTypeId) -> String {
    let mut text = String::new();
    let mut waiting = vec![TypeTextPart::Type(id)];
    while let Some(part) = waiting.pop() {
        match part {
            TypeTextPart::Punctuation(punctuation) => text.push_str(punctuation),
            TypeTextPart::Type(id) => {
                let checked_type = arena.checked_type(id);
                text.push_str(name_of(names, checked_type));
                add_arguments(&mut waiting, &checked_type.arguments());
            }
        }
    }
    text
}

fn add_arguments(waiting: &mut Vec<TypeTextPart>, arguments: &[CheckedTypeId]) {
    if arguments.is_empty() {
        return;
    }
    waiting.push(TypeTextPart::Punctuation(">"));
    for (index, argument) in arguments.iter().enumerate().rev() {
        waiting.push(TypeTextPart::Type(*argument));
        if index > 0 {
            waiting.push(TypeTextPart::Punctuation(", "));
        }
    }
    waiting.push(TypeTextPart::Punctuation("<"));
}

fn name_of(names: &ProgramNames, checked_type: CheckedType) -> &str {
    match checked_type {
        CheckedType::Unknown => "_",
        CheckedType::Integer(integer) => integer.name(),
        CheckedType::Float => BuiltInType::Float.name(),
        CheckedType::Boolean => BuiltInType::Boolean.name(),
        CheckedType::Text => BuiltInType::Text.name(),
        CheckedType::Vector(_) => BuiltInType::Vector.name(),
        CheckedType::Map { .. } => BuiltInType::Map.name(),
        CheckedType::Pool(_) => BuiltInType::Pool.name(),
        CheckedType::Identifier(_) => BuiltInType::Identifier.name(),
        CheckedType::Option(_) => BuiltInType::Option.name(),
        CheckedType::Standard(standard) => standard.name,
        CheckedType::Declared(id) => &names.declared(id).name,
    }
}

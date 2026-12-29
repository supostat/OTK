use crate::names::program_names::ProgramNames;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::type_arena::TypeArena;

#[derive(Clone, Copy, PartialEq, Eq)]
enum TypeNameForm {
    Short,
    WithModule,
}

enum TypeTextPart {
    Type(CheckedTypeId),
    Punctuation(&'static str),
}

pub fn type_text(arena: &TypeArena, names: &ProgramNames, id: CheckedTypeId) -> String {
    text_with_names(arena, names, id, TypeNameForm::Short)
}

pub fn type_text_with_modules(
    arena: &TypeArena,
    names: &ProgramNames,
    id: CheckedTypeId,
) -> String {
    text_with_names(arena, names, id, TypeNameForm::WithModule)
}

pub fn type_text_among(
    arena: &TypeArena,
    names: &ProgramNames,
    id: CheckedTypeId,
    others: &[CheckedTypeId],
) -> String {
    let text = type_text(arena, names, id);
    let has_the_text = |other: &CheckedTypeId| type_text(arena, names, *other) == text;
    if others
        .iter()
        .any(|other| *other != id && has_the_text(other))
    {
        type_text_with_modules(arena, names, id)
    } else {
        text
    }
}

fn text_with_names(
    arena: &TypeArena,
    names: &ProgramNames,
    id: CheckedTypeId,
    form: TypeNameForm,
) -> String {
    let mut text = String::new();
    let mut waiting = vec![TypeTextPart::Type(id)];
    while let Some(part) = waiting.pop() {
        match part {
            TypeTextPart::Punctuation(punctuation) => text.push_str(punctuation),
            TypeTextPart::Type(id) => {
                let checked_type = arena.checked_type(id);
                if form == TypeNameForm::WithModule
                    && let CheckedType::Declared(declaration) = checked_type
                {
                    let module = names.module(declaration.module);
                    text.push_str(&module.module_name.dotted());
                    text.push('.');
                }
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
    if let Some(built_in_type) = checked_type.built_in_type() {
        return built_in_type.name();
    }
    match checked_type {
        CheckedType::Standard(standard) => standard.name,
        CheckedType::Declared(id) => &names.declared(id).name,
        CheckedType::Outcome { .. } => "result of try",
        CheckedType::Nothing => "nothing",
        CheckedType::Never => "never",
        _ => "_",
    }
}

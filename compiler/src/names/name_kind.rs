use crate::names::built_in_name::{is_built_in_function, is_built_in_type, is_primitive_type};

const CAPITALS_RULE: &str =
    "write it in capital letters, digits and `_`, at least two characters, such as `MAX_DEPTH`";
const CAMEL_CASE_RULE: &str = "start it with a capital letter, use lowercase letters after it, no `_` and no three capitals in a row, such as `HttpServer`";
const CAPITALS_IN_A_ROW: usize = 2;
const LOWERCASE_RULE: &str = "write it in lowercase letters, digits and `_`, such as `port_text`";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameKind {
    Constant,
    Type,
    Variant,
    Function,
    Method,
    Field,
    Parameter,
    Variable,
    Module,
}

impl NameKind {
    pub fn accepts(self, name: &str) -> bool {
        match self {
            NameKind::Constant => is_constant_name(name),
            NameKind::Type | NameKind::Variant => is_type_name(name),
            _ => is_lowercase_name(name),
        }
    }

    pub fn rule(self) -> &'static str {
        match self {
            NameKind::Constant => CAPITALS_RULE,
            NameKind::Type | NameKind::Variant => CAMEL_CASE_RULE,
            _ => LOWERCASE_RULE,
        }
    }

    pub fn is_built_in(self, name: &str) -> bool {
        match self {
            NameKind::Type => is_built_in_type(name),
            NameKind::Function => is_built_in_function(name) || is_primitive_type(name),
            NameKind::Method
            | NameKind::Field
            | NameKind::Parameter
            | NameKind::Variable
            | NameKind::Module => is_primitive_type(name),
            NameKind::Constant | NameKind::Variant => false,
        }
    }

    pub fn noun(self) -> &'static str {
        match self {
            NameKind::Constant => "a constant",
            NameKind::Type => "a type",
            NameKind::Variant => "a variant",
            NameKind::Function => "a function",
            NameKind::Method => "a method",
            NameKind::Field => "a field",
            NameKind::Parameter => "a parameter",
            NameKind::Variable => "a variable",
            NameKind::Module => "a module",
        }
    }
}

fn is_constant_name(name: &str) -> bool {
    for byte in name.bytes() {
        if !matches!(byte, b'A'..=b'Z' | b'0'..=b'9' | b'_') {
            return false;
        }
    }
    name.len() > 1 && starts_with_capital(name)
}

pub fn looks_like_a_type(name: &str) -> bool {
    starts_with_capital(name) && !is_constant_name(name)
}

fn is_type_name(name: &str) -> bool {
    let mut has_lowercase_letter = false;
    let mut capitals = 0;
    for byte in name.bytes() {
        capitals = if byte.is_ascii_uppercase() {
            capitals + 1
        } else {
            0
        };
        if byte == b'_' || capitals > CAPITALS_IN_A_ROW {
            return false;
        }
        has_lowercase_letter = has_lowercase_letter || byte.is_ascii_lowercase();
    }
    starts_with_capital(name) && (name.len() == 1 || has_lowercase_letter)
}

fn is_lowercase_name(name: &str) -> bool {
    for byte in name.bytes() {
        if !matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'_') {
            return false;
        }
    }
    matches!(name.as_bytes().first(), Some(b'a'..=b'z' | b'_'))
}

fn starts_with_capital(name: &str) -> bool {
    matches!(name.as_bytes().first(), Some(b'A'..=b'Z'))
}

use crate::span::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntegerLiteral {
    pub digits: Span,
    pub is_negative: bool,
    pub offset: usize,
}

pub fn integer_magnitude(number: &str) -> Option<u64> {
    let magnitude = match number.strip_prefix("0x") {
        Some(digits) => u64::from_str_radix(digits, 16),
        None => number.parse(),
    };
    magnitude.ok()
}

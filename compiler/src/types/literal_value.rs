use crate::integer_literal::integer_magnitude;
use crate::syntax::literal::Literal;
use crate::types::matched_values::MatchedValues;
use crate::unescaped_text::unescaped_text;

const TRUE: &str = "true";

pub fn value_of_literal(literal: &Literal, written: &str) -> MatchedValues {
    match literal {
        Literal::Integer => value_of_integer(written, false),
        Literal::Boolean => MatchedValues::Boolean(written == TRUE),
        Literal::Byte => {
            let byte = unescaped_text(without_quotes(written)).as_bytes()[0];
            MatchedValues::Integer(i128::from(byte))
        }
        Literal::Text(_) => MatchedValues::Text(unescaped_text(without_quotes(written))),
        Literal::Float => MatchedValues::Unknown,
    }
}

pub fn value_of_integer(digits: &str, is_negative: bool) -> MatchedValues {
    let Some(magnitude) = integer_magnitude(digits) else {
        return MatchedValues::Unknown;
    };
    let magnitude = i128::from(magnitude);
    MatchedValues::Integer(if is_negative { -magnitude } else { magnitude })
}

fn without_quotes(written: &str) -> &str {
    &written[1..written.len() - 1]
}

use crate::parsed_source::ParsedSource;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::literal::Literal;
use crate::text_segment::TextSegment;

pub fn offset_of_forbidden_part(parsed: &ParsedSource, value: ExpressionId) -> Option<usize> {
    let mut waiting = vec![value];
    while let Some(id) = waiting.pop() {
        let expression = parsed.tree.expression(id);
        match &expression.kind {
            ExpressionKind::Literal(literal) => {
                if let Some(offset) = offset_of_interpolated_path(literal) {
                    return Some(offset);
                }
            }
            ExpressionKind::Vector(elements) => waiting.extend(elements.iter().rev()),
            ExpressionKind::Parenthesized(inner) => waiting.push(*inner),
            ExpressionKind::Unary { operand, .. } => waiting.push(*operand),
            ExpressionKind::Binary { left, right, .. } => {
                waiting.push(*right);
                waiting.push(*left);
            }
            _ => return Some(expression.span.start),
        }
    }
    None
}

fn offset_of_interpolated_path(literal: &Literal) -> Option<usize> {
    let Literal::Text(segments) = literal else {
        return None;
    };
    for segment in segments {
        if let TextSegment::Path(path) = segment {
            return Some(path.start);
        }
    }
    None
}

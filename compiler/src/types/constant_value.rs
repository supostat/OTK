use crate::modules::module_id::ModuleId;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::literal::Literal;
use crate::text_segment::TextSegment;
use crate::types::constant_denotation::{ConstantDenotation, constant_denoted_by};
use crate::types::constant_reference::ConstantReference;
use crate::types::forbidden_part::ForbiddenPart;

pub fn constants_in_value(
    names: &ProgramNames,
    module: ModuleId,
    parsed: &ParsedSource,
    value: ExpressionId,
) -> Result<Vec<ConstantReference>, ForbiddenPart> {
    let mut constants = Vec::new();
    let mut waiting = vec![value];
    while let Some(part) = waiting.pop() {
        let expression = parsed.tree.expression(part);
        let offset = expression.span.start;
        match &expression.kind {
            ExpressionKind::Literal(literal) => {
                if let Some(offset) = offset_of_interpolated_path(literal) {
                    return Err(ForbiddenPart { offset });
                }
            }
            ExpressionKind::Vector(elements) => waiting.extend(elements.iter().rev()),
            ExpressionKind::Parenthesized(inner) | ExpressionKind::Unary { operand: inner, .. } => {
                waiting.push(*inner)
            }
            ExpressionKind::Binary { left, right, .. } => waiting.extend([*right, *left]),
            _ => match constant_denoted_by(names, module, parsed, part) {
                ConstantDenotation::Unknown => {}
                ConstantDenotation::NoConstant => return Err(ForbiddenPart { offset }),
                ConstantDenotation::Constant(constant) => {
                    constants.push(ConstantReference { offset, constant });
                }
            },
        }
    }
    Ok(constants)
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

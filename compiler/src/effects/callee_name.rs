use crate::parsed_source::ParsedSource;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::types::name_denotation::object_name;

pub fn written_name(parsed: &ParsedSource, callee: ExpressionId) -> String {
    let mut names = vec![parsed.source.text_of(object_name(parsed, callee))];
    let mut link = callee;
    while let ExpressionKind::Member { object, .. } = parsed.tree.expression(link).kind {
        names.push(parsed.source.text_of(object_name(parsed, object)));
        link = object;
    }
    if !matches!(parsed.tree.expression(link).kind, ExpressionKind::Name) {
        names.truncate(1);
    }
    names.reverse();
    names.join(".")
}

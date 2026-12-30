use std::collections::BTreeSet;

use crate::effects::set_fix::{block_of, set_of, sets_by_key};
use crate::fix::Fix;
use crate::parsed_source::ParsedSource;
use crate::source_file::{BLANKS, SourceFile};
use crate::span::Span;
use crate::syntax::specification::Specification;
use crate::syntax::specification_key::SpecificationKey;

const COMMENT: &str = "//";

pub fn fix_of_remaining_names(
    parsed: &ParsedSource,
    declaration: usize,
    key: SpecificationKey,
    names: BTreeSet<&str>,
) -> Option<Fix> {
    let source = &parsed.source;
    let specification = parsed.tree.declarations[declaration].kind.specification()?;
    let written = specification.set_of(key)?;
    if !names.is_empty() {
        return Fix::of_single_occurrence(source, written, &set_of(names));
    }
    if source.text_of(specification.span).contains('\n') {
        fix_of_a_block_of_several_lines(source, specification, key, written)
    } else {
        fix_of_a_block_of_one_line(source, specification, key)
    }
}

fn fix_of_a_block_of_several_lines(
    source: &SourceFile,
    specification: &Specification,
    key: SpecificationKey,
    written: Span,
) -> Option<Fix> {
    let is_the_only_key = sets_by_key(source, specification).len() == 1;
    if is_the_only_key || !has_its_own_line(source, key, written) {
        return None;
    }
    Fix::of_whole_line(source, written)
}

fn fix_of_a_block_of_one_line(
    source: &SourceFile,
    specification: &Specification,
    key: SpecificationKey,
) -> Option<Fix> {
    let mut sets = sets_by_key(source, specification);
    sets.remove(&key);
    if sets.is_empty() {
        return Fix::of_whole_line(source, specification.span);
    }
    Fix::of_single_occurrence(source, specification.span, &block_of(&sets))
}

fn has_its_own_line(source: &SourceFile, key: SpecificationKey, set: Span) -> bool {
    let before = source.line_before(set.start).trim_start_matches(BLANKS);
    let rest_of_line = Span {
        start: set.end,
        end: source.line_end(set.end),
    };
    let after = source.text_of(rest_of_line).trim_start_matches(',');
    let after = after.trim_start_matches(BLANKS);
    before == format!("{}: ", key.word()) && (after.is_empty() || after.starts_with(COMMENT))
}

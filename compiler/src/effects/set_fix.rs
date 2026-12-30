use std::collections::{BTreeMap, BTreeSet};

use crate::fix::Fix;
use crate::parsed_source::ParsedSource;
use crate::source_file::SourceFile;
use crate::syntax::declaration_kind::DeclarationKind;
use crate::syntax::specification::Specification;
use crate::syntax::specification_key::SpecificationKey;

const INDENTATION: &str = "    ";
const CLOSING_PARENTHESIS: &str = ")";
const STARTS_OF_DECLARATIONS: [&str; 3] = ["fn ", "pub fn ", "test "];

pub fn fix_of_set(
    parsed: &ParsedSource,
    declaration: usize,
    key: SpecificationKey,
    names: BTreeSet<&str>,
) -> Option<Fix> {
    let source = &parsed.source;
    let declaration = &parsed.tree.declarations[declaration].kind;
    let set = set_of(names);
    let Some(specification) = declaration.specification() else {
        return Some(Fix::Insert {
            line: line_of_declaration(source, declaration)?,
            insert: format!("@spec({}: {set})", key.word()),
        });
    };
    if let Some(written) = specification.set_of(key) {
        return Fix::of_single_occurrence(source, written, &set);
    }
    if source.text_of(specification.body).contains('\n') {
        return Some(Fix::Insert {
            line: line_after_new_key(source, specification, key)?,
            insert: line_of_key(key, &set),
        });
    }
    let mut sets = sets_by_key(source, specification);
    sets.insert(key, &set);
    Fix::of_single_occurrence(source, specification.span, &block_of(&sets))
}

pub fn set_of(names: BTreeSet<&str>) -> String {
    let names: Vec<&str> = names.into_iter().collect();
    format!("{{ {} }}", names.join(", "))
}

pub fn sets_by_key<'source>(
    source: &'source SourceFile,
    specification: &Specification,
) -> BTreeMap<SpecificationKey, &'source str> {
    let mut sets = BTreeMap::new();
    for key in SpecificationKey::ALL {
        if let Some(set) = specification.set_of(key) {
            sets.insert(key, source.text_of(set));
        }
    }
    sets
}

pub fn block_of(sets: &BTreeMap<SpecificationKey, &str>) -> String {
    let mut keys = String::new();
    for (key, set) in sets {
        if sets.len() == 1 {
            return format!("@spec({}: {set})", key.word());
        }
        keys.push_str(&line_of_key(*key, set));
        keys.push('\n');
    }
    format!("@spec(\n{keys}{CLOSING_PARENTHESIS}")
}

fn line_of_declaration(source: &SourceFile, declaration: &DeclarationKind) -> Option<usize> {
    let name = match declaration {
        DeclarationKind::Function(function) => function.name,
        DeclarationKind::Test(test) => test.name,
        _ => return None,
    };
    if !STARTS_OF_DECLARATIONS.contains(&source.line_before(name.start)) {
        return None;
    }
    Some(source.line_of(name.start))
}

fn line_after_new_key(
    source: &SourceFile,
    specification: &Specification,
    new_key: SpecificationKey,
) -> Option<usize> {
    let closing_parenthesis = specification.body.end - CLOSING_PARENTHESIS.len();
    if !source.line_before(closing_parenthesis).is_empty() {
        return None;
    }
    let mut line = source.line_of(closing_parenthesis);
    for key in SpecificationKey::ALL.into_iter().rev() {
        let Some(set) = specification.set_of(key) else {
            continue;
        };
        let has_its_own_line = source.line_before(set.start) == start_of_key(key)
            && source.byte_at(set.end) == Some(b',');
        if !has_its_own_line {
            return None;
        }
        if key > new_key {
            line = source.line_of(set.start);
        }
    }
    Some(line)
}

fn line_of_key(key: SpecificationKey, set: &str) -> String {
    format!("{}{set},", start_of_key(key))
}

fn start_of_key(key: SpecificationKey) -> String {
    format!("{INDENTATION}{}: ", key.word())
}

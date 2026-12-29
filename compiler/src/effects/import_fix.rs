use crate::fix::Fix;
use crate::parsed_source::ParsedSource;

pub fn fix_of_import(parsed: &ParsedSource, path: &str) -> Option<Fix> {
    let source = &parsed.source;
    let imports = &parsed.tree.imports;
    let mut line = source.line_of(imports.first()?.span.start);
    for import in imports {
        if source.dotted_text(&import.path).as_str() < path {
            line = source.line_of(import.span.end) + 1;
        }
    }
    Some(Fix::Insert {
        line,
        insert: format!("import {path}"),
    })
}

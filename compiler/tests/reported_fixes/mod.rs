use std::collections::BTreeMap;

use otk0::fix::Fix;

pub fn fixes_by_file(report: &str) -> BTreeMap<String, Vec<Fix>> {
    let mut fixes: BTreeMap<String, Vec<Fix>> = BTreeMap::new();
    for diagnostic in report.lines() {
        if let Some((_, fix)) = diagnostic.split_once("\"fix\":{") {
            let file = text_at(diagnostic, "file").expect("a diagnostic names its file");
            fixes.entry(file).or_default().push(fix_in(fix));
        }
    }
    fixes
}

fn fix_in(json: &str) -> Fix {
    let line = number_at(json, "line");
    if let Some(insert) = text_at(json, "insert") {
        return Fix::Insert { line, insert };
    }
    if let Some(delete) = text_at(json, "delete") {
        return Fix::Delete { line, delete };
    }
    Fix::Replace {
        line,
        replace: text_at(json, "replace").expect("the replaced text"),
        with: text_at(json, "with").expect("the text in its place"),
    }
}

fn number_at(json: &str, key: &str) -> usize {
    let (_, rest) = json.split_once(&format!("\"{key}\":")).expect("the key");
    let digits = rest.split(',').next().expect("a text before the comma");
    digits.parse().expect("a number")
}

fn text_at(json: &str, key: &str) -> Option<String> {
    let (_, rest) = json.split_once(&format!("\"{key}\":\""))?;
    let mut text = String::new();
    let mut characters = rest.chars();
    loop {
        match characters.next().expect("the closing quote") {
            '"' => return Some(text),
            '\\' => text.push(escaped(characters.next().expect("an escaped character"))),
            character => text.push(character),
        }
    }
}

fn escaped(character: char) -> char {
    match character {
        '"' | '\\' => character,
        'n' => '\n',
        't' => '\t',
        other => panic!("an unexpected escape: \\{other}"),
    }
}

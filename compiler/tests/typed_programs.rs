mod generated_programs;
mod otk0_command;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use generated_programs::directory_of_programs;
use otk0_command::{assert_output, run_in};

const MARKER: &str = " // expect-error: ";
const CODES_IN_EVERY_RUN: [&str; 15] = [
    "E0205", "E0206", "E0208", "E0209", "E0213", "E0216", "E0217", "E0218", "E0224", "E0701",
    "E0702", "E0703", "E0704", "E0705", "E0706",
];

fn directory_of_typed_programs(name: &str) -> PathBuf {
    directory_of_programs("tests/typed-programs.sh", name)
}

fn planted_errors(directory: &Path) -> BTreeMap<String, String> {
    let mut planted = BTreeMap::new();
    for entry in fs::read_dir(directory.join("wrong")).expect("the directory is readable") {
        let path = entry.expect("a file").path();
        let name = path.file_name().and_then(|name| name.to_str());
        let name = name.expect("a name in UTF-8");
        let text = fs::read_to_string(&path).expect("a text in UTF-8");
        for (index, line) in text.lines().enumerate() {
            if let Some((_, code)) = line.split_once(MARKER) {
                let place = format!("line {}: {code}", index + 1);
                planted.insert(format!("wrong/{name}"), place);
            }
        }
    }
    planted
}

fn value_of<'a>(line: &'a str, key: &str) -> &'a str {
    let (_, rest) = line.split_once(&format!("\"{key}\":")).expect("the key");
    let (value, _) = rest.split_once(',').expect("another key after this one");
    value.trim_matches('"')
}

fn diagnostics_by_file(output: &str) -> BTreeMap<String, Vec<String>> {
    let mut diagnostics: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in output.lines() {
        let place = format!(
            "line {}: {}",
            value_of(line, "line"),
            value_of(line, "code")
        );
        let file = String::from(value_of(line, "file"));
        diagnostics.entry(file).or_default().push(place);
    }
    diagnostics
}

#[test]
fn right_programs_check_clean() {
    let directory = directory_of_typed_programs("typed_programs_to_accept");
    assert_output(&run_in(&directory, &["check", "right"]), 0, "", "");
}

#[test]
fn a_planted_error_gives_exactly_its_own_diagnostic() {
    let directory = directory_of_typed_programs("typed_programs_to_refuse");
    let output = run_in(&directory, &["check", "--json", "wrong"]);
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(output.status.code(), Some(1));
    let lines = String::from_utf8(output.stdout).expect("diagnostics in UTF-8");
    let mut diagnostics = diagnostics_by_file(&lines);
    for (file, planted) in planted_errors(&directory) {
        let found = diagnostics.remove(&file).unwrap_or_default();
        assert_eq!(found, [planted], "{file}");
    }
    assert_eq!(diagnostics, BTreeMap::new());
}

#[test]
fn planted_errors_are_varied() {
    let directory = directory_of_typed_programs("typed_programs_to_count");
    let mut missing = BTreeSet::from(CODES_IN_EVERY_RUN);
    for planted in planted_errors(&directory).values() {
        missing.retain(|code| !planted.ends_with(code));
    }
    assert_eq!(missing, BTreeSet::new());
}

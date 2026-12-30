mod applied_fixes;
mod generated_function;
mod generated_programs;
mod otk0_command;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use applied_fixes::with_fixes_applied;
use generated_function::{GeneratedFunction, functions_in};
use generated_programs::directory_of_programs;
use otk0::fix::Fix;
use otk0::modules::module_check::check_modules;
use otk0::modules::module_loader::load_modules;
use otk0_command::{assert_output, run_in};

const MARKER: &str = " // expect-error: ";
const CODES_IN_EVERY_RUN: [&str; 24] = [
    "E0205", "E0206", "E0208", "E0209", "E0213", "E0216", "E0217", "E0218", "E0224", "E0301",
    "E0302", "E0303", "E0304", "E0401", "E0402", "E0403", "E0404", "E0405", "E0701", "E0702",
    "E0703", "E0704", "E0705", "E0706",
];
const USES_IN_EVERY_RUN: [&str; 6] = [
    "a call with `?`",
    "a call with `try`",
    "`debug` in a function without `needs`",
    "`needs` of a function",
    "a set of two errors",
    "two functions that call each other and share an effect",
];
const REPAIRS_IN_EVERY_RUN: [(&str, &str); 6] = [
    ("E0301", "a longer set"),
    ("E0301", "a new block"),
    ("E0301", "a new key"),
    ("E0401", "a longer set"),
    ("E0401", "a new block"),
    ("E0401", "a new key"),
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

fn uses_in(functions: &[GeneratedFunction]) -> BTreeSet<&'static str> {
    let mut uses = BTreeSet::new();
    for function in functions {
        if function.text.contains(")?") {
            uses.insert("a call with `?`");
        }
        if function.text.contains("try ") {
            uses.insert("a call with `try`");
        }
        if function.needs.is_empty() && function.text.contains("debug(") {
            uses.insert("`debug` in a function without `needs`");
        }
        if !function.needs.is_empty() {
            uses.insert("`needs` of a function");
        }
        if function.fails.len() > 1 {
            uses.insert("a set of two errors");
        }
        if functions
            .iter()
            .any(|other| function.shares_an_effect_and_calls_with(other))
        {
            uses.insert("two functions that call each other and share an effect");
        }
    }
    uses
}

fn fixes_of(file: &Path) -> Vec<Fix> {
    let modules = load_modules(file, None).expect("the file is readable");
    let diagnostics = check_modules(&modules).into_iter();
    diagnostics
        .filter_map(|diagnostic| diagnostic.fix)
        .collect()
}

fn form_of(fix: &Fix) -> &'static str {
    match fix {
        Fix::Insert { insert, .. } if insert.starts_with("@spec(") => "a new block",
        Fix::Insert { .. } => "a new key",
        Fix::Replace { .. } => "a longer set",
        Fix::Delete { .. } => "a deleted line",
    }
}

fn has_an_added_line(wrong: &str, right: &str) -> bool {
    wrong.lines().count() > right.lines().count()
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

#[test]
fn right_programs_use_effects_and_errors() {
    let directory = directory_of_typed_programs("typed_programs_to_read").join("right");
    let mut missing = BTreeSet::from(USES_IN_EVERY_RUN);
    for entry in fs::read_dir(directory).expect("the directory is readable") {
        let path = entry.expect("a file").path();
        let text = fs::read_to_string(path).expect("a text in UTF-8");
        for found in uses_in(&functions_in(&text)) {
            missing.remove(found);
        }
    }
    assert_eq!(missing, BTreeSet::new());
}

#[test]
fn a_fix_repairs_a_set_that_lacks_a_name() {
    let directory = directory_of_typed_programs("typed_programs_to_repair");
    fs::create_dir(directory.join("repaired")).expect("the directory is creatable");
    let mut missing = BTreeSet::from(REPAIRS_IN_EVERY_RUN);
    for (file, planted) in planted_errors(&directory) {
        let (_, code) = planted.split_once(": ").expect("a line and a code");
        let wrong = fs::read_to_string(directory.join(&file)).expect("a text in UTF-8");
        let twin = directory.join(file.replace("wrong/", "right/"));
        let right = fs::read_to_string(twin).expect("a text in UTF-8");
        if code != "E0301" && (code != "E0401" || has_an_added_line(&wrong, &right)) {
            continue;
        }
        let fixes = fixes_of(&directory.join(&file));
        assert_eq!(fixes.len(), 1, "{file}: {fixes:?}");
        missing.retain(|repair| *repair != (code, form_of(&fixes[0])));
        let repaired = with_fixes_applied(&wrong, &fixes);
        let repaired_file = directory.join(file.replace("wrong/", "repaired/"));
        fs::write(repaired_file, repaired).expect("the file is writable");
    }
    assert_eq!(missing, BTreeSet::new());
    let check = run_in(&directory, &["check", "repaired"]);
    assert_output(&check, 0, "", "");
}

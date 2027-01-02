mod applied_fixes;
mod calls_of_functions;
mod diagnostic_value;
mod generated_function;
mod generated_programs;
mod numbers_of_a_run;
mod otk0_command;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use applied_fixes::with_fixes_applied;
use diagnostic_value::value_of;
use generated_function::{GeneratedFunction, functions_in};
use generated_programs::{directory_of_programs, seeds_of_this_run};
use otk0::fix::Fix;
use otk0::modules::module_check::check_modules;
use otk0::modules::module_loader::load_modules;
use otk0_command::{assert_output, run_in};

const SEEDS: RangeInclusive<u32> = 1..=3;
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
const PLACES_IN_EVERY_RUN: [(&str, &str); 7] = [
    ("E0206", "the type of `self`"),
    ("E0209", "a number after `!`"),
    ("E0210", "the type of `self`"),
    ("E0303", "a function that another one calls"),
    ("E0303", "one of two functions that call each other"),
    ("E0403", "a function that another one calls"),
    ("E0403", "one of two functions that call each other"),
];
const CODES_OF_SETS: [&str; 4] = ["E0301", "E0303", "E0401", "E0403"];
const REPAIRS_IN_EVERY_RUN: [(&str, &str); 19] = [
    ("E0301", "another text"),
    ("E0301", "a new block"),
    ("E0301", "a new key"),
    ("E0303", "another text"),
    ("E0303", "another block"),
    ("E0303", "no block"),
    ("E0303", "no key"),
    ("E0303", "any form after `otk0 fmt`"),
    ("E0401", "another text"),
    ("E0401", "a new block"),
    ("E0401", "a new key"),
    ("E0403", "another text"),
    ("E0403", "another block"),
    ("E0403", "no block"),
    ("E0403", "no key"),
    ("E0403", "any form after `otk0 fmt`"),
    ("E0404", "another text"),
    ("E0703", "no import"),
    ("E0703", "no import of a type"),
];
const DECIDED_BY_THE_CALLERS_OF_A_NEW_ERROR: [&str; 3] = ["E0218", "E0401", "E0402"];

fn directories_of_typed_programs(name: &str) -> impl Iterator<Item = PathBuf> {
    seeds_of_this_run(SEEDS)
        .map(move |seed| directory_of_programs("tests/typed-programs.sh", name, seed))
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

fn text_of(directory: &Path, file: &str) -> String {
    fs::read_to_string(directory.join(file)).expect("a text in UTF-8")
}

fn twin_of(wrong_file: &str) -> String {
    wrong_file.replace("wrong/", "right/")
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

fn share_an_effect_and_call_each_other(
    first: &GeneratedFunction,
    second: &GeneratedFunction,
) -> bool {
    let share_an_effect = first.needs.iter().any(|name| second.needs.contains(name));
    first.name != second.name && share_an_effect && first.calls(second) && second.calls(first)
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
            .any(|other| share_an_effect_and_call_each_other(function, other))
        {
            uses.insert("two functions that call each other and share an effect");
        }
    }
    uses
}

fn places_of_the_planted_error(right: &str, wrong: &str) -> BTreeSet<&'static str> {
    let mut places = BTreeSet::new();
    if first_change(right, wrong) == Some((b'-', b'!')) {
        places.insert("a number after `!`");
    }
    let functions = functions_in(right);
    for (function, planted) in functions.iter().zip(&functions_in(wrong)) {
        if type_of_self(function) != type_of_self(planted) {
            places.insert("the type of `self`");
        }
        if has_a_namesake(function, &functions) || !has_an_added_name(function, planted) {
            continue;
        }
        for caller in &functions {
            if caller.name == function.name || !caller.calls(function) {
                continue;
            }
            places.insert(if function.calls(caller) {
                "one of two functions that call each other"
            } else {
                "a function that another one calls"
            });
        }
    }
    places
}

fn type_of_self(function: &GeneratedFunction) -> Option<&str> {
    let (_, signature) = function.text.split_once("self: ")?;
    signature.split([',', ')']).next()
}

fn has_a_namesake(function: &GeneratedFunction, functions: &[GeneratedFunction]) -> bool {
    let namesakes = functions.iter().filter(|other| other.name == function.name);
    namesakes.count() > 1
}

fn first_change(right: &str, wrong: &str) -> Option<(u8, u8)> {
    let mut pairs = right.bytes().zip(wrong.bytes());
    pairs.find(|(before, after)| before != after)
}

fn has_an_added_name(function: &GeneratedFunction, planted: &GeneratedFunction) -> bool {
    let has_an_added_effect = planted
        .needs
        .iter()
        .any(|name| !function.needs.contains(name));
    let has_an_added_error = planted
        .fails
        .iter()
        .any(|name| !function.fails.contains(name));
    has_an_added_effect || has_an_added_error
}

fn fixes_of(file: &Path) -> Vec<Fix> {
    let modules = load_modules(file, None).expect("the file is readable");
    let diagnostics = check_modules(&modules).into_iter();
    diagnostics
        .filter_map(|diagnostic| diagnostic.fix)
        .collect()
}

fn formatted_copy(directory: &Path, copy: &str, text: &str) -> String {
    fs::write(directory.join(copy), text).expect("the file is writable");
    assert_output(&run_in(directory, &["fmt", copy]), 0, "", "");
    text_of(directory, copy)
}

fn form_of(fix: &Fix) -> &'static str {
    match fix {
        Fix::Insert { insert, .. } if insert.starts_with("@spec(") => "a new block",
        Fix::Insert { .. } => "a new key",
        Fix::Replace { replace, .. } if replace.starts_with("@spec(") => "another block",
        Fix::Replace { .. } => "another text",
        Fix::Delete { delete, .. } if delete.starts_with("@spec(") => "no block",
        Fix::Delete { delete, .. } if !delete.starts_with("import ") => "no key",
        Fix::Delete { delete, .. } if delete.contains("Error") => "no import of a type",
        Fix::Delete { .. } => "no import",
    }
}

fn has_an_arm_for_a_taken_error(
    functions: &[GeneratedFunction],
    functions_with_the_planted_error: &[GeneratedFunction],
) -> bool {
    for (function, planted) in functions.iter().zip(functions_with_the_planted_error) {
        for error in &function.fails {
            if !planted.fails.contains(error)
                && functions
                    .iter()
                    .any(|caller| matches_an_error_of(caller, function, error))
            {
                return true;
            }
        }
    }
    false
}

fn matches_an_error_of(
    caller: &GeneratedFunction,
    called: &GeneratedFunction,
    error: &str,
) -> bool {
    caller.calls(called)
        && caller.text.contains(&format!("try {}(", called.name))
        && caller.text.contains(&format!(": {error}) =>"))
}

fn has_an_added_line(wrong: &str, right: &str) -> bool {
    wrong.lines().count() > right.lines().count()
}

fn assert_planted_errors_are_repaired(
    directory: &Path,
    missing: &mut BTreeSet<(&'static str, &'static str)>,
) {
    fs::create_dir(directory.join("repaired")).expect("the directory is creatable");
    let mut files_with_a_new_error = BTreeSet::new();
    for (file, planted) in planted_errors(directory) {
        let (_, code) = planted.split_once(": ").expect("a line and a code");
        let wrong = text_of(directory, &file);
        let right = text_of(directory, &twin_of(&file));
        let has_a_new_error = code == "E0401" && has_an_added_line(&wrong, &right);
        let has_a_wrong_set = CODES_OF_SETS.contains(&code) && !has_a_new_error;
        let repaired = file.replace("wrong/", "repaired/");
        let mut text = wrong;
        let mut fixes = fixes_of(&directory.join(&file));
        if fixes.is_empty() && has_a_wrong_set {
            text = formatted_copy(directory, &repaired, &text);
            fixes = fixes_of(&directory.join(&repaired));
            missing.retain(|repair| *repair != (code, "any form after `otk0 fmt`"));
        }
        if fixes.is_empty() && !has_a_wrong_set {
            continue;
        }
        assert_eq!(fixes.len(), 1, "{file}: {fixes:?}");
        missing.retain(|repair| *repair != (code, form_of(&fixes[0])));
        fs::write(directory.join(&repaired), with_fixes_applied(&text, &fixes))
            .expect("the file is writable");
        if has_a_new_error {
            files_with_a_new_error.insert(repaired);
        }
    }
    let check = run_in(directory, &["check", "--json", "repaired"]);
    assert_eq!(String::from_utf8_lossy(&check.stderr), "");
    for diagnostic in String::from_utf8_lossy(&check.stdout).lines() {
        assert!(
            files_with_a_new_error.contains(value_of(diagnostic, "file"))
                && DECIDED_BY_THE_CALLERS_OF_A_NEW_ERROR.contains(&value_of(diagnostic, "code")),
            "{diagnostic}"
        );
    }
}

#[test]
fn right_programs_check_clean() {
    for directory in directories_of_typed_programs("typed_programs_to_accept") {
        assert_output(&run_in(&directory, &["check", "right"]), 0, "", "");
    }
}

#[test]
fn a_planted_error_gives_exactly_its_own_diagnostic() {
    for directory in directories_of_typed_programs("typed_programs_to_refuse") {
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
}

#[test]
fn planted_errors_are_varied() {
    let mut missing = BTreeSet::from(CODES_IN_EVERY_RUN);
    for directory in directories_of_typed_programs("typed_programs_to_count") {
        for planted in planted_errors(&directory).values() {
            missing.retain(|code| !planted.ends_with(code));
        }
    }
    assert_eq!(missing, BTreeSet::new());
}

#[test]
fn errors_are_planted_at_called_functions_at_self_and_after_a_negation() {
    let mut missing = BTreeSet::from(PLACES_IN_EVERY_RUN);
    for directory in directories_of_typed_programs("typed_programs_to_locate") {
        for (file, planted) in planted_errors(&directory) {
            let (_, code) = planted.split_once(": ").expect("a line and a code");
            let wrong = text_of(&directory, &file);
            let right = text_of(&directory, &twin_of(&file));
            for place in places_of_the_planted_error(&right, &wrong) {
                missing.retain(|planted| *planted != (code, place));
            }
        }
    }
    assert_eq!(missing, BTreeSet::new());
}

#[test]
fn right_programs_use_effects_and_errors() {
    let mut missing = BTreeSet::from(USES_IN_EVERY_RUN);
    for directory in directories_of_typed_programs("typed_programs_to_read") {
        for entry in fs::read_dir(directory.join("right")).expect("the directory is readable") {
            let path = entry.expect("a file").path();
            let text = fs::read_to_string(path).expect("a text in UTF-8");
            for found in uses_in(&functions_in(&text)) {
                missing.remove(found);
            }
        }
    }
    assert_eq!(missing, BTreeSet::new());
}

#[test]
fn a_fix_repairs_the_program_with_its_planted_error() {
    let mut missing = BTreeSet::from(REPAIRS_IN_EVERY_RUN);
    for directory in directories_of_typed_programs("typed_programs_to_repair") {
        assert_planted_errors_are_repaired(&directory, &mut missing);
    }
    assert_eq!(missing, BTreeSet::new());
}

#[test]
fn an_error_is_taken_from_a_function_whose_caller_has_an_arm_for_it() {
    let mut taken_from_a_matched_function = 0;
    for directory in directories_of_typed_programs("typed_programs_to_match") {
        for (file, planted) in planted_errors(&directory) {
            if !planted.ends_with("E0401") {
                continue;
            }
            let wrong = text_of(&directory, &file);
            let right = text_of(&directory, &twin_of(&file));
            if has_an_arm_for_a_taken_error(&functions_in(&right), &functions_in(&wrong)) {
                taken_from_a_matched_function += 1;
            }
        }
    }
    assert!(taken_from_a_matched_function > 0);
}

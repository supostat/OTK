mod applied_fixes;
mod diagnostic_value;
mod generated_function;
mod generated_programs;
mod numbers_of_a_run;
mod otk0_command;
mod reported_fixes;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use applied_fixes::with_fixes_applied;
use diagnostic_value::value_of;
use generated_function::{GeneratedFunction, functions_in};
use generated_programs::{directory_of_programs, seeds_of_this_run};
use otk0::fix::Fix;
use otk0_command::{assert_output, run_in};
use reported_fixes::fixes_by_file;

const SEEDS: RangeInclusive<u32> = 1..=3;
const MOST_RUNS: usize = 5;
const MOST_ROUNDS: usize = 20;
const FEWEST_ADDED_NAMES: usize = 100;
const CODES_OF_MISSING_NAMES: [&str; 2] = ["E0301", "E0401"];
const EFFECTS: [&str; 7] = ["env", "fs", "io", "net", "proc", "rand", "time"];
const ERRORS: [&str; 2] = ["Str", "i64"];

#[derive(Default)]
struct AddedNames {
    effects: usize,
    errors: usize,
}

fn directory_of_canonical_programs(name: &str, seed: u32) -> PathBuf {
    let directory = directory_of_programs("tests/typed-programs.sh", name, seed).join("right");
    format_programs(&directory);
    directory
}

#[track_caller]
fn format_programs(directory: &Path) {
    assert_output(&run_in(directory, &["fmt", "."]), 0, "", "");
}

fn texts_in(directory: &Path) -> BTreeMap<String, String> {
    let mut texts = BTreeMap::new();
    for entry in fs::read_dir(directory).expect("the directory is readable") {
        let path = entry.expect("a file").path();
        let name = path.file_name().and_then(|name| name.to_str());
        let text = fs::read_to_string(&path).expect("a text in UTF-8");
        texts.insert(format!("./{}", name.expect("a name in UTF-8")), text);
    }
    texts
}

fn write_texts(directory: &Path, texts: &BTreeMap<String, String>) {
    for (file, text) in texts {
        fs::write(directory.join(file), text).expect("the file is writable");
    }
}

fn report_of(directory: &Path) -> String {
    let output = run_in(directory, &["check", "--json", "."]);
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    String::from_utf8(output.stdout).expect("diagnostics in UTF-8")
}

#[track_caller]
fn fixes_for_every_file(report: &str) -> BTreeMap<String, Vec<Fix>> {
    let fixes = fixes_by_file(report);
    for diagnostic in report.lines() {
        let file = value_of(diagnostic, "file");
        assert!(fixes.contains_key(file), "no fix for {file} in {report}");
    }
    fixes
}

fn repaired_texts(
    directory: &Path,
    fixes: &BTreeMap<String, Vec<Fix>>,
) -> BTreeMap<String, String> {
    let mut texts = BTreeMap::new();
    for (file, fixes) in fixes {
        let text = fs::read_to_string(directory.join(file)).expect("a text in UTF-8");
        texts.insert(file.clone(), with_fixes_applied(&text, fixes));
    }
    texts
}

fn without_sets(canonical_text: &str) -> String {
    let mut text = String::new();
    for line in canonical_text.lines() {
        let key = line.trim_start_matches("@spec(").trim_start_matches("    ");
        if !key.starts_with("needs: {") && !key.starts_with("fails: {") {
            text.push_str(line);
            text.push('\n');
        }
    }
    without_unused_types(&text.replace("@spec(\n)\n", ""))
}

fn without_unused_types(text: &str) -> String {
    let (imports, others) = text.split_at(end_of_imports(text));
    let mut remaining = String::new();
    for import in imports.lines() {
        let name = import.rsplit('.').next().expect("the last name of a path");
        let is_type = name.starts_with(|first: char| first.is_ascii_uppercase());
        if !is_type || others.contains(name) {
            remaining.push_str(import);
            remaining.push('\n');
        }
    }
    remaining + others
}

fn end_of_imports(text: &str) -> usize {
    let mut end = 0;
    for line in text.lines() {
        if !line.starts_with("import ") {
            break;
        }
        end += line.len() + 1;
    }
    end
}

fn with_unused_names(canonical_text: &str, added: &mut AddedNames) -> String {
    let functions = functions_in(canonical_text);
    let mut text = String::from(canonical_text);
    for (position, function) in functions.iter().enumerate() {
        if !function.needs.is_empty() || !function.fails.is_empty() {
            continue;
        }
        let mut sets = format!("needs: {{ {} }}", EFFECTS[added.effects % EFFECTS.len()]);
        added.effects += 1;
        if !reaches_itself(&functions, position) {
            let error = ERRORS[added.errors % ERRORS.len()];
            sets.push_str(&format!(", fails: {{ {error} }}"));
            added.errors += 1;
        }
        let widened = with_first_keys(&function.text, &sets);
        assert_eq!(text.matches(&function.text).count(), 1, "{}", function.name);
        text = text.replace(&function.text, &widened);
    }
    text
}

fn reaches_itself(functions: &[GeneratedFunction], position: usize) -> bool {
    let mut reached = BTreeSet::new();
    let mut waiting = vec![position];
    while let Some(caller) = waiting.pop() {
        for (called, function) in functions.iter().enumerate() {
            if functions[caller].calls(function) && reached.insert(called) {
                waiting.push(called);
            }
        }
    }
    reached.contains(&position)
}

fn with_first_keys(function: &str, sets: &str) -> String {
    if function.starts_with("@spec(") {
        function.replacen("@spec(", &format!("@spec({sets}, "), 1)
    } else {
        format!("@spec({sets})\n{function}")
    }
}

#[test]
fn sets_that_say_too_little_are_repaired_by_the_fixes_alone() {
    for seed in seeds_of_this_run(SEEDS) {
        let directory = directory_of_canonical_programs("sets_that_say_too_little", seed);
        let canonical_texts = texts_in(&directory);
        let mut texts = canonical_texts.clone();
        for text in texts.values_mut() {
            *text = without_sets(text);
            assert!(
                !text.contains("needs: {") && !text.contains("fails: {"),
                "{text}"
            );
        }
        write_texts(&directory, &texts);
        format_programs(&directory);

        let mut report = report_of(&directory);
        assert_eq!(fixes_for_every_file(&report).len(), canonical_texts.len());
        let mut runs = 1;
        while !report.is_empty() {
            assert!(runs < MOST_RUNS, "seed {seed}, run {runs}: {report}");
            for diagnostic in report.lines() {
                let code = value_of(diagnostic, "code");
                assert!(CODES_OF_MISSING_NAMES.contains(&code), "{diagnostic}");
            }
            write_texts(
                &directory,
                &repaired_texts(&directory, &fixes_for_every_file(&report)),
            );
            report = report_of(&directory);
            runs += 1;
        }
        println!("seed {seed}: {runs} runs");
        assert_output(&run_in(&directory, &["fmt", "--check", "."]), 0, "", "");
        assert_eq!(texts_in(&directory), canonical_texts, "seed {seed}");
    }
}

#[test]
fn sets_that_say_too_much_are_repaired_by_rounds_of_fixes_and_formatting() {
    let mut added_in_the_run = AddedNames::default();
    for seed in seeds_of_this_run(SEEDS) {
        let mut added = AddedNames::default();
        let directory = directory_of_canonical_programs("sets_that_say_too_much", seed);
        let canonical_texts = texts_in(&directory);
        let mut texts = canonical_texts.clone();
        for text in texts.values_mut() {
            *text = with_unused_names(text, &mut added);
        }
        write_texts(&directory, &texts);
        format_programs(&directory);

        let mut earlier_texts = BTreeSet::new();
        let mut report = report_of(&directory);
        let mut rounds = 0;
        while !report.is_empty() {
            assert!(
                rounds < MOST_ROUNDS,
                "seed {seed}, round {rounds}: {report}"
            );
            let repaired = repaired_texts(&directory, &fixes_for_every_file(&report));
            write_texts(&directory, &repaired);
            format_programs(&directory);
            for (file, text) in texts_in(&directory) {
                if repaired.contains_key(&file) {
                    assert!(
                        earlier_texts.insert((file, text)),
                        "seed {seed}, round {rounds}: a text came back: {report}"
                    );
                }
            }
            report = report_of(&directory);
            rounds += 1;
        }
        println!(
            "seed {seed}: {rounds} rounds, {} effects, {} errors",
            added.effects, added.errors
        );
        assert_eq!(texts_in(&directory), canonical_texts, "seed {seed}");
        added_in_the_run.effects += added.effects;
        added_in_the_run.errors += added.errors;
    }
    assert!(
        added_in_the_run.effects >= FEWEST_ADDED_NAMES,
        "{} effects",
        added_in_the_run.effects
    );
    assert!(
        added_in_the_run.errors >= FEWEST_ADDED_NAMES,
        "{} errors",
        added_in_the_run.errors
    );
}

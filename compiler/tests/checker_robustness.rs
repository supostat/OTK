mod generated_programs;
mod numbers_of_a_run;
mod otk0_command;
mod source_directory;

use std::fs;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use generated_programs::{
    directory_of_programs, programs_of_each_seed, repository_root, seeds_of_this_run,
};
use otk0_command::{assert_output, run_in};
use source_directory::directory_with;

const SEEDS: RangeInclusive<u32> = 1..=1;
const IMPORTS_IN_A_CHAIN: usize = 10_000;

#[track_caller]
fn assert_stable_check(directory: &Path, file: &str) {
    let first = run_in(directory, &["check", file]);
    let second = run_in(directory, &["check", file]);
    let errors = String::from_utf8(first.stderr).expect("messages in UTF-8");
    let exit_code = first
        .status
        .code()
        .unwrap_or_else(|| panic!("a signal ends the check of {file}: {errors}"));
    assert!(
        exit_code == 0 || exit_code == 1,
        "the check of {file} ends with {exit_code}: {errors}"
    );
    assert_eq!(errors.is_empty(), exit_code == 0, "{file}: {errors}");
    assert_eq!(first.stdout, b"", "{file}");
    assert_eq!(errors.as_bytes(), second.stderr, "{file}");
    assert_eq!(second.status.code(), Some(exit_code), "{file}");
}

fn sources_in(directory: &Path) -> Vec<String> {
    let mut sources = Vec::new();
    for entry in fs::read_dir(directory).expect("the directory is readable") {
        let path = entry.expect("a file").path();
        if path.extension().is_some_and(|extension| extension == "otk") {
            let name = path.file_name().and_then(|name| name.to_str());
            sources.push(String::from(name.expect("a name in UTF-8")));
        }
    }
    sources
}

fn assert_stable_checks(directory: &Path, least_sources: usize) {
    let sources = sources_in(directory);
    assert!(sources.len() >= least_sources, "{directory:?}");
    for source in sources {
        assert_stable_check(directory, &source);
    }
}

fn chain_of_modules(last_result: &str) -> Vec<(String, String)> {
    let mut files = Vec::new();
    for index in 0..IMPORTS_IN_A_CHAIN {
        let name = if index == 0 {
            String::from("main.otk")
        } else {
            format!("link_{index}.otk")
        };
        let next = index + 1;
        files.push((
            name,
            format!(
                "import link_{next}\n\npub fn depth() -> i64 {{\n    return link_{next}.depth() + 1\n}}\n"
            ),
        ));
    }
    files.push((
        format!("link_{IMPORTS_IN_A_CHAIN}.otk"),
        format!("pub fn depth() -> i64 {{\n    return {last_result}\n}}\n"),
    ));
    files
}

fn directory_with_chain(name: &str, last_result: &str) -> PathBuf {
    let files = chain_of_modules(last_result);
    let mut borrowed = Vec::new();
    for (file, text) in &files {
        borrowed.push((file.as_str(), text.as_str()));
    }
    directory_with(name, &borrowed)
}

#[test]
fn every_golden_source_is_checked_without_a_panic() {
    assert_stable_checks(&repository_root().join("tests/golden/parse"), 30);
}

#[test]
fn every_random_program_is_checked_without_a_panic() {
    for seed in seeds_of_this_run(SEEDS) {
        let directory =
            directory_of_programs("tests/random-programs.sh", "random_programs_to_check", seed);
        assert_stable_checks(&directory, programs_of_each_seed());
    }
}

#[test]
fn a_chain_of_ten_thousand_imports_is_checked() {
    let directory = directory_with_chain("chain_of_imports", "0");
    assert_stable_check(&directory, "main.otk");
    assert_output(&run_in(&directory, &["check", "main.otk"]), 0, "", "");
}

#[test]
fn an_error_at_the_end_of_ten_thousand_imports_is_found() {
    let directory = directory_with_chain("chain_of_imports_with_an_error", "true");
    assert_stable_check(&directory, "main.otk");
    let expected =
        "link_10000.otk:2:12: error[E0209] type_mismatch: expected `i64`, found `bool`\n";
    assert_output(&run_in(&directory, &["check", "main.otk"]), 1, "", expected);
}

#[test]
fn expressions_at_the_bound_of_nesting_are_checked() {
    let vector = format!("{}1{}", "[".repeat(120), "]".repeat(120));
    let sum = "size + ".repeat(120) + "size";
    let opening_branch = "if size > 1 { 1 } else { ";
    let branches = opening_branch.repeat(40) + "size" + &" }".repeat(40);
    let options = format!("{}size{}", "Some(".repeat(60), ")".repeat(60));
    for (index, value) in [vector, sum, branches, options].iter().enumerate() {
        let directory = directory_with(
            &format!("nested_expressions_{index}"),
            &[(
                "main.otk",
                &format!("pub fn show(size: i64) {{\n    debug({value})\n    debug(size)\n}}\n"),
            )],
        );
        assert_output(&run_in(&directory, &["check", "main.otk"]), 0, "", "");
    }
}

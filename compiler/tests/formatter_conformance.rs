mod conformance_suite;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use conformance_suite::assert_suite_passes;

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn format(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_otk0"))
        .current_dir(repository_root())
        .arg("fmt")
        .args(arguments)
        .output()
        .expect("otk0 starts")
}

#[test]
fn every_pair_of_layouts_passes() {
    assert_suite_passes(&["tests/fmt"]);
}

#[test]
fn check_lists_every_input_of_the_pairs_and_no_output() {
    let mut inputs = Vec::new();
    for entry in fs::read_dir(repository_root().join("tests/fmt")).expect("the pairs") {
        let name = entry.expect("a pair").file_name();
        let name = name.to_str().expect("a name in UTF-8");
        if name.ends_with(".in.otk") {
            inputs.push(format!("tests/fmt/{name}"));
        }
    }
    inputs.sort();
    let output = format(&["tests/fmt", "--check"]);
    let mut listed = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let (file, _) = line.rsplit_once(':').expect("file:line");
        listed.push(String::from(file));
    }
    assert_eq!(listed, inputs);
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn the_example_programs_are_canonical() {
    let output = format(&["--check", "examples/"]);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn formatting_is_stable_and_keeps_the_tree_of_every_source() {
    let output = Command::new("sh")
        .current_dir(repository_root())
        .arg("tests/fmt-fixed-point.sh")
        .arg(env!("CARGO_BIN_EXE_otk0"))
        .args(["tests", "examples"])
        .output()
        .expect("the fixed-point script starts");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_broken_file_is_reported_and_left_untouched() {
    for (name, text, problem) in [
        (
            "lexical_error.otk",
            "fn  f( ) { a # b }",
            ":1:14: error[E0001] unexpected_character: unexpected `#`\n",
        ),
        (
            "syntax_error.otk",
            "fn  f( ) { }\nconst  A = 1",
            ":2:10: error[E0101] unexpected_token: expected `:` and a type, found `=`\n",
        ),
    ] {
        let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        fs::write(&file, text).expect("the file is writable");
        let path = file.to_str().expect("a path in UTF-8");
        for arguments in [vec![path], vec![path, "--check"]] {
            let output = format(&arguments);
            assert_eq!(String::from_utf8_lossy(&output.stdout), "");
            assert_eq!(
                String::from_utf8_lossy(&output.stderr),
                format!("{path}{problem}")
            );
            assert_eq!(output.status.code(), Some(1));
            assert_eq!(fs::read_to_string(&file).expect("the file"), text);
        }
    }
}

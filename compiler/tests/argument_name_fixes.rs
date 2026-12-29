mod source_directory;

use std::fs;
use std::path::Path;

use otk0::diagnostic::Diagnostic;
use otk0::fix::Fix;
use otk0::modules::module_check::check_modules;
use otk0::modules::module_loader::load_modules;
use source_directory::directory_with;

const DECLARATIONS: &str = "\
pub fn resize(image: i64, width: i64, height: i64) -> i64 {
    return image * width * height
}

pub fn f(a: i64, b: i64, c: i64, d: i64) -> i64 {
    return a + b + c + d
}

pub fn two(first: i64, second: i64) -> i64 {
    return first + second
}

pub fn grow(size: i64, mut count: i64, step: i64) -> i64 {
    count = count + step
    return size + count
}

pub fn area(width: i64, scale: i64, height: i64) -> i64 {
    return width * scale * height
}

pub fn changed(image: i64, width: i64, size2: i64, a: i64) -> i64 {
    var count = image + width + size2 + a
";

fn program_with(statement: &str) -> String {
    format!("{DECLARATIONS}    count = count + 1\n    {statement}\n}}\n")
}

fn diagnostics_of(file: &Path) -> Vec<Diagnostic> {
    check_modules(&load_modules(file, None).expect("the file is readable"))
}

fn fix(replace: &str, with: &str) -> Option<Fix> {
    Some(Fix {
        line: DECLARATIONS.lines().count() + 2,
        replace: String::from(replace),
        with: String::from(with),
    })
}

fn applied(text: &str, fix: &Fix) -> String {
    let mut lines = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if index + 1 == fix.line {
            assert_eq!(line.matches(&fix.replace).count(), 1, "{line}\n{fix:?}");
            lines.push(line.replace(&fix.replace, &fix.with));
        } else {
            lines.push(String::from(line));
        }
    }
    lines.join("\n") + "\n"
}

#[track_caller]
fn assert_repaired_by(name: &str, statement: &str, fixes: &[(&str, &str)]) {
    let mut text = program_with(statement);
    let directory = directory_with(name, &[("main.otk", &text)]);
    let file = directory.join("main.otk");
    let mut found = Vec::new();
    for diagnostic in diagnostics_of(&file) {
        assert_eq!(diagnostic.code.code(), "E0705", "{diagnostic:?}");
        found.push(diagnostic.fix);
    }
    let mut expected = Vec::new();
    for (replace, with) in fixes {
        expected.push(fix(replace, with));
    }
    assert_eq!(found, expected, "{statement}");
    for remaining in (0..fixes.len()).rev() {
        let first = diagnostics_of(&file).remove(0);
        text = applied(&text, &first.fix.expect("a fix"));
        fs::write(&file, &text).expect("the file is writable");
        assert_eq!(diagnostics_of(&file).len(), remaining, "{text}");
    }
}

#[test]
fn equal_arguments_without_their_names_are_repaired_one_by_one() {
    assert_repaired_by(
        "equal_numbers",
        "return resize(image, 1, 1)",
        &[("1,", "width: 1,"), ("1)", "height: 1)")],
    );
    assert_repaired_by(
        "equal_variables",
        "return resize(image, width, width)",
        &[("width,", "width: width,"), ("width)", "height: width)")],
    );
    assert_repaired_by(
        "three_equal_numbers",
        "return f(a, 1, 1, 1)",
        &[
            ("a, 1, 1", "a, b: 1, 1"),
            ("1, 1, 1", "1, c: 1, 1"),
            ("1)", "d: 1)"),
        ],
    );
}

#[test]
fn an_argument_whose_text_is_a_part_of_another_one_is_repaired() {
    assert_repaired_by(
        "text_in_a_name",
        "return grow(size2, mut count, 2)",
        &[("mut count", "count: mut count"), ("2)", "step: 2)")],
    );
}

#[test]
fn an_argument_of_several_lines_gets_its_name_on_its_first_line() {
    assert_repaired_by(
        "argument_of_several_lines",
        concat!(
            "return area(width, match true {\n",
            "        true => 1,\n",
            "        false => 2,\n",
            "    }, height: 3)",
        ),
        &[("match true {", "scale: match true {")],
    );
    assert_repaired_by(
        "argument_of_several_lines_before_a_comment",
        concat!(
            "return area(width, if true { // {\n",
            "        1\n",
            "    } else {\n",
            "        2\n",
            "    }, height: 3)",
        ),
        &[("if true { // {", "scale: if true { // {")],
    );
}

#[test]
fn a_name_that_is_not_needed_is_removed() {
    assert_repaired_by(
        "name_in_a_call_with_two_arguments",
        "return two(1, second: 2)",
        &[("second: 2", "2")],
    );
    assert_repaired_by(
        "name_of_the_first_argument",
        "return resize(image: image, width: 1, height: 2)",
        &[("image: image", "image")],
    );
    assert_repaired_by(
        "equal_names",
        "return two(two(first: 1, 2), second: two(first: 1, 2))",
        &[
            ("two(first: 1, 2),", "two(1, 2),"),
            ("second: two(first: 1, 2)", "two(first: 1, 2)"),
            ("two(first: 1, 2))", "two(1, 2))"),
        ],
    );
}

#[test]
fn a_name_above_its_value_is_removed_from_its_own_line() {
    assert_repaired_by(
        "name_above_its_value",
        "return two(1, second:\n        2)",
        &[("second:", "")],
    );
    assert_repaired_by(
        "name_above_a_value_of_several_lines",
        concat!(
            "return two(1, second :match true {\n",
            "        true => 1,\n",
            "        false => 2,\n",
            "    })",
        ),
        &[("second :match true {", "match true {")],
    );
}

#[test]
fn a_wrong_name_and_another_order_have_no_fix() {
    for statement in [
        "return resize(image, size: 1, height: 2)",
        "return resize(image, height: 1, width: 2)",
    ] {
        let directory = directory_with(
            "wrong_argument_name",
            &[("main.otk", &program_with(statement))],
        );
        let diagnostics = diagnostics_of(&directory.join("main.otk"));
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        assert_eq!(diagnostics[0].code.code(), "E0705");
        assert_eq!(diagnostics[0].fix, None);
    }
}

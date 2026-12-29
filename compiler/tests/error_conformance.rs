mod conformance_suite;
mod otk0_command;
mod source_directory;

use conformance_suite::assert_suite_passes;
use otk0_command::{assert_output, run_in};
use source_directory::directory_with;

const SIZE_OF: &str = concat!(
    "pub enum SizeError {\n    Empty,\n}\n\n",
    "@spec(fails: { SizeError })\n",
    "pub fn size_of(text: Str) -> i64 {\n",
    "    if text.len() == 0 {\n        fail SizeError.Empty\n    }\n",
    "    return text.len()\n}\n\n",
);

#[track_caller]
fn assert_check_of(name: &str, files: &[(&str, &str)], expected: &str) {
    let directory = directory_with(name, files);
    let exit_code = if expected.is_empty() { 0 } else { 1 };
    let output = run_in(&directory, &["check", "main.otk"]);
    assert_output(&output, exit_code, "", expected);
}

#[track_caller]
fn assert_check(name: &str, text: &str, expected: &str) {
    assert_check_of(name, &[("main.otk", text)], expected);
}

#[test]
fn every_wrong_use_of_an_error_gives_its_one_diagnostic() {
    assert_suite_passes(&["tests/compile-fail/errors"]);
}

#[test]
fn right_uses_of_errors_give_none() {
    assert_suite_passes(&["tests/check-pass/errors"]);
}

#[test]
fn the_message_about_a_bare_call_names_its_errors_and_both_ways_out() {
    assert_check(
        "bare_calls",
        concat!(
            "import std.fs\nimport std.fs.FsError\n\n",
            "pub enum SizeError {\n    Empty,\n}\n\n",
            "pub struct Place {\n    path: Str,\n}\n\n",
            "@spec(needs: { fs }, fails: { FsError, SizeError })\n",
            "pub fn size(self: Place) -> i64 {\n",
            "    let text = fs.read_text(self.path)\n",
            "    if text.len() == 0 {\n        fail SizeError.Empty\n    }\n",
            "    return text.len()\n}\n\n",
            "@spec(requires: { place.size() > 0 })\n",
            "pub fn sizes(place: Place) -> Vec<i64> {\n",
            "    return [place.size(), [place][0].size()]\n}\n",
        ),
        concat!(
            "main.otk:14:19: error[E0402] error_not_handled: `fs.read_text` can fail with `FsError`: ",
            "pass the error on with `fs.read_text(...)?` ",
            "or look at it with `match try fs.read_text(...)`\n",
            "main.otk:21:25: error[E0402] error_not_handled: ",
            "`place.size` can fail with `FsError`, `SizeError`, and a condition cannot: ",
            "look at the error with `match try place.size(...)`\n",
            "main.otk:23:19: error[E0402] error_not_handled: ",
            "`place.size` can fail with `FsError`, `SizeError`: ",
            "pass the error on with `place.size(...)?` ",
            "or look at it with `match try place.size(...)`\n",
            "main.otk:23:38: error[E0402] error_not_handled: ",
            "`size` can fail with `FsError`, `SizeError`: ",
            "pass the error on with `size(...)?` or look at it with `match try size(...)`\n",
        ),
    );
}

#[test]
fn the_message_about_a_bare_call_in_a_condition_offers_only_the_match() {
    let text = format!(
        concat!(
            "{}",
            "type Long = i64 where self > size_of(\"a\")\n\n",
            "@spec(\n",
            "    requires: {{ size_of(text) > 0 }},\n",
            "    ensures: {{ result.raw() == old(size_of(text)) }},\n",
            ")\n",
            "pub fn long(text: Str) -> Long {{\n",
            "    return Long.check(size_of(text)).unwrap()\n}}\n",
        ),
        SIZE_OF
    );
    let in_a_condition = concat!(
        "error[E0402] error_not_handled: `size_of` can fail with `SizeError`, ",
        "and a condition cannot: look at the error with `match try size_of(...)`\n",
    );
    let in_the_body = concat!(
        "error[E0402] error_not_handled: `size_of` can fail with `SizeError`: ",
        "pass the error on with `size_of(...)?` or look at it with `match try size_of(...)`\n",
    );
    assert_check(
        "bare_calls_in_conditions",
        &text,
        &format!(
            concat!(
                "main.otk:13:30: {0}",
                "main.otk:16:17: {0}",
                "main.otk:17:36: {0}",
                "main.otk:20:23: {1}",
            ),
            in_a_condition, in_the_body
        ),
    );
}

#[test]
fn the_message_about_a_needless_mark_says_how_to_read_an_option() {
    assert_check(
        "needless_marks",
        concat!(
            "fn half(size: i64) -> i64 {\n    return size / 2\n}\n\n",
            "fn place_of(part: Str) -> Option<i64> {\n    return \"a:b\".find(part)\n}\n\n",
            "pub fn total(text: Str) -> i64 {\n",
            "    let size = half(text.parse_i64()?)?\n",
            "    let outcome = try place_of(text)\n",
            "    return size + place_of(\":\")? + outcome.unwrap().unwrap()\n}\n",
        ),
        concat!(
            "main.otk:10:37: error[E0404] call_cannot_fail: ",
            "`text.parse_i64` cannot fail: remove the `?` ",
            "and look at its `Option` with `match`, `is_some()` or `unwrap()`\n",
            "main.otk:10:39: error[E0404] call_cannot_fail: ",
            "`half` cannot fail: remove the `?`\n",
            "main.otk:11:19: error[E0404] call_cannot_fail: ",
            "`place_of` cannot fail: remove the `try` ",
            "and look at its `Option` with `match`, `is_some()` or `unwrap()`\n",
            "main.otk:12:32: error[E0404] call_cannot_fail: ",
            "`place_of` cannot fail: remove the `?` ",
            "and look at its `Option` with `match`, `is_some()` or `unwrap()`\n",
        ),
    );
}

#[test]
fn the_message_about_a_misplaced_mark_shows_its_operand() {
    let text = format!(
        concat!(
            "{}",
            "@spec(fails: {{ SizeError }})\n",
            "pub fn total(text: Str, is_short: bool) -> i64 {{\n",
            "    let is_empty = try size_of(text) == 0\n",
            "    let size = if is_short {{\n        size_of(text)?\n    }} else {{\n        1\n    }}?\n",
            "    let number = (size_of(text))? + size + text?\n",
            "    return size_of(text)?? + number\n}}\n",
        ),
        SIZE_OF
    );
    assert_check(
        "misplaced_marks",
        &text,
        concat!(
            "main.otk:15:20: error[E0405] not_a_call: ",
            "`try` applies only to a call, and `size_of(text) == 0` is not one\n",
            "main.otk:20:6: error[E0405] not_a_call: ",
            "`?` applies only to a call, and `if is_short { ...` is not one\n",
            "main.otk:21:33: error[E0405] not_a_call: ",
            "`?` applies only to a call, and `(size_of(text))` is not one\n",
            "main.otk:21:48: error[E0405] not_a_call: ",
            "`?` applies only to a call, and `text` is not one\n",
            "main.otk:22:26: error[E0405] not_a_call: ",
            "`?` applies only to a call, and `size_of(text)?` is not one\n",
        ),
    );
}

#[test]
fn a_missing_or_needless_mark_is_the_only_error_of_its_place() {
    let cases = [
        (
            "match size_of(text) {\n        Ok(size) => size,\n        Err(_: SizeError) => 0,\n    }",
            "14:18: error[E0402]",
        ),
        ("size_of(text).unwrap()", "14:12: error[E0402]"),
        ("try size_of(text).unwrap()", "14:16: error[E0402]"),
        (
            "match text.parse_i64()? {\n        Some(size) => size,\n        None => 0,\n    }",
            "14:34: error[E0404]",
        ),
        (
            "match try text.parse_i64() {\n        Some(size) => size,\n        None => 0,\n    }",
            "14:18: error[E0404]",
        ),
        (
            "match try text.parse_i64() {\n        Ok(size) => size.unwrap(),\n        Err(_) => 0,\n    }",
            "14:18: error[E0404]",
        ),
        (
            "match try text.len() {\n        Ok(size) => size,\n        Err(cause) => cause.size(),\n    }",
            "16:13: error[E0219]",
        ),
        ("text.parse_i64()?.unwrap()", "14:28: error[E0404]"),
        (
            "(try text.parse_i64()).unwrap().unwrap()",
            "14:13: error[E0404]",
        ),
        ("try text.len()", "14:12: error[E0404]"),
    ];
    for (value, expected) in cases {
        let text = format!("{SIZE_OF}pub fn total(text: Str) -> i64 {{\n    return {value}\n}}\n");
        let directory = directory_with("one_error_of_a_mark", &[("main.otk", &text)]);
        let output = run_in(&directory, &["check", "main.otk"]);
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        let lines: Vec<&str> = diagnostics.lines().collect();
        assert_eq!(lines.len(), 1, "{value}: {diagnostics}");
        assert!(
            lines[0].starts_with(&format!("main.otk:{expected}")),
            "{value}: {diagnostics}"
        );
    }
}

#[test]
fn an_option_that_a_needless_mark_leaves_is_no_second_error() {
    assert_check(
        "option_behind_a_needless_mark",
        concat!(
            "pub fn number_in(text: Str) -> Option<i64> {\n",
            "    let number: Option<i64> = text.parse_i64()?\n",
            "    if number.is_some() {\n        return number\n    }\n",
            "    return text.trim().parse_i64()?\n}\n",
        ),
        concat!(
            "main.otk:2:47: error[E0404] call_cannot_fail: ",
            "`text.parse_i64` cannot fail: remove the `?` ",
            "and look at its `Option` with `match`, `is_some()` or `unwrap()`\n",
            "main.otk:6:35: error[E0404] call_cannot_fail: ",
            "`parse_i64` cannot fail: remove the `?` ",
            "and look at its `Option` with `match`, `is_some()` or `unwrap()`\n",
        ),
    );
}

#[test]
fn a_needless_mark_waits_until_the_called_functions_are_right() {
    assert_check(
        "mark_on_a_function_with_an_error",
        concat!(
            "fn size_of(text: Str) -> i64 {\n    return text\n}\n\n",
            "fn double(text: Str) -> i64 {\n    return size_of(text) * 2\n}\n\n",
            "fn half(size: i64) -> i64 {\n    return size / 2\n}\n\n",
            "pub fn first(text: Str) -> i64 {\n    return double(text)?\n}\n\n",
            "pub fn second(size: i64) -> i64 {\n    return half(size)?\n}\n",
        ),
        concat!(
            "main.otk:2:12: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:18:22: error[E0404] call_cannot_fail: `half` cannot fail: remove the `?`\n",
        ),
    );
}

#[test]
fn a_needless_mark_waits_until_a_function_that_calls_back_is_right() {
    assert_check(
        "mark_in_a_group_with_an_error",
        concat!(
            "pub fn is_even(size: i64) -> bool {\n",
            "    if size == 0 {\n        return true\n    }\n",
            "    return is_odd(size - 1)?\n}\n\n",
            "pub fn is_odd(size: i64) -> bool {\n",
            "    if size == 0 {\n        return 0\n    }\n",
            "    return is_even(size - 1)\n}\n",
        ),
        "main.otk:10:16: error[E0209] type_mismatch: expected `bool`, found `i64`\n",
    );
}

#[test]
fn a_bare_call_and_a_misplaced_mark_do_not_wait_for_other_errors() {
    let text = format!(
        concat!(
            "{}",
            "pub fn total(text: Str) -> i64 {{\n",
            "    let size: Str = 1\n",
            "    let first = size_of(size)\n",
            "    let second = try text\n",
            "    return first\n}}\n",
        ),
        SIZE_OF
    );
    assert_check(
        "marks_beside_a_type_error",
        &text,
        concat!(
            "main.otk:14:21: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:15:17: error[E0402] error_not_handled: `size_of` can fail with `SizeError`: ",
            "pass the error on with `size_of(...)?` or look at it with `match try size_of(...)`\n",
            "main.otk:16:18: error[E0405] not_a_call: ",
            "`try` applies only to a call, and `text` is not one\n",
        ),
    );
}

#[test]
fn a_mark_on_a_name_without_a_known_type_is_no_second_error() {
    let text = format!(
        concat!(
            "{}",
            "pub struct Line {{\n    size: i64,\n}}\n\n",
            "pub fn total(line: Line) -> i64 {{\n",
            "    let first = unknown?\n",
            "    let second = try line.width\n",
            "    let third = size_of?\n",
            "    return first + third?\n}}\n",
        ),
        SIZE_OF
    );
    assert_check(
        "marks_on_unknown_names",
        &text,
        concat!(
            "main.otk:18:17: error[E0205] unknown_name: there is no name `unknown` here\n",
            "main.otk:19:27: error[E0208] unknown_member: the type `Line` has no field `width`\n",
            "main.otk:20:17: error[E0215] not_a_value: `size_of` is a function, not a value: ",
            "only its call `size_of(...)` gives one\n",
        ),
    );
}

#[test]
fn a_bare_call_whose_value_nobody_takes_has_two_causes() {
    let text = format!("{SIZE_OF}pub fn show(text: Str) {{\n    size_of(text)\n}}\n");
    assert_check(
        "bare_call_that_nobody_takes",
        &text,
        concat!(
            "main.otk:14:5: error[E0704] unused_value: nobody takes this value: ",
            "give it back with `return` or discard it with `let _ = ...`\n",
            "main.otk:14:5: error[E0402] error_not_handled: `size_of` can fail with `SizeError`: ",
            "pass the error on with `size_of(...)?` or look at it with `match try size_of(...)`\n",
        ),
    );
}

#[test]
fn a_call_into_a_module_that_does_not_parse_says_nothing_about_its_mark() {
    assert_check_of(
        "marks_on_an_unparsed_module",
        &[
            (
                "main.otk",
                concat!(
                    "import shapes\n\n",
                    "fn half(size: i64) -> i64 {\n    return size / 2\n}\n\n",
                    "pub fn first() -> i64 {\n    return shapes.size()? + half(1)?\n}\n\n",
                    "pub fn second() -> i64 {\n    return shapes.size()\n}\n\n",
                    "pub fn third() -> i64 {\n    return first()?\n}\n\n",
                    "pub fn fourth() -> i64 {\n    return half(1)?\n}\n",
                ),
            ),
            ("shapes.otk", "pub fn size( {\n}\n"),
        ],
        concat!(
            "main.otk:20:19: error[E0404] call_cannot_fail: `half` cannot fail: remove the `?`\n",
            "shapes.otk:1:14: error[E0101] unexpected_token: expected a parameter name, found `{`\n",
        ),
    );
}

#[test]
fn a_call_into_a_module_that_is_checked_later_is_checked_like_any_other() {
    let shapes = format!(
        concat!(
            "{}",
            "pub fn half(size: i64) -> i64 {{\n    return size / 2\n}}\n\n",
            "pub fn broken(size: i64) -> i64 {{\n    return \"\"\n}}\n",
        ),
        SIZE_OF
    );
    assert_check_of(
        "marks_on_a_later_module",
        &[
            (
                "main.otk",
                concat!(
                    "import shapes\n\n",
                    "pub fn first() -> i64 {\n    return shapes.size_of(\"a\")\n}\n\n",
                    "pub fn second() -> i64 {\n    return shapes.half(1)?\n}\n\n",
                    "pub fn third(size: i64) -> i64 {\n    return shapes.broken(size)?\n}\n",
                ),
            ),
            ("shapes.otk", &shapes),
        ],
        concat!(
            "main.otk:4:19: error[E0402] error_not_handled: ",
            "`shapes.size_of` can fail with `SizeError`: ",
            "pass the error on with `shapes.size_of(...)?` ",
            "or look at it with `match try shapes.size_of(...)`\n",
            "main.otk:8:26: error[E0404] call_cannot_fail: ",
            "`shapes.half` cannot fail: remove the `?`\n",
            "shapes.otk:18:12: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
        ),
    );
}

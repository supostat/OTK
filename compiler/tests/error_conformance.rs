mod checked_program;
mod conformance_suite;
mod otk0_command;
mod source_directory;

use checked_program::{assert_check, assert_check_of};
use conformance_suite::assert_suite_passes;
use otk0_command::run_in;
use source_directory::directory_with;

const SIZE_OF: &str = concat!(
    "pub enum SizeError {\n    Empty,\n}\n\n",
    "@spec(fails: { SizeError })\n",
    "pub fn size_of(text: Str) -> i64 {\n",
    "    if text.len() == 0 {\n        fail SizeError.Empty\n    }\n",
    "    return text.len()\n}\n\n",
);

const COLOR_AND_ORDER: &str = concat!(
    "pub enum Color {\n    Red,\n}\n\n",
    "pub enum Order {\n    First,\n}\n\n",
);

const FAILING_ORDER: &str = concat!(
    "@spec(fails: { Order })\n",
    "fn order(flag: bool) -> i64 {\n",
    "    if flag {\n        fail Order.First\n    }\n",
    "    return 1\n}\n\n",
);

#[track_caller]
fn assert_single_error(name: &str, case: &str, text: &str, expected: &str) {
    let directory = directory_with(name, &[("main.otk", text)]);
    let output = run_in(&directory, &["check", "main.otk"]);
    let diagnostics = String::from_utf8_lossy(&output.stderr);
    let mut lines = Vec::from_iter(diagnostics.lines());
    lines.retain(|line| !line.starts_with("  fix: "));
    assert_eq!(lines.len(), 1, "{case}: {diagnostics}");
    assert!(
        lines[0].starts_with(&format!("main.otk:{expected}")),
        "{case}: {diagnostics}"
    );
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
            "@spec(needs: { fs })\n",
            "pub fn read(path: Str) -> Str {\n    return fs.read_text(path)\n}\n\n",
            "@spec(fails: { FsError, SizeError })\n",
            "pub fn size(self: Place) -> i64 {\n",
            "    if self.path.len() == 0 {\n        fail SizeError.Empty\n    }\n",
            "    if self.path.len() > 99 {\n        fail FsError.Other(\"long\")\n    }\n",
            "    return self.path.len()\n}\n\n",
            "@spec(requires: { place.size() > 0 })\n",
            "pub fn sizes(place: Place) -> Vec<i64> {\n",
            "    return [place.size(), [place][0].size()]\n}\n",
        ),
        concat!(
            "main.otk:14:15: error[E0402] error_not_handled: `fs.read_text` can fail with `FsError`: ",
            "pass the error on with `fs.read_text(...)?` ",
            "or look at it with `match try fs.read_text(...)`\n",
            "main.otk:28:25: error[E0402] error_not_handled: ",
            "`place.size` can fail with `FsError`, `SizeError`, and a condition cannot: ",
            "look at the error with `match try place.size(...)`\n",
            "main.otk:30:19: error[E0402] error_not_handled: ",
            "`place.size` can fail with `FsError`, `SizeError`: ",
            "pass the error on with `place.size(...)?` ",
            "or look at it with `match try place.size(...)`\n",
            "main.otk:30:38: error[E0402] error_not_handled: ",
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
            "  fix: on line 10 replace `half(text.parse_i64()?)?` with `half(text.parse_i64()?)`\n",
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
        assert_single_error("one_error_of_a_mark", value, &text, expected);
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
            "  fix: on line 18 replace `half(size)?` with `half(size)`\n",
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
fn a_needless_mark_beside_another_value_does_not_wait_for_other_functions() {
    assert_check(
        "needless_marks_beside_other_values",
        concat!(
            "pub fn shorten(text: Str) -> i64 {\n    return text\n}\n\n",
            "pub fn next(text: Str, is_long: bool) -> i64 {\n",
            "    let size = if is_long { text.parse_i64()? } else { text.parse_i64() }\n",
            "    return size.unwrap()\n}\n",
        ),
        concat!(
            "main.otk:2:12: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:6:45: error[E0404] call_cannot_fail: ",
            "`text.parse_i64` cannot fail: remove the `?` ",
            "and look at its `Option` with `match`, `is_some()` or `unwrap()`\n",
        ),
    );
}

#[test]
fn a_needless_mark_on_the_value_of_a_variable_does_not_wait_for_other_functions() {
    assert_check(
        "variables_of_needless_marks",
        concat!(
            "pub fn shorten(text: Str) -> i64 {\n    return text\n}\n\n",
            "pub fn next(text: Str) -> i64 {\n",
            "    let size = text.parse_i64()?\n",
            "    return size.wrapping_add(1)\n}\n\n",
            "@spec(fails: { i64 })\n",
            "pub fn refuse(text: Str) {\n",
            "    let size = text.parse_i64()?\n",
            "    fail size\n}\n",
        ),
        concat!(
            "main.otk:2:12: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:6:32: error[E0404] call_cannot_fail: ",
            "`text.parse_i64` cannot fail: remove the `?` ",
            "and look at its `Option` with `match`, `is_some()` or `unwrap()`\n",
            "main.otk:12:32: error[E0404] call_cannot_fail: ",
            "`text.parse_i64` cannot fail: remove the `?` ",
            "and look at its `Option` with `match`, `is_some()` or `unwrap()`\n",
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
            "  fix: on line 20 replace `half(1)?` with `half(1)`\n",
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
            "  fix: on line 8 replace `shapes.half(1)?` with `shapes.half(1)`\n",
            "shapes.otk:18:12: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
        ),
    );
}

#[test]
fn a_function_that_lacks_several_errors_gives_one_diagnostic_at_the_first_place() {
    let text = format!(
        concat!(
            "import std.fs\nimport std.fs.FsError\n\n{}",
            "pub enum TextError {{\n    TooLong(i64),\n}}\n\n",
            "@spec(needs: {{ fs }}, fails: {{ FsError, SizeError }})\n",
            "pub fn size_in(path: Str) -> i64 {{\n    return size_of(fs.read_text(path)?)?\n}}\n\n",
            "@spec(needs: {{ fs }})\n",
            "pub fn total(path: Str) -> i64 {{\n",
            "    let size = size_in(path)? + size_of(path)?\n",
            "    if size > 10 {{\n        fail TextError.TooLong(size)\n    }}\n",
            "    if size > 5 {{\n        fail \"five\"\n    }}\n",
            "    return size\n}}\n\n",
            "@spec(fails: {{ SizeError }})\n",
            "pub fn sizes(text: Str) -> i64 {{\n",
            "    if text.len() > 9 {{\n        fail [text.len()]\n    }}\n",
            "    return size_of(text)?\n}}\n",
        ),
        SIZE_OF
    );
    assert_check(
        "several_missing_errors",
        &text,
        concat!(
            "main.otk:27:29: error[E0401] error_not_declared: ",
            "`total` propagates `FsError` from `size_in` ",
            "but `FsError` is not listed in `fails` of its @spec; ",
            "`fails` also lacks `SizeError`, `Str`, `TextError`\n",
            "  fix: on line 25 replace `@spec(needs: { fs })` with ",
            r"`@spec(\n    needs: { fs },\n    fails: { FsError, SizeError, Str, TextError },\n)`",
            "\n",
            "main.otk:40:9: error[E0401] error_not_declared: ",
            "`sizes` fails with `Vec<i64>` ",
            "but `Vec<i64>` is not listed in `fails` of its @spec\n",
        ),
    );
}

#[test]
fn a_missing_error_is_told_from_a_listed_one_of_the_same_name() {
    let text = format!(
        concat!(
            "import shapes\n\n{}",
            "@spec(fails: {{ SizeError }})\n",
            "pub fn total(text: Str) -> i64 {{\n",
            "    return size_of(text)? + shapes.size_of(text)?\n}}\n",
        ),
        SIZE_OF
    );
    assert_check_of(
        "missing_error_with_the_name_of_another",
        &[("main.otk", &text), ("shapes.otk", SIZE_OF.trim_end())],
        concat!(
            "main.otk:17:49: error[E0401] error_not_declared: ",
            "`total` propagates `shapes.SizeError` from `shapes.size_of` ",
            "but `shapes.SizeError` is not listed in `fails` of its @spec\n",
        ),
    );
}

#[test]
fn a_condition_and_a_test_cannot_fail() {
    let text = format!(
        concat!(
            "{}",
            "type Long = i64 where if self > 0 {{ size_of(\"a\")? > 0 }} else {{ fail 1 }}\n\n",
            "@spec(\n",
            "    requires: {{ size_of(text)? > 0 }},\n",
            "    ensures: {{ if result > 0 {{ true }} else {{ fail SizeError.Empty }} }},\n",
            ")\n",
            "pub fn long(text: Str) -> i64 {{\n    return Long.check(text.len()).unwrap().raw()\n}}\n\n",
            "test \"a size\" {{\n",
            "    if size_of(\"a\")? > 1 {{\n        fail SizeError.Empty\n    }}\n",
            "    fail 1\n}}\n",
        ),
        SIZE_OF
    );
    let propagation = concat!(
        "error[E0401] error_not_declared: a condition cannot fail: ",
        "look at the error of `size_of` with `match try size_of(...)`\n",
    );
    let failure = concat!(
        "error[E0401] error_not_declared: a condition cannot fail: ",
        "give `false` in place of the `fail`\n",
    );
    let in_a_test = concat!(
        "error[E0401] error_not_declared: a test has no `fails`: ",
        "end it with `assert` or `panic` in place of the `fail`\n",
    );
    assert_check(
        "errors_of_conditions_and_tests",
        &text,
        &format!(
            concat!(
                "main.otk:13:49: {0}",
                "main.otk:13:64: {1}",
                "main.otk:16:30: {0}",
                "main.otk:17:46: {1}",
                "main.otk:25:9: {2}",
                "main.otk:27:5: {2}",
            ),
            propagation, failure, in_a_test
        ),
    );
}

#[test]
fn a_missing_error_does_not_wait_for_other_errors() {
    let text = format!(
        concat!(
            "{}",
            "pub fn total(text: Str) -> i64 {{\n",
            "    let size: Str = 1\n",
            "    return size_of(size)?\n}}\n\n",
            "@spec(fails: {{ SizeEror }})\n",
            "pub fn half(text: Str) -> i64 {{\n    return size_of(text)? / 2\n}}\n\n",
            "@spec(fails: {{ Vec }})\n",
            "pub fn double(text: Str) -> i64 {{\n    return size_of(text)? * 2\n}}\n\n",
            "pub fn refuse() {{\n    fail SizeError.Empt\n}}\n",
        ),
        SIZE_OF
    );
    assert_check(
        "missing_errors_beside_other_errors",
        &text,
        concat!(
            "main.otk:14:21: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:15:25: error[E0401] error_not_declared: ",
            "`total` propagates `SizeError` from `size_of` ",
            "but `SizeError` is not listed in `fails` of its @spec\n",
            "  fix: before line 13 insert `@spec(fails: { SizeError })`\n",
            "main.otk:18:16: error[E0206] unknown_type: there is no type `SizeEror`\n",
            "main.otk:23:16: error[E0210] invalid_type_arguments: ",
            "`Vec<T>` takes 1 type argument, not 0\n",
            "main.otk:29:20: error[E0208] unknown_member: ",
            "the type `SizeError` has no variant `Empt`\n",
        ),
    );
}

#[test]
fn a_wrong_mark_says_nothing_about_the_way_of_the_errors() {
    let cases = [
        ("let size = try size_of(text)?", "14:16: error[E0405]"),
        ("let size = size_of(text)??", "14:30: error[E0405]"),
        ("let size = size_of(text)", "14:16: error[E0402]"),
    ];
    for (statement, expected) in cases {
        let text = format!(
            "{SIZE_OF}pub fn total(text: Str) -> bool {{\n    {statement}\n    return size == size\n}}\n"
        );
        assert_single_error("errors_behind_a_wrong_mark", statement, &text, expected);
    }
}

#[test]
fn the_message_about_an_unused_error_says_who_passes_it_on() {
    let text = format!(
        concat!(
            "{}",
            "@spec(fails: {{ SizeError, Str }})\n",
            "pub fn alone(text: Str) -> i64 {{\n",
            "    let outcome = try size_of(text)\n",
            "    if outcome.is_err() {{\n        fail \"empty\"\n    }}\n",
            "    return outcome.unwrap()\n}}\n\n",
            "@spec(fails: {{ SizeError }})\n",
            "pub fn repeated(size: i64) -> i64 {{\n    return repeated(size - 1)?\n}}\n\n",
            "@spec(fails: {{ SizeError, Str }})\n",
            "pub fn first(size: i64) -> i64 {{\n    return second(size)?\n}}\n\n",
            "@spec(fails: {{ SizeError, Str }})\n",
            "pub fn second(size: i64) -> i64 {{\n",
            "    if size == 0 {{\n        fail \"none\"\n    }}\n",
            "    return third(size)?\n}}\n\n",
            "@spec(fails: {{ SizeError, Str }})\n",
            "pub fn third(size: i64) -> i64 {{\n    return first(size - 1)?\n}}\n",
        ),
        SIZE_OF
    );
    assert_check(
        "unused_errors",
        &text,
        concat!(
            "main.otk:13:16: error[E0403] unused_error: ",
            "`alone` never fails with `SizeError`: remove it from `fails`\n",
            "  fix: on line 13 replace `{ SizeError, Str }` with `{ Str }`\n",
            "main.otk:22:16: error[E0403] unused_error: ",
            "`repeated` only passes `SizeError` to itself, and nothing raises it: ",
            "remove it from `fails`\n",
            "  fix: delete line 22 `@spec(fails: { SizeError })`\n",
            "main.otk:27:16: error[E0403] unused_error: ",
            "`first`, `second`, `third` only pass `SizeError` to each other, ",
            "and nothing raises it: remove it from `fails` of each\n",
            "  fix: on line 27 replace `{ SizeError, Str }` with `{ Str }`\n",
        ),
    );
}

#[test]
fn functions_that_call_each_other_without_propagation_are_judged_one_by_one() {
    assert_check(
        "groups_of_propagation",
        concat!(
            "@spec(fails: { Str })\n",
            "pub fn first(size: i64) -> i64 {\n",
            "    if size == 0 {\n        fail \"none\"\n    }\n",
            "    return second(size - 1)?\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn second(size: i64) -> i64 {\n",
            "    return match try first(size) {\n",
            "        Ok(found) => found,\n",
            "        Err(_: Str) => 0,\n",
            "    }\n}\n",
        ),
        concat!(
            "main.otk:9:16: error[E0403] unused_error: ",
            "`second` never fails with `Str`: remove it from `fails`\n",
            "  fix: delete line 9 `@spec(fails: { Str })`\n",
        ),
    );
}

#[test]
fn an_error_written_twice_is_reported_at_each_further_place_that_is_needed() {
    let text = format!(
        concat!(
            "{}",
            "@spec(fails: {{ SizeError, SizeError, Str, Str, SizeError }})\n",
            "pub fn total(text: Str) -> i64 {{\n    return size_of(text)?\n}}\n\n",
            "@spec(fails: {{ SizeError, SizeError }})\n",
            "test \"a size\" {{\n    assert size_of(\"a\")? == 1\n}}\n",
        ),
        SIZE_OF
    );
    assert_check(
        "errors_written_twice",
        &text,
        concat!(
            "main.otk:13:27: error[E0403] unused_error: ",
            "`SizeError` is written twice in `fails`: remove this one\n",
            "  fix: on line 13 replace `{ SizeError, SizeError, Str, Str, SizeError }` with `{ SizeError, Str }`\n",
            "main.otk:13:38: error[E0403] unused_error: ",
            "`total` never fails with `Str`: remove it from `fails`\n",
            "main.otk:13:48: error[E0403] unused_error: ",
            "`SizeError` is written twice in `fails`: remove this one\n",
            "main.otk:18:16: error[E0403] unused_error: ",
            "a test has no `fails`: an error that `?` propagates fails it\n",
            "  fix: delete line 18 `@spec(fails: { SizeError, SizeError })`\n",
        ),
    );
}

#[test]
fn an_unused_error_waits_until_the_called_functions_of_all_modules_are_right() {
    let main = concat!(
        "import middle\nimport shapes\nimport shapes.SizeError\n\n",
        "@spec(fails: { SizeError })\n",
        "pub fn first() -> i64 {\n    return shapes.broken(1)\n}\n\n",
        "@spec(fails: { SizeError, Str })\n",
        "pub fn second() -> i64 {\n    return middle.half(1)?\n}\n\n",
        "@spec(fails: { SizeError })\n",
        "pub fn third() -> i64 {\n    return shapes.double(1)\n}\n",
    );
    let middle = concat!(
        "import shapes\nimport shapes.SizeError\n\n",
        "@spec(fails: { SizeError })\n",
        "pub fn half(size: i64) -> i64 {\n",
        "    if size == 0 {\n        fail SizeError.Empty\n    }\n",
        "    return shapes.broken(size) / 2\n}\n\n",
        "@spec(fails: { SizeError })\n",
        "pub fn unused(size: i64) -> i64 {\n    return shapes.broken(size)\n}\n",
    );
    let shapes = |specification: &str| {
        format!(
            concat!(
                "pub enum SizeError {{\n    Empty,\n}}\n\n",
                "{}pub fn broken(size: i64) -> i64 {{\n",
                "    if size == 0 {{\n        fail SizeError.Empty\n    }}\n",
                "    return size\n}}\n\n",
                "pub fn double(size: i64) -> i64 {{\n    return size * 2\n}}\n",
            ),
            specification
        )
    };
    assert_check_of(
        "unused_errors_above_a_missing_one",
        &[
            ("main.otk", main),
            ("middle.otk", middle),
            ("shapes.otk", &shapes("")),
        ],
        concat!(
            "main.otk:15:16: error[E0403] unused_error: ",
            "`third` never fails with `SizeError`: remove it from `fails`\n",
            "  fix: delete line 15 `@spec(fails: { SizeError })`\n",
            "shapes.otk:7:9: error[E0401] error_not_declared: ",
            "`broken` fails with `SizeError` ",
            "but `SizeError` is not listed in `fails` of its @spec\n",
            "  fix: before line 5 insert `@spec(fails: { SizeError })`\n",
        ),
    );
}

#[test]
fn unused_errors_do_not_wait_for_each_other_and_wait_for_needless_marks() {
    let text = format!(
        concat!(
            "{}",
            "@spec(fails: {{ SizeError }})\n",
            "pub fn first(size: i64) -> i64 {{\n    return size\n}}\n\n",
            "@spec(fails: {{ SizeError, Str }})\n",
            "pub fn second(size: i64) -> i64 {{\n    return first(size)?\n}}\n\n",
            "@spec(fails: {{ SizeError }})\n",
            "pub fn third(text: Str) -> i64 {{\n    return text.len()?\n}}\n",
        ),
        SIZE_OF
    );
    assert_check(
        "unused_errors_beside_others",
        &text,
        concat!(
            "main.otk:13:16: error[E0403] unused_error: ",
            "`first` never fails with `SizeError`: remove it from `fails`\n",
            "  fix: delete line 13 `@spec(fails: { SizeError })`\n",
            "main.otk:18:27: error[E0403] unused_error: ",
            "`second` never fails with `Str`: remove it from `fails`\n",
            "  fix: on line 18 replace `{ SizeError, Str }` with `{ SizeError }`\n",
            "main.otk:25:22: error[E0404] call_cannot_fail: ",
            "`text.len` cannot fail: remove the `?`\n",
            "  fix: on line 25 replace `text.len()?` with `text.len()`\n",
        ),
    );
}

#[test]
fn an_error_of_an_unknown_type_may_be_any_of_the_listed_ones() {
    let text = format!(
        concat!(
            "{}",
            "pub struct Holder {{\n    cause: SizeEror,\n}}\n\n",
            "@spec(fails: {{ SizeError }})\n",
            "pub fn refuse(holder: Holder) {{\n    fail holder.cause\n}}\n\n",
            "pub fn refuse_again(holder: Holder) {{\n    fail holder.cause\n}}\n\n",
            "pub fn total(holder: Holder) {{\n    refuse_again(holder)?\n}}\n",
        ),
        SIZE_OF
    );
    assert_check(
        "errors_of_unknown_types",
        &text,
        "main.otk:14:12: error[E0206] unknown_type: there is no type `SizeEror`\n",
    );
}

#[test]
fn an_expression_that_never_gives_a_value_hides_no_error() {
    let cases = [
        ("return panic(\"a\").size()", "13:16: error[E0403]"),
        ("fail panic(\"a\").size()", "13:16: error[E0403]"),
        ("fail panic(\"a\")", "13:16: error[E0403]"),
        ("return panic(\"a\").size()?", "15:29: error[E0404]"),
    ];
    for (statement, expected) in cases {
        let text = format!(
            "{SIZE_OF}@spec(fails: {{ SizeError }})\npub fn total() -> i64 {{\n    {statement}\n}}\n"
        );
        assert_single_error("values_that_never_exist", statement, &text, expected);
    }
}

#[test]
fn an_arm_that_is_wrong_on_its_own_does_not_wait_for_its_own_function() {
    let text = format!(
        concat!(
            "{}{}",
            "pub fn user(flag: bool) -> i64 {{\n",
            "    let size: Str = 1\n",
            "    return match try order(flag) {{\n",
            "        Ok(found) => found + size.len(),\n",
            "        Err(_: Order) => 1,\n",
            "        Err(_: Color) => 2,\n",
            "    }}\n}}\n",
        ),
        COLOR_AND_ORDER, FAILING_ORDER
    );
    assert_check(
        "wrong_arm_beside_another_error",
        &text,
        concat!(
            "main.otk:18:21: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:22:16: error[E0209] type_mismatch: ",
            "the call never fails with `Color`: its errors are `Order`\n",
        ),
    );
}

#[test]
fn an_arm_waits_only_for_functions_that_give_the_matched_outcome() {
    let text = format!(
        concat!(
            "{}{}",
            "@spec(fails: {{ Order }})\n",
            "fn wrong_order(flag: bool) -> i64 {{\n",
            "    if flag {{\n        fail Order.First\n    }}\n",
            "    return \"\"\n}}\n\n",
            "@spec(fails: {{ Order }})\n",
            "fn wrong_text(flag: bool) -> Str {{\n",
            "    if flag {{\n        fail Order.First\n    }}\n",
            "    return 1\n}}\n\n",
            "pub fn beside_another_outcome(flag: bool) -> i64 {{\n",
            "    let text = try wrong_text(flag)\n",
            "    let size = match try order(flag) {{\n",
            "        Ok(found) => found,\n",
            "        Err(_: Order) => 1,\n",
            "        Err(_: Color) => 2,\n",
            "    }}\n",
            "    if text.is_ok() {{\n        return 0\n    }}\n",
            "    return size\n}}\n\n",
            "pub fn beside_the_same_outcome(flag: bool) -> i64 {{\n",
            "    let other = try wrong_order(flag)\n",
            "    let size = match try order(flag) {{\n",
            "        Ok(found) => found,\n",
            "        Err(_: Order) => 1,\n",
            "        Err(_: Color) => 2,\n",
            "    }}\n",
            "    if other.is_ok() {{\n        return 0\n    }}\n",
            "    return size\n}}\n\n",
            "@spec(fails: {{ Order }})\n",
            "pub fn beside_a_propagated_call(flag: bool) -> i64 {{\n",
            "    let other = wrong_order(flag)?\n",
            "    return match try order(flag) {{\n",
            "        Ok(found) => found + other,\n",
            "        Err(_: Order) => 1,\n",
            "        Err(_: Color) => 2,\n",
            "    }}\n}}\n",
        ),
        COLOR_AND_ORDER, FAILING_ORDER
    );
    assert_check(
        "arms_beside_calls_of_wrong_functions",
        &text,
        concat!(
            "main.otk:22:12: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:30:12: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:38:16: error[E0209] type_mismatch: ",
            "the call never fails with `Color`: its errors are `Order`\n",
            "main.otk:65:16: error[E0209] type_mismatch: ",
            "the call never fails with `Color`: its errors are `Order`\n",
        ),
    );
}

#[test]
fn an_outcome_with_more_or_fewer_errors_is_another_outcome() {
    let text_with = |specification: &str, called: &str, arms: &str| {
        format!(
            concat!(
                "{}{}",
                "@spec(fails: {{ Order, Str }})\n",
                "fn pair(flag: bool) -> i64 {{\n",
                "    if flag {{\n        fail Order.First\n    }}\n",
                "    fail \"\"\n}}\n\n",
                "@spec(fails: {})\n",
                "fn wrong(flag: bool) -> i64 {{\n",
                "    if flag {{\n        fail Order.First\n    }}\n",
                "    return Str.new()\n}}\n\n",
                "pub fn user(flag: bool) -> i64 {{\n",
                "    let other = try wrong(flag)\n",
                "    if other.is_ok() {{\n        return 0\n    }}\n",
                "    return match try {} {{\n",
                "        Ok(found) => found,\n",
                "        {}\n",
                "        Err(_: Color) => 2,\n",
                "    }}\n}}\n",
            ),
            COLOR_AND_ORDER, FAILING_ORDER, specification, called, arms
        )
    };
    let cases = [
        text_with("{ Order, Str }", "order(flag)", "Err(_: Order) => 1,"),
        text_with(
            "{ Order }",
            "pair(flag)",
            "Err(_: Order) | Err(_: Str) => 1,",
        ),
    ];
    for text in cases {
        let directory = directory_with("outcomes_with_other_errors", &[("main.otk", &text)]);
        let output = run_in(&directory, &["check", "main.otk"]);
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        let lines: Vec<&str> = diagnostics.lines().collect();
        assert_eq!(lines.len(), 2, "{diagnostics}");
        assert!(
            lines[0].starts_with("main.otk:30:12: error[E0209]"),
            "{diagnostics}"
        );
        assert!(
            lines[1].starts_with("main.otk:41:16: error[E0209]"),
            "{diagnostics}"
        );
    }
}

#[test]
fn an_arm_waits_for_another_error_of_the_function_that_calls_itself() {
    let text_with = |last: &str| {
        format!(
            concat!(
                "{}",
                "@spec(fails: {{ Order }})\n",
                "pub fn count(size: i64) -> i64 {{\n",
                "    if size > 9 {{\n        fail Order.First\n    }}\n",
                "    return match try count(size + 1) {{\n",
                "        Ok(found) => found,\n",
                "        Err(_: Order) => 1,\n",
                "        Err(_: Color) => {},\n",
                "    }}\n}}\n",
            ),
            COLOR_AND_ORDER, last
        )
    };
    assert_check(
        "wrong_arm_of_its_own_try",
        &text_with("2"),
        concat!(
            "main.otk:17:16: error[E0209] type_mismatch: ",
            "the call never fails with `Color`: its errors are `Order`\n",
        ),
    );
    assert_check(
        "wrong_arm_of_its_own_try_that_waits",
        &text_with("fail Color.Red"),
        concat!(
            "main.otk:17:26: error[E0401] error_not_declared: ",
            "`count` fails with `Color` but `Color` is not listed in `fails` of its @spec\n",
            "  fix: on line 9 replace `{ Order }` with `{ Color, Order }`\n",
        ),
    );
}

#[test]
fn wrong_arms_do_not_wait_for_each_other() {
    let text = format!(
        concat!(
            "{}{}",
            "@spec(fails: {{ Order }})\n",
            "fn middle(flag: bool) -> i64 {{\n",
            "    if flag {{\n        fail Order.First\n    }}\n",
            "    return match try order(flag) {{\n",
            "        Ok(found) => found,\n",
            "        Err(_: Order) | Err(_: Color) => 1,\n",
            "    }}\n}}\n\n",
            "pub fn user(flag: bool) -> i64 {{\n",
            "    return match try middle(flag) {{\n",
            "        Ok(found) => found,\n",
            "        Err(_: Order) => 1,\n",
            "        _ => 2,\n",
            "    }}\n}}\n",
        ),
        COLOR_AND_ORDER, FAILING_ORDER
    );
    assert_check(
        "wrong_arms_above_each_other",
        &text,
        concat!(
            "main.otk:24:32: error[E0209] type_mismatch: ",
            "the call never fails with `Color`: its errors are `Order`\n",
            "main.otk:32:9: error[E0706] unreachable_code: ",
            "the pattern `_` is never reached: the patterns before it match every value\n",
        ),
    );
}

#[test]
fn a_waiting_arm_says_nothing_about_the_values_of_its_match() {
    let text = format!(
        concat!(
            "{}",
            "@spec(fails: {{ Order }})\n",
            "fn order(flag: bool) -> i64 {{\n",
            "    if flag {{\n        fail Order.First\n    }}\n",
            "    fail Color.Red\n}}\n\n",
            "pub fn without_an_arm(flag: bool) -> i64 {{\n",
            "    return match try order(flag) {{\n",
            "        Ok(found) => found,\n",
            "        Err(_: Color) => 2,\n",
            "    }}\n}}\n\n",
            "pub fn as_a_statement(flag: bool) -> i64 {{\n",
            "    match try order(flag) {{\n",
            "        Ok(found) => return found,\n",
            "        Err(_: Order) => return 1,\n",
            "        Err(_: Color) => return 2,\n",
            "    }}\n}}\n",
        ),
        COLOR_AND_ORDER
    );
    assert_check(
        "values_beside_a_waiting_arm",
        &text,
        concat!(
            "main.otk:14:5: error[E0401] error_not_declared: ",
            "`order` fails with `Color` but `Color` is not listed in `fails` of its @spec\n",
            "  fix: on line 9 replace `{ Order }` with `{ Color, Order }`\n",
        ),
    );
}

#[test]
fn a_pattern_that_no_further_error_makes_reachable_does_not_wait() {
    let cases = [
        (
            "Err(_: Order) => 1,\n        Err(_: Order) => 2",
            "21:9: error[E0706]",
        ),
        ("_ => 1,\n        _ => 2", "21:9: error[E0706]"),
        ("_ => 1,\n        Err(_: Order) => 2", "21:9: error[E0706]"),
        (
            "Err(_: Order) => 1,\n        Ok(_) => 2",
            "21:9: error[E0706]",
        ),
    ];
    for (arms, expected) in cases {
        let text = format!(
            concat!(
                "{}",
                "@spec(fails: {{ Order }})\n",
                "fn order(flag: bool) -> i64 {{\n",
                "    if flag {{\n        fail Order.First\n    }}\n",
                "    return \"\"\n}}\n\n",
                "pub fn user(flag: bool) -> i64 {{\n",
                "    return match try order(flag) {{\n",
                "        Ok(found) => found,\n",
                "        {},\n",
                "    }}\n}}\n",
            ),
            COLOR_AND_ORDER, arms
        );
        let directory = directory_with("patterns_that_do_not_wait", &[("main.otk", &text)]);
        let output = run_in(&directory, &["check", "main.otk"]);
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        let lines: Vec<&str> = diagnostics.lines().collect();
        assert_eq!(lines.len(), 2, "{arms}: {diagnostics}");
        assert!(
            lines[0].starts_with("main.otk:14:12: error[E0209]"),
            "{arms}: {diagnostics}"
        );
        assert!(
            lines[1].starts_with(&format!("main.otk:{expected}")),
            "{arms}: {diagnostics}"
        );
    }
}

#[test]
fn a_needless_mark_beside_a_wrong_arm_waits() {
    let text = format!(
        concat!(
            "{}{}",
            "pub fn user(flag: bool) -> i64 {{\n",
            "    let size = \"a\".len()?\n",
            "    return match try order(flag) {{\n",
            "        Ok(found) => found + size,\n",
            "        Err(_: Order) => 1,\n",
            "        Err(_: Color) => 2,\n",
            "    }}\n}}\n",
        ),
        COLOR_AND_ORDER, FAILING_ORDER
    );
    assert_single_error(
        "needless_mark_beside_a_wrong_arm",
        "one cause",
        &text,
        "22:16: error[E0209]",
    );
}

#[test]
fn a_function_is_not_asked_for_an_error_that_its_group_only_passes_around() {
    assert_check(
        "errors_that_groups_pass_around",
        concat!(
            "pub fn first(size: i64) -> i64 {\n    return second(size - 1)?\n}\n\n",
            "@spec(fails: { Str, i64 })\n",
            "pub fn second(size: i64) -> i64 {\n    return third(size - 1)?\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn third(size: i64) -> i64 {\n",
            "    return if size == 0 { 0 } else { first(size - 1) }\n}\n",
        ),
        concat!(
            "main.otk:5:16: error[E0403] unused_error: ",
            "`second`, `third` only pass `Str` to each other, ",
            "and nothing raises it: remove it from `fails` of each\n",
            "  fix: on line 5 replace `{ Str, i64 }` with `{ i64 }`\n",
            "main.otk:5:21: error[E0403] unused_error: ",
            "`second` never fails with `i64`: remove it from `fails`\n",
        ),
    );
}

#[test]
fn a_function_is_asked_for_an_error_that_its_group_raises_or_that_comes_from_outside() {
    assert_check(
        "errors_that_groups_raise",
        concat!(
            "pub fn first(size: i64) -> i64 {\n    return second(size - 1)?\n}\n\n",
            "@spec(fails: { Str, i64 })\n",
            "pub fn second(size: i64) -> i64 {\n",
            "    if size == 0 {\n        fail \"none\"\n    }\n",
            "    return first(size - 1)\n}\n\n",
            "pub fn outside(size: i64) -> i64 {\n    return second(size)?\n}\n",
        ),
        concat!(
            "main.otk:2:28: error[E0401] error_not_declared: ",
            "`first` propagates `Str` from `second` ",
            "but `Str` is not listed in `fails` of its @spec\n",
            "  fix: before line 1 insert `@spec(fails: { Str })`\n",
            "main.otk:14:24: error[E0401] error_not_declared: ",
            "`outside` propagates `Str` from `second` ",
            "but `Str` is not listed in `fails` of its @spec\n",
            "  fix: before line 13 insert `@spec(fails: { Str })`\n",
        ),
    );
}

#[test]
fn a_group_of_errors_ends_at_a_try() {
    assert_check(
        "groups_that_a_try_ends",
        concat!(
            "@spec(fails: { Str })\n",
            "pub fn first(size: i64) -> i64 {\n",
            "    if size == 0 {\n        fail \"none\"\n    }\n",
            "    return second(size - 1)?\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn second(size: i64) -> i64 {\n",
            "    return match try first(size) {\n",
            "        Ok(found) => found,\n",
            "        Err(_: Str) => 0,\n",
            "    }\n}\n",
        ),
        concat!(
            "main.otk:9:16: error[E0403] unused_error: ",
            "`second` never fails with `Str`: remove it from `fails`\n",
            "  fix: delete line 9 `@spec(fails: { Str })`\n",
        ),
    );
}

#[test]
fn an_unused_error_is_named_only_at_the_function_that_lists_it() {
    assert_check(
        "unused_error_beside_a_raised_one",
        concat!(
            "pub enum SizeError {\n    Empty,\n}\n\n",
            "@spec(fails: { SizeError, Str })\n",
            "pub fn size_of(text: Str) -> i64 {\n    if text.len() == 0 {\n",
            "        fail SizeError.Empty\n    }\n    return text.len()\n}\n\n",
            "pub fn bare(text: Str) -> i64 {\n    return size_of(text)\n}\n\n",
            "pub fn passed_on(text: Str) -> i64 {\n    return size_of(text)?\n}\n\n",
            "pub fn matched(text: Str) -> i64 {\n    return match try size_of(text) {\n",
            "        Ok(size) => size,\n    }\n}\n\n",
            "pub fn without_ok(text: Str) -> i64 {\n",
            "    return match try size_of(text) {\n        Err(_: SizeError) => 0,\n",
            "    }\n}\n\n",
            "@spec(requires: { size_of(text) > 0, size_of(text)? > 0 })\n",
            "pub fn in_conditions(text: Str) -> i64 {\n    return text.len()\n}\n",
        ),
        concat!(
            "main.otk:5:27: error[E0403] unused_error: ",
            "`size_of` never fails with `Str`: remove it from `fails`\n",
            "  fix: on line 5 replace `{ SizeError, Str }` with `{ SizeError }`\n",
            "main.otk:14:12: error[E0402] error_not_handled: ",
            "`size_of` can fail with `SizeError`: pass the error on with `size_of(...)?` ",
            "or look at it with `match try size_of(...)`\n",
            "main.otk:18:25: error[E0401] error_not_declared: ",
            "`passed_on` propagates `SizeError` from `size_of` but `SizeError` is not ",
            "listed in `fails` of its @spec\n",
            "  fix: before line 17 insert `@spec(fails: { SizeError })`\n",
            "main.otk:22:12: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `Err(_: SizeError)`\n",
            "main.otk:28:12: error[E0218] non_exhaustive_match: this `match` has no arm for `Ok`\n",
            "main.otk:33:19: error[E0402] error_not_handled: ",
            "`size_of` can fail with `SizeError`, and a condition cannot: look at the ",
            "error with `match try size_of(...)`\n",
            "main.otk:33:51: error[E0401] error_not_declared: ",
            "a condition cannot fail: look at the error of `size_of` with `match try ",
            "size_of(...)`\n",
        ),
    );
}

#[test]
fn an_unused_error_says_nothing_about_a_condition_that_calls_its_function() {
    assert_check(
        "unused_error_in_conditions",
        concat!(
            "@spec(fails: { Str })\n",
            "pub fn double(size: i64) -> i64 {\n    return size * 2\n}\n\n",
            "@spec(requires: { double(size) > 0, double(size)? > 0 })\n",
            "pub fn in_conditions(size: i64) -> i64 {\n    return size\n}\n",
        ),
        concat!(
            "main.otk:1:16: error[E0403] unused_error: ",
            "`double` never fails with `Str`: remove it from `fails`\n",
            "  fix: delete line 1 `@spec(fails: { Str })`\n",
        ),
    );
}

#[test]
fn a_function_between_that_lacks_an_error_does_not_hide_it_from_its_callers() {
    assert_check(
        "error_raised_deeper",
        concat!(
            "@spec(fails: { Str })\n",
            "pub fn deepest(size: i64) -> i64 {\n    if size == 0 {\n",
            "        fail \"none\"\n    }\n    return size\n}\n\n",
            "pub fn between(size: i64) -> i64 {\n    return deepest(size)?\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn above(size: i64) -> i64 {\n    return between(size)\n}\n\n",
            "pub fn top(size: i64) -> i64 {\n    return above(size)\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn bare(size: i64) -> i64 {\n    return deepest(size)\n}\n\n",
            "pub fn over_the_bare_call(size: i64) -> i64 {\n    return bare(size)?\n}\n",
        ),
        concat!(
            "main.otk:10:25: error[E0401] error_not_declared: ",
            "`between` propagates `Str` from `deepest` but `Str` is not listed in ",
            "`fails` of its @spec\n",
            "  fix: before line 9 insert `@spec(fails: { Str })`\n",
            "main.otk:19:12: error[E0402] error_not_handled: ",
            "`above` can fail with `Str`: pass the error on with `above(...)?` or look ",
            "at it with `match try above(...)`\n",
            "main.otk:24:12: error[E0402] error_not_handled: ",
            "`deepest` can fail with `Str`: pass the error on with `deepest(...)?` or ",
            "look at it with `match try deepest(...)`\n",
            "main.otk:28:22: error[E0401] error_not_declared: ",
            "`over_the_bare_call` propagates `Str` from `bare` but `Str` is not listed ",
            "in `fails` of its @spec\n",
            "  fix: before line 27 insert `@spec(fails: { Str })`\n",
        ),
    );
}

#[test]
fn the_errors_of_a_function_with_something_unknown_are_taken_as_listed() {
    assert_check(
        "errors_of_wrong_functions",
        concat!(
            "pub struct Holder {\n    cause: SizeEror,\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn broken() -> i64 {\n    return \"one\"\n}\n\n",
            "pub fn over_a_wrong_function() -> i64 {\n    return broken()\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn middle() -> i64 {\n    return broken()?\n}\n\n",
            "pub fn over_a_middle_function() -> i64 {\n    return match try middle() {\n",
            "        Ok(size) => size,\n    }\n}\n\n",
            "@spec(fails: { SizeEror, Str })\n",
            "pub fn with_an_unknown_error(size: i64) -> i64 {\n    return size\n}\n\n",
            "pub fn over_an_unknown_error() -> i64 {\n",
            "    return with_an_unknown_error(1)\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn with_an_unknown_call(holder: Holder) -> i64 {\n",
            "    return holder.cause.size()\n}\n\n",
            "pub fn over_an_unknown_call(holder: Holder) -> i64 {\n",
            "    return with_an_unknown_call(holder)\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn with_an_unknown_fail(holder: Holder) -> i64 {\n",
            "    fail holder.cause\n}\n\n",
            "pub fn over_an_unknown_fail(holder: Holder) -> i64 {\n",
            "    return with_an_unknown_fail(holder)\n}\n",
        ),
        concat!(
            "main.otk:2:12: error[E0206] unknown_type: there is no type `SizeEror`\n",
            "main.otk:7:12: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:11:12: error[E0402] error_not_handled: ",
            "`broken` can fail with `Str`: pass the error on with `broken(...)?` or look ",
            "at it with `match try broken(...)`\n",
            "main.otk:20:12: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `Err(_: Str)`\n",
            "main.otk:25:16: error[E0206] unknown_type: there is no type `SizeEror`\n",
            "main.otk:31:12: error[E0402] error_not_handled: ",
            "`with_an_unknown_error` can fail: pass the error on with ",
            "`with_an_unknown_error(...)?` or look at it with `match try ",
            "with_an_unknown_error(...)`\n",
            "main.otk:40:12: error[E0402] error_not_handled: ",
            "`with_an_unknown_call` can fail with `Str`: pass the error on with ",
            "`with_an_unknown_call(...)?` or look at it with `match try ",
            "with_an_unknown_call(...)`\n",
            "main.otk:49:12: error[E0402] error_not_handled: ",
            "`with_an_unknown_fail` can fail with `Str`: pass the error on with ",
            "`with_an_unknown_fail(...)?` or look at it with `match try ",
            "with_an_unknown_fail(...)`\n",
        ),
    );
}

#[test]
fn the_names_of_a_function_with_a_needless_mark_are_taken_as_listed() {
    assert_check(
        "names_of_a_function_with_a_needless_mark",
        concat!(
            "@spec(fails: { Str })\n",
            "pub fn first_size(mut texts: Vec<Str>) -> i64 {\n",
            "    let first = texts.pop()?\n    return first.len()\n}\n\n",
            "@spec(needs: { time })\n",
            "pub fn second_size(mut texts: Vec<Str>) -> i64 {\n",
            "    let second = texts.pop()?\n    return second.len()\n}\n\n",
            "pub fn total(mut texts: Vec<Str>) -> i64 {\n",
            "    return first_size(texts) + second_size(texts)\n}\n",
        ),
        concat!(
            "main.otk:3:28: error[E0404] call_cannot_fail: ",
            "`texts.pop` cannot fail: remove the `?` and look at its `Option` with ",
            "`match`, `is_some()` or `unwrap()`\n",
            "main.otk:9:29: error[E0404] call_cannot_fail: ",
            "`texts.pop` cannot fail: remove the `?` and look at its `Option` with ",
            "`match`, `is_some()` or `unwrap()`\n",
            "main.otk:14:12: error[E0402] error_not_handled: ",
            "`first_size` can fail with `Str`: pass the error on with `first_size(...)?` ",
            "or look at it with `match try first_size(...)`\n",
            "main.otk:14:32: error[E0301] effect_not_declared: ",
            "`total` calls `second_size` but `time` is not listed in `needs` of its @spec\n",
            "  fix: before line 13 insert `@spec(needs: { time })`\n",
        ),
    );
}

#[test]
fn a_missing_arm_is_silent_when_one_call_of_the_outcome_has_the_unused_error() {
    assert_check(
        "calls_with_one_outcome_type",
        concat!(
            "pub enum SizeError {\n    Empty,\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn double(size: i64) -> i64 {\n    return size * 2\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn half(size: i64) -> i64 {\n    if size == 1 {\n        fail \"one\"\n",
            "    }\n    return size / 2\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn is_even(size: i64) -> bool {\n    return size % 2 == 0\n}\n\n",
            "pub fn beside_the_same_outcome(size: i64) -> i64 {\n",
            "    let first = try double(size)\n    if first.is_err() {\n",
            "        return 0\n    }\n    return match try half(size) {\n",
            "        Ok(found) => found,\n    }\n}\n\n",
            "pub fn beside_another_outcome(size: i64) -> i64 {\n",
            "    let first = try is_even(size)\n    if first.is_err() {\n",
            "        return 0\n    }\n    return match try half(size) {\n",
            "        Ok(found) => found,\n    }\n}\n\n",
            "pub fn beside_a_bare_call(size: i64) -> i64 {\n",
            "    let first = double(size)\n    return match try half(size) {\n",
            "        Ok(found) => found + first,\n    }\n}\n",
        ),
        concat!(
            "main.otk:5:16: error[E0403] unused_error: ",
            "`double` never fails with `Str`: remove it from `fails`\n",
            "  fix: delete line 5 `@spec(fails: { Str })`\n",
            "main.otk:18:16: error[E0403] unused_error: ",
            "`is_even` never fails with `Str`: remove it from `fails`\n",
            "  fix: delete line 18 `@spec(fails: { Str })`\n",
            "main.otk:38:12: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `Err(_: Str)`\n",
            "main.otk:45:12: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `Err(_: Str)`\n",
        ),
    );
}

#[test]
fn an_unused_error_that_waits_says_nothing_about_the_callers() {
    assert_check(
        "unused_error_that_waits",
        concat!(
            "pub enum SizeError {\n    Empty,\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn half(size: i64) -> i64 {\n    if size == 1 {\n        fail \"one\"\n",
            "    }\n    return size / 2\n}\n\n",
            "@spec(fails: { SizeError })\n",
            "pub fn middle(size: i64) -> i64 {\n    return match try half(size) {\n",
            "        Ok(found) => found,\n    }\n}\n\n",
            "pub fn bare(size: i64) -> i64 {\n    return middle(size)\n}\n\n",
            "pub fn with_a_wrong_arm(size: i64) -> i64 {\n",
            "    return match try middle(size) {\n        Ok(found) => found,\n",
            "        Err(_: SizeError) => 0,\n        Err(_: Str) => 1,\n    }\n}\n",
        ),
        concat!(
            "main.otk:15:12: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `Err(_: Str)`\n",
        ),
    );
}

#[test]
fn a_call_in_a_condition_says_nothing_about_its_unused_effect() {
    assert_check(
        "unused_effect_beside_a_raised_error",
        concat!(
            "@spec(\n    needs: { fs },\n    fails: { Str },\n",
            ")\n",
            "pub fn load(path: Str) -> i64 {\n    if path.len() == 0 {\n",
            "        fail \"empty\"\n    }\n    return path.len()\n}\n\n",
            "@spec(requires: { load(path) > 0, load(path)? > 0 })\n",
            "pub fn first(path: Str) -> i64 {\n    return path.len()\n}\n",
        ),
        concat!(
            "main.otk:2:14: error[E0303] unused_effect: ",
            "`load` never uses `fs`: remove it from `needs`\n",
            "  fix: delete line 2 `    needs: { fs },`\n",
            "main.otk:12:19: error[E0402] error_not_handled: ",
            "`load` can fail with `Str`, and a condition cannot: look at the error with ",
            "`match try load(...)`\n",
            "main.otk:12:45: error[E0401] error_not_declared: ",
            "a condition cannot fail: look at the error of `load` with `match try load(...)`\n",
        ),
    );
}

#[test]
fn errors_of_tries_and_conditions_do_not_reach_the_callers() {
    assert_check(
        "errors_that_stay_inside",
        concat!(
            "import std.fs\nimport std.fs.FsError\n\npub enum SizeError {\n    Empty,\n",
            "}\n\n",
            "@spec(\n    needs: { fs },\n    fails: { FsError, SizeError, Str },\n",
            "    requires: {\n        fs.read_text(path)? == \"\",\n",
            "        if path == \"\" { fail \"a\" } else { true },\n",
            "        size_of(path)? > 0,\n    },\n",
            ")\n",
            "pub fn tried(path: Str) -> i64 {\n    let text = try fs.read_text(path)\n",
            "    let size = try size_of(path)\n    if text.is_ok() && size.is_ok() {\n",
            "        return 1\n    }\n    return 0\n}\n\n",
            "@spec(fails: { SizeError })\n",
            "fn size_of(path: Str) -> i64 {\n    if path.len() == 0 {\n",
            "        fail SizeError.Empty\n    }\n    return path.len()\n}\n\n",
            "@spec(needs: { fs })\n",
            "pub fn bare(path: Str) -> i64 {\n    return tried(path)\n}\n\n",
            "@spec(needs: { fs }, fails: { FsError })\n",
            "pub fn text_in(path: Str) -> Str {\n    return fs.read_text(path)?\n}\n\n",
            "@spec(needs: { fs })\n",
            "pub fn over_the_library(path: Str) -> Str {\n    return text_in(path)\n}\n",
        ),
        concat!(
            "main.otk:12:12: error[E0304] effect_in_condition: ",
            "`fs.read_text` needs `fs`, and a condition calls only pure functions: move ",
            "this call into a body\n",
            "main.otk:13:25: error[E0401] error_not_declared: ",
            "a condition cannot fail: give `false` in place of the `fail`\n",
            "main.otk:14:22: error[E0401] error_not_declared: ",
            "a condition cannot fail: look at the error of `size_of` with `match try ",
            "size_of(...)`\n",
            "main.otk:46:12: error[E0402] error_not_handled: ",
            "`text_in` can fail with `FsError`: pass the error on with `text_in(...)?` ",
            "or look at it with `match try text_in(...)`\n",
        ),
    );
}

#[test]
fn the_errors_of_a_group_with_a_wrong_type_are_asked_of_its_callers() {
    assert_check(
        "errors_of_a_wrong_group",
        concat!(
            "@spec(fails: { Str })\n",
            "pub fn first(size: i64) -> i64 {\n",
            "    return if size == 0 { \"none\" } else { second(size - 1)? }\n}\n\n",
            "pub fn second(size: i64) -> i64 {\n    return first(size)?\n}\n\n",
            "pub fn outside(size: i64) -> i64 {\n    return first(size)?\n}\n",
        ),
        concat!(
            "main.otk:3:27: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:11:23: error[E0401] error_not_declared: ",
            "`outside` propagates `Str` from `first` but `Str` is not listed in `fails` ",
            "of its @spec\n",
            "  fix: before line 10 insert `@spec(fails: { Str })`\n",
        ),
    );
}

#[test]
fn the_errors_of_a_function_that_lists_an_unknown_imported_error_are_taken_as_listed() {
    assert_check(
        "unknown_imported_error",
        concat!(
            "import std.fs.FileError\n\n@spec(fails: { FileError, Str })\n",
            "pub fn size_of(text: Str) -> i64 {\n    return text.len()\n}\n\n",
            "pub fn bare(text: Str) -> i64 {\n    return size_of(text)\n}\n\n",
            "pub fn matched(text: Str) -> i64 {\n    return match try size_of(text) {\n",
            "        Ok(size) => size,\n        Err(_: FileError) => 0,\n    }\n}\n",
        ),
        concat!(
            "main.otk:1:15: error[E0202] unknown_imported_type: ",
            "module `std.fs` has no type `FileError`\n",
            "main.otk:9:12: error[E0402] error_not_handled: ",
            "`size_of` can fail: pass the error on with `size_of(...)?` or look at it ",
            "with `match try size_of(...)`\n",
        ),
    );
}

#[test]
fn a_variable_of_a_silent_bare_call_has_the_type_of_the_result() {
    assert_check(
        "variable_of_a_silent_bare_call",
        concat!(
            "pub struct Token {\n    rows: Vec<i64>,\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn merged(token: Token) -> Token {\n    return token\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn total(token: Token) -> i64 {\n    let letter = merged(token)\n",
            "    return letter.rows.len()\n}\n\n",
            "pub fn outside(token: Token) -> i64 {\n    return total(token)\n}\n",
        ),
        concat!(
            "main.otk:5:16: error[E0403] unused_error: ",
            "`merged` never fails with `Str`: remove it from `fails`\n",
            "  fix: delete line 5 `@spec(fails: { Str })`\n",
            "main.otk:10:16: error[E0403] unused_error: ",
            "`total` never fails with `Str`: remove it from `fails`\n",
            "  fix: delete line 10 `@spec(fails: { Str })`\n",
        ),
    );
}

#[test]
fn a_variable_of_a_silent_call_of_the_function_itself_has_the_type_of_the_result() {
    assert_check(
        "variable_of_a_silent_call_of_itself",
        concat!(
            "pub struct Token {\n    rows: Vec<i64>,\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn merged(token: Token, size: i64) -> Token {\n    if size == 0 {\n",
            "        return token\n    }\n",
            "    let letter = merged(token.clone(), size - 1)\n",
            "    debug(letter.rows.len())\n    return token\n}\n",
        ),
        concat!(
            "main.otk:5:16: error[E0403] unused_error: ",
            "`merged` never fails with `Str`: remove it from `fails`\n",
            "  fix: delete line 5 `@spec(fails: { Str })`\n",
        ),
    );
}

#[test]
fn a_needed_mark_after_a_silent_bare_call_is_no_error() {
    assert_check(
        "needed_mark_after_a_silent_bare_call",
        concat!(
            "pub struct Token {\n    rows: Vec<i64>,\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn size(self: Token) -> i64 {\n    if self.rows.len() == 0 {\n",
            "        fail \"empty\"\n    }\n    return self.rows.len()\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn same(token: Token) -> Token {\n    return token\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn total(token: Token) -> i64 {\n    let letter = same(token)\n",
            "    return letter.size()?\n}\n",
        ),
        concat!(
            "main.otk:13:16: error[E0403] unused_error: ",
            "`same` never fails with `Str`: remove it from `fails`\n",
            "  fix: delete line 13 `@spec(fails: { Str })`\n",
        ),
    );
}

#[test]
fn a_mark_on_a_member_that_a_misused_bare_call_hides_waits() {
    assert_check(
        "mark_after_a_misused_bare_call",
        concat!(
            "pub struct Token {\n    rows: Vec<i64>,\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn size(self: Token) -> i64 {\n    if self.rows.len() == 0 {\n",
            "        fail \"empty\"\n    }\n    return self.rows.len()\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn same(token: Token) -> Token {\n    return token\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn total(token: Token) -> i64 {\n    let letter = same(token)\n",
            "    debug(letter.width())\n    return letter.size()?\n}\n",
        ),
        concat!(
            "main.otk:13:16: error[E0403] unused_error: ",
            "`same` never fails with `Str`: remove it from `fails`\n",
            "  fix: delete line 13 `@spec(fails: { Str })`\n",
        ),
    );
}

#[test]
fn a_needless_mark_does_not_make_a_misused_bare_call_known() {
    assert_check(
        "needless_mark_beside_a_misused_bare_call",
        concat!(
            "pub struct Token {\n    rows: Vec<i64>,\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn size(self: Token) -> i64 {\n    if self.rows.len() == 0 {\n",
            "        fail \"empty\"\n    }\n    return self.rows.len()\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn same(token: Token) -> Token {\n    return token\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn total(token: Token, mut names: Vec<Str>) -> i64 {\n",
            "    let name = names.pop()?\n    let letter = same(token)\n    debug(name)\n",
            "    debug(letter.width())\n    return letter.size()?\n}\n",
        ),
        concat!(
            "main.otk:13:16: error[E0403] unused_error: ",
            "`same` never fails with `Str`: remove it from `fails`\n",
            "  fix: delete line 13 `@spec(fails: { Str })`\n",
        ),
    );
}

#[test]
fn a_misused_bare_call_of_the_function_itself_is_reported() {
    assert_check(
        "misused_bare_call_of_the_function_itself",
        concat!(
            "@spec(fails: { Str })\n",
            "pub fn count_down(size: i64) -> i64 {\n    if size == 0 {\n",
            "        return 0\n    }\n    let rest = count_down(size - 1)\n",
            "    let text: Str = rest\n    return text.len()\n}\n",
        ),
        concat!(
            "main.otk:6:16: error[E0402] error_not_handled: ",
            "`count_down` can fail with `Str`: pass the error on with `count_down(...)?` ",
            "or look at it with `match try count_down(...)`\n",
        ),
    );
}

#[test]
fn a_bare_call_hides_no_effect_of_its_variable_unless_it_is_misused() {
    assert_check(
        "effects_after_bare_calls",
        concat!(
            "import std.io\n\npub struct Token {\n    rows: Vec<i64>,\n}\n\n",
            "@spec(needs: { io })\n",
            "pub fn show(self: Token) -> i64 {\n    io.print(\"token\")\n",
            "    return self.rows.len()\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn same(token: Token) -> Token {\n    if token.rows.len() == 0 {\n",
            "        fail \"empty\"\n    }\n    return token\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn total(token: Token) -> i64 {\n    let letter = same(token)\n",
            "    return letter.show()\n}\n\n",
            "pub fn is_right(token: Token) -> bool {\n    let letter = same(token)\n",
            "    return letter.is_ok()\n}\n",
        ),
        concat!(
            "main.otk:23:18: error[E0402] error_not_handled: ",
            "`same` can fail with `Str`: pass the error on with `same(...)?` or look at ",
            "it with `match try same(...)`\n",
            "main.otk:24:19: error[E0301] effect_not_declared: ",
            "`total` calls `letter.show` but `io` is not listed in `needs` of its @spec\n",
            "  fix: on line 21 replace `@spec(fails: { Str })` with `@spec(\\n    needs: ",
            "{ io },\\n    fails: { Str },\\n)`\n",
            "main.otk:28:18: error[E0402] error_not_handled: ",
            "`same` can fail with `Str`: pass the error on with `same(...)?` or look at ",
            "it with `match try same(...)`\n",
        ),
    );
}

#[test]
fn a_silent_bare_call_does_not_make_an_unknown_type_known() {
    assert_check(
        "silent_bare_call_beside_an_unknown_type",
        concat!(
            "pub struct Holder {\n    cause: SizeEror,\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn double(size: i64) -> i64 {\n    return size * 2\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn total(holder: Holder, size: i64) -> i64 {\n",
            "    let doubled = double(size)\n    return holder.cause.size()? + doubled\n",
            "}\n",
        ),
        concat!(
            "main.otk:2:12: error[E0206] unknown_type: there is no type `SizeEror`\n",
            "main.otk:5:16: error[E0403] unused_error: ",
            "`double` never fails with `Str`: remove it from `fails`\n",
            "  fix: delete line 5 `@spec(fails: { Str })`\n",
        ),
    );
}

#[test]
fn a_mark_on_the_variable_of_a_bare_call_is_no_second_error() {
    assert_check(
        "mark_on_the_variable_of_a_bare_call",
        concat!(
            "@spec(fails: { Str })\n",
            "pub fn half(size: i64) -> i64 {\n    if size == 1 {\n        fail \"one\"\n",
            "    }\n    return size / 2\n}\n\n",
            "@spec(fails: { Str })\n",
            "pub fn marked_later(size: i64) -> i64 {\n    let found = half(size)\n",
            "    return found?\n}\n\n",
            "pub fn tried_later(size: i64) -> i64 {\n    let found = half(size)\n",
            "    return match try found {\n        Ok(right) => right,\n",
            "        Err(_: Str) => 0,\n    }\n}\n",
        ),
        concat!(
            "main.otk:11:17: error[E0402] error_not_handled: ",
            "`half` can fail with `Str`: pass the error on with `half(...)?` or look at ",
            "it with `match try half(...)`\n",
            "main.otk:16:17: error[E0402] error_not_handled: ",
            "`half` can fail with `Str`: pass the error on with `half(...)?` or look at ",
            "it with `match try half(...)`\n",
        ),
    );
}

#[test]
fn the_names_of_a_function_with_a_needless_try_are_taken_as_listed() {
    assert_check(
        "names_of_a_function_with_a_needless_try",
        concat!(
            "pub struct Token {\n    size: i64,\n}\n\n",
            "fn made(size: i64) -> Token {\n    return Token { size: size }\n}\n\n",
            "@spec(needs: { time }, fails: { Str })\n",
            "pub fn size_of(size: i64) -> i64 {\n    let first = try made(size)\n",
            "    let second = first.size\n    return second.wrapping_add(1)\n}\n\n",
            "pub fn total() -> i64 {\n    return size_of(1)\n}\n",
        ),
        concat!(
            "main.otk:11:17: error[E0404] call_cannot_fail: `made` cannot fail: remove the `try`\n",
            "main.otk:17:12: error[E0301] effect_not_declared: ",
            "`total` calls `size_of` but `time` is not listed in `needs` of its @spec\n",
            "  fix: before line 16 insert `@spec(needs: { time })`\n",
            "main.otk:17:12: error[E0402] error_not_handled: ",
            "`size_of` can fail with `Str`: pass the error on with `size_of(...)?` or ",
            "look at it with `match try size_of(...)`\n",
        ),
    );
}

#[test]
fn an_unknown_answer_does_not_hide_a_needless_mark() {
    assert_check(
        "needless_marks_in_comparisons",
        concat!(
            "fn size_of(name: Str) -> i64 {\n    return name.len()\n}\n\n",
            "pub fn first(mut names: Vec<Str>, name: Str) -> bool {\n",
            "    let is_same = names.pop()? == name\n    return !is_same\n}\n\n",
            "pub fn second(mut names: Vec<Str>, name: Str) -> i64 {\n",
            "    let is_same = name == names.pop()?\n    return is_same.size()\n}\n\n",
            "pub fn third(name: Str) -> bool {\n    let size = try size_of(name)\n",
            "    let is_one = 1 == size\n    return is_one && size > 1\n}\n\n",
            "pub fn fourth(name: Str) -> i64 {\n    let size = try size_of(name)\n",
            "    let is_one = !(size == 1)\n    return is_one.size()\n}\n",
        ),
        concat!(
            "main.otk:6:30: error[E0404] call_cannot_fail: ",
            "`names.pop` cannot fail: remove the `?` and look at its `Option` with ",
            "`match`, `is_some()` or `unwrap()`\n",
            "main.otk:12:20: error[E0208] unknown_member: the type `bool` has no method `size`\n",
            "main.otk:16:16: error[E0404] call_cannot_fail: ",
            "`size_of` cannot fail: remove the `try`\n",
            "main.otk:22:16: error[E0404] call_cannot_fail: ",
            "`size_of` cannot fail: remove the `try`\n",
        ),
    );
}

#[test]
fn a_waiting_missing_arm_may_give_the_type_too() {
    assert_check(
        "waiting_arms_that_give_the_type",
        concat!(
            "@spec(fails: { Str })\n",
            "fn size_of(name: Str) -> i64 {\n    return name.len()\n}\n\n",
            "@spec(fails: { Str })\n",
            "fn half_of(size: i64) -> i64 {\n    if size == 1 {\n        fail \"one\"\n",
            "    }\n    return size / 2\n}\n\n",
            "pub fn first(name: Str) {\n    let first = match try size_of(name) {\n",
            "        Ok(_) => [],\n    }\n    debug(first)\n}\n\n",
            "pub fn second(size: i64) {\n    let second = match try half_of(size) {\n",
            "        Ok(_) => None,\n    }\n    debug(second)\n}\n",
        ),
        concat!(
            "main.otk:1:16: error[E0403] unused_error: ",
            "`size_of` never fails with `Str`: remove it from `fails`\n",
            "  fix: delete line 1 `@spec(fails: { Str })`\n",
            "main.otk:22:18: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `Err(_: Str)`\n",
        ),
    );
}

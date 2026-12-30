mod applied_fixes;
mod otk0_command;
mod source_directory;

use std::fs;
use std::path::Path;

use applied_fixes::with_fixes_applied;
use otk0::diagnostic::Diagnostic;
use otk0::fix::Fix;
use otk0::modules::module_check::check_modules;
use otk0::modules::module_loader::load_modules;
use otk0_command::{assert_output, run_in};
use source_directory::directory_with;

const MAIN: &str = "main.otk";

const SIZE_OF: &str = "pub fn size_of(text: Str) -> i64 {\n    return text.len()\n}\n";

const IS_PRESENT: &str = "pub fn is_present(path: Str) -> bool {\n    return fs.exists(path)\n}\n";

const CHECKED: &str = "\
pub fn checked(text: Str) -> Str {
    if text.len() == 0 {
        fail \"empty\"
    }
    return text
}
";

fn delete(line: usize, delete: &str) -> Fix {
    Fix::Delete {
        line,
        delete: String::from(delete),
    }
}

fn replace(line: usize, replace: &str, with: &str) -> Fix {
    Fix::Replace {
        line,
        replace: String::from(replace),
        with: String::from(with),
    }
}

fn diagnostics_of(file: &Path) -> Vec<Diagnostic> {
    check_modules(&load_modules(file, None).expect("the file is readable"))
}

#[track_caller]
fn assert_found(file: &Path, expected: &[(&str, Option<Fix>)]) {
    let mut found = Vec::new();
    for diagnostic in diagnostics_of(file) {
        found.push((diagnostic.code.code(), diagnostic.fix));
    }
    assert_eq!(found, expected, "{}", file.display());
}

#[track_caller]
fn assert_fix_of_case(case: &str, code: &str, fix: Option<Fix>) {
    let suite = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/compile-fail");
    assert_found(&suite.join(case), &[(code, fix)]);
}

#[track_caller]
fn assert_only(name: &str, text: &str, code: &str, fix: Option<Fix>) {
    let directory = directory_with(name, &[(MAIN, text)]);
    assert_found(&directory.join(MAIN), &[(code, fix)]);
}

#[track_caller]
fn assert_repaired(name: &str, text: &str, rounds: &[&[(&str, Option<Fix>)]], repaired: &str) {
    let directory = directory_with(name, &[(MAIN, text)]);
    let file = directory.join(MAIN);
    for expected in rounds {
        assert_found(&file, expected);
        let mut fixes = Vec::new();
        for (_, fix) in *expected {
            fixes.extend(fix.clone());
        }
        let text = fs::read_to_string(&file).expect("the file is readable");
        fs::write(&file, with_fixes_applied(&text, &fixes)).expect("the file is writable");
        assert_output(&run_in(&directory, &["fmt", MAIN]), 0, "", "");
    }
    assert_output(&run_in(&directory, &["check", MAIN]), 0, "", "");
    let text = fs::read_to_string(&file).expect("the file is readable");
    assert_eq!(text, repaired);
}

#[test]
#[should_panic(expected = "import std.fs")]
fn a_line_that_has_changed_is_not_deleted() {
    with_fixes_applied("import std.io\n", &[delete(1, "import std.fs")]);
}

#[test]
fn an_unused_effect_leaves_needs() {
    assert_fix_of_case(
        "effects/unused_effect_beside_a_used_one.otk",
        "E0303",
        Some(replace(3, "{ fs, io }", "{ io }")),
    );
    assert_fix_of_case(
        "effects/effect_of_the_network.otk",
        "E0303",
        Some(replace(3, "{ io, net }", "{ io }")),
    );
    assert_fix_of_case(
        "effects/effect_written_twice.otk",
        "E0303",
        Some(replace(3, "{ io, io }", "{ io }")),
    );
    assert_fix_of_case(
        "effects/unused_effect_beside_another_key.otk",
        "E0303",
        Some(delete(2, "    needs: { time }, // expect-error: E0303")),
    );
    assert_fix_of_case(
        "effects/effect_that_nothing_uses.otk",
        "E0303",
        Some(delete(1, "@spec(needs: { io }) // expect-error: E0303")),
    );
    assert_fix_of_case(
        "effects/effect_that_a_test_does_not_use.otk",
        "E0303",
        Some(delete(1, "@spec(needs: { fs }) // expect-error: E0303")),
    );
}

#[test]
fn an_unused_error_leaves_fails() {
    assert_fix_of_case(
        "errors/unused_error_beside_a_raised_one.otk",
        "E0403",
        Some(replace(5, "{ SizeError, Str }", "{ SizeError }")),
    );
    assert_fix_of_case(
        "errors/error_written_twice.otk",
        "E0403",
        Some(replace(5, "{ SizeError, SizeError }", "{ SizeError }")),
    );
    assert_fix_of_case(
        "errors/error_that_try_handles.otk",
        "E0403",
        Some(delete(6, "    fails: { FsError }, // expect-error: E0403")),
    );
    assert_fix_of_case(
        "errors/error_that_nothing_raises.otk",
        "E0403",
        Some(delete(
            5,
            "@spec(fails: { SizeError }) // expect-error: E0403",
        )),
    );
    assert_fix_of_case(
        "errors/errors_of_a_test.otk",
        "E0403",
        Some(delete(
            13,
            "@spec(fails: { SizeError }) // expect-error: E0403",
        )),
    );
}

#[test]
fn a_needless_question_mark_goes() {
    assert_fix_of_case(
        "errors/propagation_from_a_call_without_errors.otk",
        "E0404",
        Some(replace(6, "double(size)?", "double(size)")),
    );
    assert_fix_of_case(
        "errors/propagation_from_a_variant.otk",
        "E0404",
        Some(replace(6, "Shape.Circle(size)?", "Shape.Circle(size)")),
    );
}

#[test]
fn an_unused_import_loses_its_line() {
    assert_fix_of_case(
        "names/unused_import.otk",
        "E0703",
        Some(delete(1, "import std.fs // expect-error: E0703")),
    );
    assert_fix_of_case(
        "names/unused_import_of_a_type.otk",
        "E0703",
        Some(delete(2, "import std.fs.FsError // expect-error: E0703")),
    );
}

#[test]
fn a_mark_whose_match_or_option_stays_has_no_fix() {
    for case in [
        "errors/try_of_a_call_without_errors.otk",
        "errors/try_of_a_call_without_errors_with_an_arm_for_an_error.otk",
        "errors/variable_of_a_needless_try.otk",
        "errors/propagation_from_a_call_that_gives_an_option.otk",
        "errors/variable_of_a_propagated_option.otk",
        "errors/variable_of_a_propagated_option_as_its_value.otk",
        "errors/variable_of_a_propagated_option_that_fails.otk",
    ] {
        assert_fix_of_case(case, "E0404", None);
    }
}

#[test]
fn an_unused_name_that_has_no_import_line_has_no_fix() {
    for case in [
        "names/unused_function.otk",
        "names/unused_parameter.otk",
        "names/unused_variable.otk",
        "names/unused_pattern_name.otk",
    ] {
        assert_fix_of_case(case, "E0703", None);
    }
}

#[test]
fn the_names_that_stay_are_sorted_and_written_once() {
    let program = |set: &str| {
        format!(
            concat!(
                "import std.fs\nimport std.io\n\n@spec(needs: {})\n",
                "pub fn show(path: Str) {{\n    if fs.exists(path) {{\n        io.print(path)\n    }}\n}}\n",
            ),
            set
        )
    };
    let repaired = program("{ fs, io }");
    assert_repaired(
        "unused_name_among_unsorted_ones",
        &program("{ time, io, fs, }"),
        &[&[("E0303", Some(replace(4, "{ time, io, fs, }", "{ fs, io }")))]],
        &repaired,
    );
    assert_repaired(
        "two_unused_names_of_one_set",
        &program("{ fs, io, rand, time }"),
        &[
            &[
                (
                    "E0303",
                    Some(replace(4, "{ fs, io, rand, time }", "{ fs, io, time }")),
                ),
                ("E0303", None),
            ],
            &[("E0303", Some(replace(4, "{ fs, io, time }", "{ fs, io }")))],
        ],
        &repaired,
    );
    assert_repaired(
        "unused_name_written_twice",
        &program("{ rand, fs, rand, io }"),
        &[&[(
            "E0303",
            Some(replace(4, "{ rand, fs, rand, io }", "{ fs, io }")),
        )]],
        &repaired,
    );
    assert_repaired(
        "used_name_written_twice_beside_an_unused_one",
        &program("{ io, io, fs, net }"),
        &[
            &[
                (
                    "E0303",
                    Some(replace(4, "{ io, io, fs, net }", "{ fs, io, net }")),
                ),
                ("E0303", None),
            ],
            &[("E0303", Some(replace(4, "{ fs, io, net }", "{ fs, io }")))],
        ],
        &repaired,
    );
}

#[test]
fn a_set_that_occurs_twice_on_its_line_is_widened() {
    assert_only(
        "set_beside_a_comment_with_its_text",
        &format!("@spec(fails: {{ Str, i64 }}) // {{ Str, i64 }}\n{CHECKED}"),
        "E0403",
        Some(replace(1, "{ Str, i64 })", "{ Str })")),
    );
}

#[test]
fn a_block_of_one_line_loses_the_key_and_keeps_the_others() {
    assert_repaired(
        "needs_of_one_line_beside_one_key",
        &format!("@spec(needs: {{ fs }}, requires: {{ text.len() < 9 }})\n{SIZE_OF}"),
        &[&[(
            "E0303",
            Some(replace(
                1,
                "@spec(needs: { fs }, requires: { text.len() < 9 })",
                "@spec(requires: { text.len() < 9 })",
            )),
        )]],
        &format!("@spec(requires: {{ text.len() < 9 }})\n{SIZE_OF}"),
    );
    assert_repaired(
        "fails_of_one_line_between_two_keys",
        &format!(
            "import std.fs\n\n@spec(needs: {{ fs }}, fails: {{ Str }}, ensures: {{ result }}) // Asks.\n{IS_PRESENT}"
        ),
        &[&[(
            "E0403",
            Some(replace(
                3,
                "@spec(needs: { fs }, fails: { Str }, ensures: { result })",
                "@spec(\n    needs: { fs },\n    ensures: { result },\n)",
            )),
        )]],
        &format!(
            "import std.fs\n\n@spec(\n    needs: {{ fs }},\n    ensures: {{ result }},\n) // Asks.\n{IS_PRESENT}"
        ),
    );
}

#[test]
fn a_key_with_its_own_line_is_deleted_with_its_line() {
    let program = |line: &str| {
        format!(
            "@spec(\n{line}    requires: {{ text.len() < 9 }},\n    ensures: {{ result > 0 }},\n)\n{SIZE_OF}"
        )
    };
    let repaired = program("");
    for line in [
        "    needs: { net },",
        "    needs: { net }, // The network.",
        "  needs: { net },  ",
    ] {
        assert_repaired(
            "needs_with_its_own_line",
            &program(&format!("{line}\n")),
            &[&[("E0303", Some(delete(2, line)))]],
            &repaired,
        );
    }
    assert_repaired(
        "last_key_without_a_comma",
        &format!(
            "import std.fs\n\n@spec(\n    needs: {{ fs }},\n    fails: {{ Str }}\n)\n{IS_PRESENT}"
        ),
        &[&[("E0403", Some(delete(5, "    fails: { Str }")))]],
        &format!("import std.fs\n\n@spec(needs: {{ fs }})\n{IS_PRESENT}"),
    );
}

#[test]
fn a_set_of_another_layout_has_no_fix() {
    for block in [
        "@spec(\n    needs: {\n        net,\n    },\n    requires: { text.len() < 9 },\n)",
        "@spec(\n    needs: {\n        net,\n    },\n)",
        "@spec(\n    needs: { net },\n)",
        "@spec(needs: { net },\n    requires: { text.len() < 9 },\n)",
        "@spec(\n    needs: { net }, requires: { text.len() < 9 },\n)",
        "@spec(\n    needs: { net }, requires: {\n        text.len() < 9,\n    },\n)",
        "@spec(\n    needs:\n        { net },\n    requires: { text.len() < 9 },\n)",
        "@spec(needs: { net\n})",
    ] {
        assert_only(
            "needs_of_other_layouts",
            &format!("{block}\n{SIZE_OF}"),
            "E0303",
            None,
        );
    }
    for block in [
        "@spec(\n    fails: { Str,\n        i64 },\n)",
        "@spec(\n    fails: {\n        Str,\n        i64,\n    },\n    requires: { text.len() < 9 },\n)",
    ] {
        assert_only(
            "fails_of_other_layouts",
            &format!("{block}\n{CHECKED}"),
            "E0403",
            None,
        );
    }
    assert_only(
        "fails_before_the_closing_parenthesis",
        &format!(
            "import std.fs\n\n@spec(\n    needs: {{ fs }},\n    fails: {{ Str }})\n{IS_PRESENT}"
        ),
        "E0403",
        None,
    );
}

#[test]
fn both_keys_of_one_block_leave_it_in_two_rounds() {
    assert_repaired(
        "both_keys_with_their_own_lines",
        &format!("@spec(\n    needs: {{ net }},\n    fails: {{ Str }},\n)\n{SIZE_OF}"),
        &[
            &[
                ("E0303", Some(delete(2, "    needs: { net },"))),
                ("E0403", None),
            ],
            &[("E0403", Some(delete(1, "@spec(fails: { Str })")))],
        ],
        SIZE_OF,
    );
    assert_repaired(
        "both_keys_beside_a_third",
        &format!(
            "@spec(\n    needs: {{ net }},\n    fails: {{ Str }},\n    requires: {{ text.len() < 9 }},\n)\n{SIZE_OF}"
        ),
        &[
            &[
                ("E0303", Some(delete(2, "    needs: { net },"))),
                ("E0403", None),
            ],
            &[("E0403", Some(delete(2, "    fails: { Str },")))],
        ],
        &format!("@spec(requires: {{ text.len() < 9 }})\n{SIZE_OF}"),
    );
    assert_repaired(
        "both_keys_of_one_line",
        &format!("@spec(needs: {{ net }}, fails: {{ Str }})\n{SIZE_OF}"),
        &[
            &[
                (
                    "E0303",
                    Some(replace(
                        1,
                        "@spec(needs: { net }, fails: { Str })",
                        "@spec(fails: { Str })",
                    )),
                ),
                ("E0403", None),
            ],
            &[("E0403", Some(delete(1, "@spec(fails: { Str })")))],
        ],
        SIZE_OF,
    );
    assert_repaired(
        "one_key_leaves_and_the_other_loses_a_name",
        &format!("@spec(\n    needs: {{ net }},\n    fails: {{ Str, i64 }},\n)\n{CHECKED}"),
        &[&[
            ("E0303", Some(delete(2, "    needs: { net },"))),
            ("E0403", Some(replace(3, "{ Str, i64 }", "{ Str }"))),
        ]],
        &format!("@spec(fails: {{ Str }})\n{CHECKED}"),
    );
    let two_functions = format!(
        "@spec(needs: {{ net }})\n{SIZE_OF}\n@spec(fails: {{ Str }})\n{}",
        SIZE_OF.replace("size_of", "length_of")
    );
    assert_repaired(
        "blocks_of_two_functions",
        &two_functions,
        &[&[
            ("E0303", Some(delete(1, "@spec(needs: { net })"))),
            ("E0403", Some(delete(6, "@spec(fails: { Str })"))),
        ]],
        &format!("{SIZE_OF}\n{}", SIZE_OF.replace("size_of", "length_of")),
    );
}

#[test]
fn a_question_mark_goes_from_any_place_of_a_line() {
    let program = |expression: &str| {
        format!(
            concat!(
                "fn half(size: i64) -> i64 {{\n    return size / 2\n}}\n\n",
                "pub fn user(size: i64) -> i64 {{\n    return {}\n}}\n",
            ),
            expression
        )
    };
    assert_repaired(
        "question_mark_twice_on_a_line",
        &program("half(size)? + half(size)?"),
        &[
            &[
                ("E0404", Some(replace(6, "half(size)? ", "half(size) "))),
                ("E0404", None),
            ],
            &[("E0404", Some(replace(6, "half(size)?", "half(size)")))],
        ],
        &program("half(size) + half(size)"),
    );
    assert_repaired(
        "question_mark_around_another",
        &program("half(half(size)?)?"),
        &[
            &[
                ("E0404", Some(replace(6, "half(size)?", "half(size)"))),
                ("E0404", None),
            ],
            &[(
                "E0404",
                Some(replace(6, "half(half(size))?", "half(half(size))")),
            )],
        ],
        &program("half(half(size))"),
    );
    assert_repaired(
        "question_mark_after_a_blank",
        &program("half(size) ?"),
        &[&[("E0404", Some(replace(6, "half(size) ?", "half(size)")))]],
        &program("half(size)"),
    );
}

#[test]
fn a_question_mark_after_a_call_over_several_lines_goes_from_the_last_one() {
    let program = |call: &str| {
        format!(
            concat!(
                "fn sum(first: i64, second: i64) -> i64 {{\n    return first + second\n}}\n\n",
                "pub fn user(size: i64) -> i64 {{\n    return {}\n}}\n",
            ),
            call
        )
    };
    assert_only(
        "question_mark_below_its_call",
        &program("sum(\n        size,\n        size,\n    )?"),
        "E0404",
        Some(replace(9, ")?", ")")),
    );
    assert_only(
        "question_mark_on_its_own_line",
        &program("(sum(size, size)\n    ?)"),
        "E0404",
        Some(replace(7, "?", "")),
    );
    assert_only(
        "question_mark_after_a_chain",
        "pub fn width(text: Str) -> i64 {\n    return text\n        .trim()\n        .len()?\n}\n",
        "E0404",
        Some(replace(4, ".len()?", ".len()")),
    );
}

#[test]
fn an_unused_import_goes_after_the_last_name_that_needed_it() {
    assert_repaired(
        "imports_that_only_a_set_needs",
        &format!("import std.fs\nimport std.fs.FsError\n\n@spec(fails: {{ FsError }})\n{SIZE_OF}"),
        &[
            &[("E0403", Some(delete(4, "@spec(fails: { FsError })")))],
            &[
                ("E0703", Some(delete(1, "import std.fs"))),
                ("E0703", Some(delete(2, "import std.fs.FsError"))),
            ],
        ],
        SIZE_OF,
    );
    assert_only(
        "import_over_two_lines",
        &format!("import std\n    .fs\n\n{SIZE_OF}"),
        "E0703",
        None,
    );
}

fn ring(mark: &str, names: &[&str], blocks: &[&str]) -> String {
    let mut text = String::new();
    for (place, name) in names.iter().enumerate() {
        let next = names[(place + 1) % names.len()];
        let separator = if place == 0 { "" } else { "\n" };
        text.push_str(&format!(
            concat!(
                "{}{}pub fn {}(size: i64) -> i64 {{\n",
                "    if size == 0 {{\n        return 0\n    }}\n",
                "    return {}(size - 1){}\n}}\n",
            ),
            separator, blocks[place], name, next, mark
        ));
    }
    text
}

#[test]
fn functions_that_call_each_other_lose_an_unused_effect_one_by_one() {
    let block = "@spec(needs: { fs })\n";
    let line = "@spec(needs: { fs })";
    let two = ["first", "second"];
    assert_repaired(
        "two_functions_with_an_unused_effect",
        &ring("", &two, &[block, block]),
        &[
            &[("E0303", Some(delete(1, line)))],
            &[("E0303", Some(delete(8, line)))],
        ],
        &ring("", &two, &["", ""]),
    );
    let three = ["first", "second", "third"];
    assert_repaired(
        "three_functions_with_an_unused_effect",
        &ring("", &three, &[block, block, block]),
        &[
            &[("E0303", Some(delete(1, line)))],
            &[("E0303", Some(delete(8, line)))],
            &[("E0303", Some(delete(15, line)))],
        ],
        &ring("", &three, &["", "", ""]),
    );
}

#[test]
fn functions_that_call_each_other_lose_an_unused_error_one_by_one() {
    let block = "@spec(fails: { Str })\n";
    let line = "@spec(fails: { Str })";
    let two = ["first", "second"];
    assert_repaired(
        "two_functions_with_an_unused_error",
        &ring("?", &two, &[block, block]),
        &[
            &[("E0403", Some(delete(1, line)))],
            &[(
                "E0404",
                Some(replace(13, "first(size - 1)?", "first(size - 1)")),
            )],
            &[("E0403", Some(delete(8, line)))],
            &[(
                "E0404",
                Some(replace(5, "second(size - 1)?", "second(size - 1)")),
            )],
        ],
        &ring("", &two, &["", ""]),
    );
    let three = ["first", "second", "third"];
    assert_repaired(
        "three_functions_with_an_unused_error",
        &ring("?", &three, &[block, block, block]),
        &[
            &[("E0403", Some(delete(1, line)))],
            &[(
                "E0404",
                Some(replace(21, "first(size - 1)?", "first(size - 1)")),
            )],
            &[("E0403", Some(delete(8, line)))],
            &[(
                "E0404",
                Some(replace(5, "second(size - 1)?", "second(size - 1)")),
            )],
            &[("E0403", Some(delete(15, line)))],
            &[(
                "E0404",
                Some(replace(12, "third(size - 1)?", "third(size - 1)")),
            )],
        ],
        &ring("", &three, &["", "", ""]),
    );
}

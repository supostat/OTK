mod applied_fixes;
mod otk0_command;
mod source_directory;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use applied_fixes::with_fixes_applied;
use otk0::diagnostic::Diagnostic;
use otk0::fix::Fix;
use otk0::modules::module_check::check_modules;
use otk0::modules::module_loader::load_modules;
use otk0_command::{assert_output, run_in};
use source_directory::directory_with;

const NEEDS_FS: &str = "\
pub fn is_present(path: Str) -> bool {
    return fs.exists(path)
}
";

const FAILS_WITH_STR: &str = "\
pub fn checked(path: Str) -> bool {
    if path.len() == 0 {
        fail \"no path\"
    }
    return true
}
";

const NEEDS_FS_AND_FAILS_WITH_STR: &str = "\
pub fn is_present(path: Str) -> bool {
    if path.len() == 0 {
        fail \"no path\"
    }
    return fs.exists(path)
}
";

const READS: &str = "\
pub fn load(path: Str) -> Str {
    return fs.read_text(path)?
}
";

const SHAPES: &str = "\
pub enum SizeError {
    Empty,
}

@spec(fails: { SizeError })
pub fn size_of(text: Str) -> i64 {
    if text.len() == 0 {
        fail SizeError.Empty
    }
    return text.len()
}
";

fn insert(line: usize, insert: &str) -> Fix {
    Fix::Insert {
        line,
        insert: String::from(insert),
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
fn fixes_of(file: &Path) -> Vec<Fix> {
    let mut fixes = Vec::new();
    let mut lines = BTreeSet::new();
    for diagnostic in diagnostics_of(file) {
        if let Some(fix) = diagnostic.fix {
            assert!(lines.insert(fix.line()), "two fixes of one line: {fix:?}");
            fixes.push(fix);
        }
    }
    fixes
}

#[track_caller]
fn assert_repaired_among(name: &str, modules: &[(&str, &str)], text: &str, runs: &[Vec<Fix>]) {
    let mut files = vec![("main.otk", text)];
    files.extend(modules);
    let directory = directory_with(name, &files);
    let file = directory.join("main.otk");
    let mut text = String::from(text);
    for expected in runs {
        assert_eq!(&fixes_of(&file), expected, "{text}");
        text = with_fixes_applied(&text, expected);
        fs::write(&file, &text).expect("the file is writable");
    }
    let check = run_in(&directory, &["check", "main.otk"]);
    assert_output(&check, 0, "", "");
    let formatting = run_in(&directory, &["fmt", "--check", "main.otk"]);
    assert_output(&formatting, 0, "", "");
}

#[track_caller]
fn assert_repaired(name: &str, text: &str, runs: &[Vec<Fix>]) {
    assert_repaired_among(name, &[], text, runs);
}

#[track_caller]
fn assert_no_fix(name: &str, files: &[(&str, &str)], codes: &[&str]) {
    let directory = directory_with(name, files);
    let mut found = Vec::new();
    for diagnostic in diagnostics_of(&directory.join("main.otk")) {
        assert_eq!(diagnostic.fix, None, "{diagnostic:?}");
        found.push(diagnostic.code.code());
    }
    assert_eq!(found, codes);
}

#[test]
fn a_declaration_without_a_block_gets_one_below_its_documentation() {
    assert_repaired(
        "needs_without_a_block",
        &format!("import std.fs\n\n{NEEDS_FS}"),
        &[vec![insert(3, "@spec(needs: { fs })")]],
    );
    assert_repaired(
        "fails_without_a_block",
        FAILS_WITH_STR,
        &[vec![insert(1, "@spec(fails: { Str })")]],
    );
    assert_repaired(
        "needs_below_documentation",
        &format!("import std.fs\n\n/// Looks for a file.\n/// Follows links.\n{NEEDS_FS}"),
        &[vec![insert(5, "@spec(needs: { fs })")]],
    );
    assert_repaired(
        "fails_below_documentation",
        &format!("// Paths.\n\n/// Refuses an empty path.\n{FAILS_WITH_STR}"),
        &[vec![insert(4, "@spec(fails: { Str })")]],
    );
    assert_repaired(
        "needs_of_a_private_function_and_a_test",
        concat!(
            "import std.io\n\n",
            "fn show(text: Str) {\n    io.print(text)\n}\n\n",
            "@spec(needs: { io })\n",
            "pub fn show_twice(text: Str) {\n    show(text)\n    show(text)\n}\n\n",
            "test \"a text\" {\n    show_twice(\"a\")\n}\n",
        ),
        &[vec![
            insert(3, "@spec(needs: { io })"),
            insert(13, "@spec(needs: { io })"),
        ]],
    );
}

#[test]
fn a_key_that_a_block_of_several_lines_lacks_gets_its_own_line() {
    let program = |block: &str| format!("import std.fs\n\n{block}\n{NEEDS_FS_AND_FAILS_WITH_STR}");
    assert_repaired(
        "needs_before_fails",
        &program("@spec(\n    fails: { Str },\n    requires: { path.len() < 9 },\n)"),
        &[vec![insert(4, "    needs: { fs },")]],
    );
    assert_repaired(
        "fails_before_requires",
        &program("@spec(\n    needs: { fs },\n    requires: { path.len() < 9 },\n)"),
        &[vec![insert(5, "    fails: { Str },")]],
    );
    assert_repaired(
        "fails_before_ensures",
        &program("@spec(\n    needs: { fs },\n    ensures: { result || !result },\n)"),
        &[vec![insert(5, "    fails: { Str },")]],
    );
    assert_repaired(
        "fails_before_the_closing_parenthesis",
        &program("@spec(\n    needs: { fs },\n)"),
        &[vec![insert(5, "    fails: { Str },")]],
    );
    let conditions = concat!(
        "@spec(\n    requires: {\n        path.len() < 9,\n        path != \"a\",\n    },\n",
        "    ensures: { result || !result },\n)\n",
    );
    assert_repaired(
        "needs_before_several_conditions",
        &format!("import std.fs\n\n{conditions}{NEEDS_FS}"),
        &[vec![insert(4, "    needs: { fs },")]],
    );
    assert_repaired(
        "fails_before_several_conditions",
        &format!("{conditions}{FAILS_WITH_STR}"),
        &[vec![insert(2, "    fails: { Str },")]],
    );
}

#[test]
fn a_set_on_one_line_is_completed_and_sorted() {
    let shows = concat!(
        "pub fn show(path: Str) {\n",
        "    if fs.exists(path) && time.now_ms() > 0 {\n        io.print(path)\n    }\n}\n",
    );
    let imports = "import std.fs\nimport std.io\nimport std.time\n\n";
    assert_repaired(
        "needs_in_a_block_of_one_line",
        &format!("{imports}@spec(needs: {{ io }})\n{shows}"),
        &[vec![replace(5, "{ io }", "{ fs, io, time }")]],
    );
    assert_repaired(
        "needs_in_a_block_of_several_lines",
        &format!(
            "{imports}@spec(\n    needs: {{ time }}, // {{ time }}\n    requires: {{ path.len() < 9 }},\n)\n{shows}"
        ),
        &[vec![replace(6, "{ time },", "{ fs, io, time },")]],
    );
    let refuses = concat!(
        "pub fn checked(size: i64) -> i64 {\n",
        "    if size == 0 {\n        fail \"none\"\n    }\n",
        "    if size == 1 {\n        fail size\n    }\n",
        "    if size == 2 {\n        fail true\n    }\n",
        "    return size\n}\n",
    );
    assert_repaired(
        "fails_in_a_block_of_one_line",
        &format!("@spec(fails: {{ bool }})\n{refuses}"),
        &[vec![replace(1, "{ bool }", "{ Str, bool, i64 }")]],
    );
    assert_repaired(
        "fails_in_a_block_of_several_lines",
        &format!("@spec(\n    fails: {{ i64 }},\n    requires: {{ size < 9 }},\n)\n{refuses}"),
        &[vec![replace(2, "{ i64 }", "{ Str, bool, i64 }")]],
    );
}

#[test]
fn a_name_written_twice_in_a_set_is_written_once_by_its_fix() {
    assert_repaired(
        "needs_written_twice",
        &format!(
            "import std.fs\nimport std.io\n\n@spec(needs: {{ io, io }})\n{}",
            NEEDS_FS.replace("    return", "    io.print(path)\n    return")
        ),
        &[vec![replace(4, "{ io, io }", "{ fs, io }")]],
    );
}

#[test]
fn comments_around_a_new_line_stay_where_they_are() {
    assert_repaired(
        "comments_in_a_block",
        &format!(
            concat!(
                "import std.fs\n\n/// Looks for a file.\n",
                "@spec( // What it does.\n    needs: {{ fs }}, // It asks the disk.\n",
                "    // Short paths only.\n    requires: {{ path.len() < 9 }}, // Nine.\n)\n{}",
            ),
            NEEDS_FS_AND_FAILS_WITH_STR
        ),
        &[vec![insert(7, "    fails: { Str },")]],
    );
    assert_repaired(
        "comment_between_documentation_and_function",
        &format!("/// Refuses an empty path.\n// Paths.\n{FAILS_WITH_STR}"),
        &[vec![insert(3, "@spec(fails: { Str })")]],
    );
}

#[test]
fn a_block_of_one_line_without_the_key_gets_a_line_for_each_key() {
    let program = |block: &str| format!("import std.fs\n\n{block}\n{NEEDS_FS_AND_FAILS_WITH_STR}");
    assert_repaired(
        "needs_beside_fails",
        &program("@spec(fails: { Str })"),
        &[vec![replace(
            3,
            "@spec(fails: { Str })",
            "@spec(\n    needs: { fs },\n    fails: { Str },\n)",
        )]],
    );
    assert_repaired(
        "fails_beside_needs",
        &program("@spec(needs: { fs }) // The path is read."),
        &[vec![replace(
            3,
            "@spec(needs: { fs })",
            "@spec(\n    needs: { fs },\n    fails: { Str },\n)",
        )]],
    );
    assert_repaired(
        "needs_beside_requires",
        &format!("import std.fs\n\n@spec(requires: {{ path.len() < 9 }})\n{NEEDS_FS}"),
        &[vec![replace(
            3,
            "@spec(requires: { path.len() < 9 })",
            "@spec(\n    needs: { fs },\n    requires: { path.len() < 9 },\n)",
        )]],
    );
    assert_repaired(
        "fails_beside_ensures",
        &format!("@spec(ensures: {{ result }})\n{FAILS_WITH_STR}"),
        &[vec![replace(
            1,
            "@spec(ensures: { result })",
            "@spec(\n    fails: { Str },\n    ensures: { result },\n)",
        )]],
    );
}

#[test]
fn a_block_of_one_line_with_two_keys_gets_a_line_for_each_key_too() {
    let block = "@spec(needs: { fs }, requires: { path.len() < 9 })";
    assert_repaired(
        "fails_between_two_keys_of_one_line",
        &format!("import std.fs\n\n{block}\n{NEEDS_FS_AND_FAILS_WITH_STR}"),
        &[vec![replace(
            3,
            block,
            "@spec(\n    needs: { fs },\n    fails: { Str },\n    requires: { path.len() < 9 },\n)",
        )]],
    );
}

#[test]
fn a_layout_that_the_formatter_never_writes_has_no_fix() {
    let without_fs = [
        "@spec(\n    needs: {\n        io,\n    },\n    fails: { Str },\n)\npub fn",
        "@spec(needs: { io,\n}, fails: { Str })\npub fn",
    ];
    for start in without_fs {
        let function = NEEDS_FS_AND_FAILS_WITH_STR
            .replace("pub fn", start)
            .replace("    return", "    io.print(path)\n    return");
        let text = format!("import std.fs\nimport std.io\n\n{function}");
        assert_no_fix("needs_in_other_layouts", &[("main.otk", &text)], &["E0301"]);
    }
    let without_needs = [
        "@spec(fails: { Str },\n    requires: { path.len() < 9 },\n)\npub fn",
        "@spec(\n    fails: { Str }, requires: { path.len() < 9 },\n)\npub fn",
        "@spec(\n  fails: { Str },\n  requires: { path.len() < 9 },\n)\npub fn",
    ];
    for start in without_needs {
        let function = NEEDS_FS_AND_FAILS_WITH_STR.replace("pub fn", start);
        let text = format!("import std.fs\n\n{function}");
        assert_no_fix(
            "no_needs_in_other_layouts",
            &[("main.otk", &text)],
            &["E0301"],
        );
    }
    let without_fails = [
        "@spec(\n    needs: { fs }\n)\npub fn",
        "@spec(\n    needs: { fs },\n    )\npub fn",
        "@spec(needs: { fs },\n)\npub fn",
        "@spec(\n    needs: { fs },\n    requires: { path.len() < 9 })\npub fn",
    ];
    for start in without_fails {
        let function = NEEDS_FS_AND_FAILS_WITH_STR.replace("pub fn", start);
        let text = format!("import std.fs\n\n{function}");
        assert_no_fix(
            "no_fails_in_other_layouts",
            &[("main.otk", &text)],
            &["E0401"],
        );
    }
    for start in ["pub  fn", "  pub fn"] {
        let text = FAILS_WITH_STR.replace("pub fn", start);
        assert_no_fix(
            "no_block_in_other_layouts",
            &[("main.otk", &text)],
            &["E0401"],
        );
    }
}

#[test]
fn an_error_type_is_imported_before_the_set_names_it() {
    let specification = "@spec(needs: { fs })";
    let complete = "@spec(\n    needs: { fs },\n    fails: { FsError },\n)";
    assert_repaired(
        "import_after_the_last_one",
        &format!("import std.fs\n\n{specification}\n{READS}"),
        &[
            vec![insert(2, "import std.fs.FsError")],
            vec![replace(4, specification, complete)],
        ],
    );
    let measures = "pub fn measure(text: Str) -> i64 {\n    return shapes.size_of(text)?\n}\n";
    let shows = "@spec(needs: { io })\npub fn show() {\n    io.print(\"${limits.WIDTH}\")\n}\n";
    assert_repaired_among(
        "import_between_others",
        &[
            ("shapes.otk", SHAPES),
            ("limits.otk", "pub const WIDTH: i64 = 1\n"),
        ],
        &format!(
            "// Names.\nimport limits\nimport shapes // Sizes.\n// The console.\nimport std.io\n\n{shows}\n{measures}"
        ),
        &[
            vec![insert(4, "import shapes.SizeError")],
            vec![insert(13, "@spec(fails: { SizeError })")],
        ],
    );
}

#[test]
fn several_error_types_are_imported_one_by_one() {
    let rooms = concat!(
        "import shapes\nimport shapes.SizeError\nimport std.fs\nimport std.fs.FsError\n\n",
        "@spec(\n    needs: { fs },\n    fails: { FsError, SizeError },\n)\n",
        "pub fn size_in(path: Str) -> i64 {\n",
        "    return shapes.size_of(fs.read_text(path)?)?\n}\n",
    );
    assert_repaired_among(
        "several_imports",
        &[("rooms.otk", rooms), ("shapes.otk", SHAPES)],
        concat!(
            "import rooms\n\n",
            "@spec(\n    needs: { fs },\n    fails: { Str },\n)\n",
            "pub fn total(path: Str) -> i64 {\n",
            "    if path.len() == 0 {\n        fail \"no path\"\n    }\n",
            "    return rooms.size_in(path)?\n}\n",
        ),
        &[
            vec![insert(2, "import std.fs.FsError")],
            vec![insert(2, "import shapes.SizeError")],
            vec![replace(7, "{ Str }", "{ FsError, SizeError, Str }")],
        ],
    );
}

#[test]
fn an_import_that_sorts_before_all_others_becomes_the_first() {
    let zoo = concat!(
        "import shapes\nimport shapes.SizeError\n\n",
        "@spec(fails: { SizeError })\n",
        "pub fn count(text: Str) -> i64 {\n    return shapes.size_of(text)?\n}\n",
    );
    assert_repaired_among(
        "import_before_all_others",
        &[("shapes.otk", SHAPES), ("zoo.otk", zoo)],
        concat!(
            "// Animals.\nimport zoo\n\n",
            "pub fn total(text: Str) -> i64 {\n    return zoo.count(text)?\n}\n",
        ),
        &[
            vec![insert(2, "import shapes.SizeError")],
            vec![insert(5, "@spec(fails: { SizeError })")],
        ],
    );
}

#[test]
fn a_type_that_the_file_names_already_needs_no_import() {
    let called = "\npub fn measure(text: Str) -> i64 {\n    return size_of(text)?\n}\n";
    assert_repaired(
        "error_type_of_the_same_file",
        &format!("{SHAPES}{called}"),
        &[vec![insert(13, "@spec(fails: { SizeError })")]],
    );
    let imported = concat!(
        "import shapes\nimport shapes.SizeError\n\n",
        "@spec(fails: { SizeError })\n",
        "pub fn first(text: Str) -> i64 {\n    return shapes.size_of(text)?\n}\n\n",
        "pub fn second(text: Str) -> i64 {\n    return first(text)?\n}\n",
    );
    assert_repaired_among(
        "error_type_that_is_imported",
        &[("shapes.otk", SHAPES)],
        imported,
        &[vec![insert(9, "@spec(fails: { SizeError })")]],
    );
}

#[test]
fn a_set_that_would_need_a_type_without_a_plain_name_has_no_fix() {
    let list = "pub fn refuse(sizes: Vec<i64>) {\n    if sizes.len() > 0 {\n        fail sizes\n    }\n}\n";
    assert_no_fix(
        "error_type_with_arguments",
        &[("main.otk", list)],
        &["E0401"],
    );
    let measure = "pub fn measure(text: Str) -> i64 {\n    return shapes.size_of(text)?\n}\n";
    let private = SHAPES.replace("pub enum", "enum");
    assert_no_fix(
        "private_error_type",
        &[
            ("main.otk", &format!("import shapes\n\n{measure}")),
            ("shapes.otk", &private),
        ],
        &["E0401"],
    );
    let other = "pub struct SizeError {\n    size: i64,\n}\n";
    let uses = "pub fn size(error: SizeError) -> i64 {\n    return error.size\n}\n";
    assert_no_fix(
        "error_type_whose_name_is_declared",
        &[
            (
                "main.otk",
                &format!("import shapes\n\n{other}\n{uses}\n{measure}"),
            ),
            ("shapes.otk", SHAPES),
        ],
        &["E0401"],
    );
    assert_no_fix(
        "error_type_whose_name_is_imported",
        &[
            (
                "main.otk",
                &format!("import other.SizeError\nimport shapes\n\n{uses}\n{measure}"),
            ),
            ("other.otk", other),
            ("shapes.otk", SHAPES),
        ],
        &["E0401"],
    );
    assert_no_fix(
        "error_type_whose_name_a_function_has",
        &[
            (
                "main.otk",
                &format!("import shapes\n\npub fn SizeError() {{}}\n\n{measure}"),
            ),
            ("shapes.otk", SHAPES),
        ],
        &["E0701", "E0401"],
    );
    let refuses = "pub fn refuse(text: Str, sizes: Vec<i64>) -> i64 {\n    if text == \"a\" {\n        fail sizes\n    }\n    return shapes.size_of(text)?\n}\n";
    assert_no_fix(
        "one_of_two_error_types_has_arguments",
        &[
            ("main.otk", &format!("import shapes\n\n{refuses}")),
            ("shapes.otk", SHAPES),
        ],
        &["E0401"],
    );
}

#[test]
fn the_message_names_the_import_that_comes_first() {
    let functions = concat!(
        "pub fn first(text: Str) -> i64 {\n    return shapes.size_of(text)?\n}\n\n",
        "pub fn second(text: Str) -> i64 {\n    return shapes.size_of(text)?\n}\n",
    );
    let directory = directory_with(
        "message_about_an_import",
        &[
            ("main.otk", &format!("import shapes\n\n{functions}")),
            ("shapes.otk", SHAPES),
        ],
    );
    let check = run_in(&directory, &["check", "main.otk"]);
    let expected = concat!(
        "main.otk:4:32: error[E0401] error_not_declared: ",
        "`first` propagates `SizeError` from `shapes.size_of` ",
        "but `SizeError` is not listed in `fails` of its @spec; ",
        "first add `import shapes.SizeError`\n",
        "  fix: before line 2 insert `import shapes.SizeError`\n",
        "main.otk:8:32: error[E0401] error_not_declared: ",
        "`second` propagates `SizeError` from `shapes.size_of` ",
        "but `SizeError` is not listed in `fails` of its @spec; ",
        "first add `import shapes.SizeError`\n",
    );
    assert_output(&check, 1, "", expected);
}

#[test]
fn two_functions_that_need_one_import_get_it_once() {
    let functions = concat!(
        "pub fn first(text: Str) -> i64 {\n    return shapes.size_of(text)?\n}\n\n",
        "pub fn second(text: Str) -> i64 {\n    return shapes.size_of(text)?\n}\n",
    );
    assert_repaired_among(
        "import_for_two_functions",
        &[("shapes.otk", SHAPES)],
        &format!("import shapes\n\n{functions}"),
        &[
            vec![insert(2, "import shapes.SizeError")],
            vec![
                insert(4, "@spec(fails: { SizeError })"),
                insert(8, "@spec(fails: { SizeError })"),
            ],
        ],
    );
}

#[test]
fn a_function_that_reads_a_file_is_repaired_in_two_runs() {
    assert_repaired(
        "function_that_reads_a_file",
        &format!("import std.fs\n\n{READS}"),
        &[
            vec![
                insert(3, "@spec(needs: { fs })"),
                insert(2, "import std.fs.FsError"),
            ],
            vec![replace(
                4,
                "@spec(needs: { fs })",
                "@spec(\n    needs: { fs },\n    fails: { FsError },\n)",
            )],
        ],
    );
}

#[test]
fn the_fix_of_a_line_that_has_one_already_comes_with_the_next_run() {
    let imports = "import std.fs\n\n";
    assert_repaired(
        "both_sets_without_a_block",
        &format!("{imports}{NEEDS_FS_AND_FAILS_WITH_STR}"),
        &[
            vec![insert(3, "@spec(needs: { fs })")],
            vec![replace(
                3,
                "@spec(needs: { fs })",
                "@spec(\n    needs: { fs },\n    fails: { Str },\n)",
            )],
        ],
    );
    assert_repaired(
        "both_sets_before_one_key",
        &format!(
            "{imports}@spec(\n    requires: {{ path.len() < 9 }},\n    ensures: {{ result }},\n)\n{NEEDS_FS_AND_FAILS_WITH_STR}"
        ),
        &[
            vec![insert(4, "    needs: { fs },")],
            vec![insert(5, "    fails: { Str },")],
        ],
    );
    let shows = NEEDS_FS_AND_FAILS_WITH_STR.replace("    return", "    io.print(path)\n    return");
    assert_repaired(
        "sets_on_two_lines",
        &format!(
            "import std.fs\nimport std.io\n\n@spec(\n    needs: {{ io }},\n    requires: {{ path.len() < 9 }},\n)\n{shows}"
        ),
        &[vec![
            insert(6, "    fails: { Str },"),
            replace(5, "{ io }", "{ fs, io }"),
        ]],
    );
}

#[test]
fn the_fix_of_an_argument_name_goes_before_that_of_a_set_on_its_line() {
    let between = concat!(
        "pub fn is_between(size: i64, low: i64, high: i64) -> bool {\n",
        "    return size >= low && size <= high\n}\n",
    );
    assert_repaired(
        "argument_name_in_a_condition",
        &format!(
            "{between}\n@spec(requires: {{ is_between(path.len(), low: 1, 9) }})\n{FAILS_WITH_STR}"
        ),
        &[
            vec![replace(5, "9", "high: 9")],
            vec![replace(
                5,
                "@spec(requires: { is_between(path.len(), low: 1, high: 9) })",
                "@spec(\n    fails: { Str },\n    requires: { is_between(path.len(), low: 1, high: 9) },\n)",
            )],
        ],
    );
}

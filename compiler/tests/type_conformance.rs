mod conformance_suite;
mod otk0_command;
mod source_directory;

use conformance_suite::assert_suite_passes;
use otk0_command::{assert_output, run_in};
use source_directory::directory_with;

const KEY_RULE: &str = "keys are integers, `Str`, and structs and enums built from them";
const RECURSION_RULE: &str = "a recursive type goes through `Vec<T>` or `Id<T>`";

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
fn every_wrong_declaration_gives_its_one_diagnostic() {
    assert_suite_passes(&["tests/compile-fail/types"]);
}

#[test]
fn right_declarations_give_none() {
    assert_suite_passes(&["tests/check-pass/types"]);
}

#[test]
fn the_message_shows_how_many_arguments_a_type_takes() {
    assert_check(
        "type_argument_counts",
        concat!(
            "pub struct Line {\n",
            "    tokens: Vec,\n",
            "    places: Map<Str>,\n",
            "    start: i64<u8>,\n",
            "}\n",
        ),
        concat!(
            "main.otk:2:13: error[E0210] invalid_type_arguments: `Vec<T>` takes 1 type argument, not 0\n",
            "main.otk:3:13: error[E0210] invalid_type_arguments: `Map<K, V>` takes 2 type arguments, not 1\n",
            "main.otk:4:12: error[E0210] invalid_type_arguments: `i64` takes no type arguments: ",
            "only `Vec`, `Map`, `Pool`, `Id` and `Option` have them\n",
        ),
    );
}

#[test]
fn the_message_names_the_part_that_forbids_a_key() {
    let text = concat!(
        "struct Word {\n    letters: Vec<Option<u8>>,\n}\n\n",
        "struct Place {\n    line: i64,\n    word: Word,\n}\n\n",
        "pub struct Index {\n",
        "    prices: Map<f64, Str>,\n",
        "    places: Vec<Map<Place, i64>>,\n",
        "}\n",
    );
    let expected = format!(
        concat!(
            "main.otk:11:17: error[E0210] invalid_type_arguments: ",
            "`f64` cannot be the key of a `Map`: {0}\n",
            "main.otk:12:21: error[E0210] invalid_type_arguments: ",
            "`Place` cannot be the key of a `Map`, because it holds `Vec<Option<u8>>`: {0}\n",
        ),
        KEY_RULE
    );
    assert_check("forbidden_keys", text, &expected);
}

#[test]
fn a_recursive_type_is_reported_at_the_field_that_leads_back() {
    let expected = format!(
        "main.otk:3:11: error[E0211] recursive_type: the type `Node` holds itself; {RECURSION_RULE}\n"
    );
    assert_check(
        "recursive_type",
        "pub struct Node {\n    all: Vec<Node>,\n    next: Option<Node>,\n}\n",
        &expected,
    );
}

#[test]
fn types_that_hold_each_other_are_reported_once_with_their_path() {
    let text = concat!(
        "pub struct Call {\n    line: i64,\n    argument: Expr,\n}\n\n",
        "pub enum Expr {\n    Int(i64),\n    Nested(Block),\n}\n\n",
        "pub struct Block {\n    last: Option<Call>,\n}\n",
    );
    let expected = format!(
        concat!(
            "main.otk:3:15: error[E0211] recursive_type: ",
            "types hold each other: `Call -> Expr -> Block -> Call`; {}\n",
        ),
        RECURSION_RULE
    );
    assert_check("types_in_a_cycle", text, &expected);
}

#[test]
fn types_of_two_modules_that_hold_each_other_are_an_error_beside_the_import_cycle() {
    let expected = format!(
        concat!(
            "main.otk:1:8: error[E0203] import_cycle: modules import each other: `main -> tree -> main`\n",
            "main.otk:4:12: error[E0211] recursive_type: types hold each other: `Left -> Right -> Left`; {}\n",
        ),
        RECURSION_RULE
    );
    assert_check_of(
        "recursive_types_of_two_modules",
        &[
            (
                "main.otk",
                "import tree.Right\n\npub struct Left {\n    right: Right,\n}\n",
            ),
            (
                "tree.otk",
                "import main.Left\n\npub enum Right {\n    Of(Left),\n}\n",
            ),
        ],
        &expected,
    );
}

#[test]
fn a_recursive_type_is_no_second_error_where_it_is_used() {
    let expected = format!(
        "main.otk:2:12: error[E0211] recursive_type: the type `Folder` holds itself; {RECURSION_RULE}\n"
    );
    assert_check(
        "recursive_type_as_a_key",
        concat!(
            "pub struct Folder {\n    sizes: Map<Folder, i64>,\n}\n\n",
            "pub struct Disk {\n    names: Map<Folder, Str>,\n}\n",
        ),
        &expected,
    );
}

#[test]
fn a_method_belongs_to_the_module_of_its_type() {
    assert_check_of(
        "misplaced_methods",
        &[
            (
                "main.otk",
                concat!(
                    "import std.fs.FsError\nimport syntax.lexer\n\n",
                    "pub fn width(self: lexer.Token) -> i64 {\n    return self.start\n}\n\n",
                    "pub fn half(self: i64) -> i64 {\n    return self / 2\n}\n\n",
                    "pub fn text(self: FsError) -> Str {\n    return match self {\n",
                    "        FsError.NotFound(a) | FsError.Denied(a) | FsError.Other(a) => a.clone(),\n",
                    "    }\n}\n",
                ),
            ),
            (
                "syntax/lexer.otk",
                "pub struct Token {\n    start: i64,\n}\n",
            ),
        ],
        concat!(
            "main.otk:4:20: error[E0221] misplaced_method: a method of `Token` cannot be declared here, ",
            "because module `syntax.lexer` declares that type: ",
            "write an ordinary function, whose first parameter is not `self`\n",
            "main.otk:8:19: error[E0221] misplaced_method: a method of `i64` cannot be declared here, ",
            "because it is a type of the language: ",
            "write an ordinary function, whose first parameter is not `self`\n",
            "main.otk:12:19: error[E0221] misplaced_method: a method of `FsError` cannot be declared here, ",
            "because the standard library declares that type: ",
            "write an ordinary function, whose first parameter is not `self`\n",
        ),
    );
}

#[test]
fn a_constant_is_reported_at_its_first_forbidden_part() {
    assert_check(
        "forbidden_parts_of_constants",
        concat!(
            "const WIDTH: i64 = 80\n\n",
            "pub const AREA: i64 = -(2 * WIDTH) + WIDTH\n\n",
            "pub const TITLE: Str = \"width ${WIDTH}\"\n",
        ),
        concat!(
            "main.otk:3:29: error[E0222] invalid_constant: ",
            "the value of a constant is made of literals and operators only\n",
            "main.otk:5:33: error[E0222] invalid_constant: ",
            "the value of a constant is made of literals and operators only\n",
        ),
    );
}

#[test]
fn a_misspelled_name_in_a_constant_is_no_second_error() {
    assert_check(
        "misspelled_name_in_a_constant",
        "pub const AREA: i64 = 2 * WIDTH\n",
        "main.otk:1:27: error[E0205] unknown_name: there is no name `WIDTH` here\n",
    );
}

#[test]
fn the_message_names_the_wrong_base_of_a_refinement() {
    assert_check(
        "wrong_refinement_base",
        "pub type Sizes = Vec<i64> where self.len() > 0\n",
        concat!(
            "main.otk:1:18: error[E0225] invalid_refinement_base: ",
            "the base of a refinement type is an integer type or `Str`, not `Vec<i64>`\n",
        ),
    );
}

#[test]
fn a_wrong_base_does_not_make_its_type_recursive() {
    assert_check(
        "wrong_base_that_leads_back",
        concat!(
            "pub struct Range {\n    from: i64,\n    inner: Full,\n}\n\n",
            "pub type Full = Range where self.from > 0\n",
        ),
        concat!(
            "main.otk:6:17: error[E0225] invalid_refinement_base: ",
            "the base of a refinement type is an integer type or `Str`, not `Range`\n",
        ),
    );
}

#[test]
fn a_recursive_type_is_found_after_a_test() {
    let expected = format!(
        "main.otk:6:11: error[E0211] recursive_type: the type `Node` holds itself; {RECURSION_RULE}\n"
    );
    assert_check(
        "recursive_type_after_a_test",
        "test \"sum\" {\n    assert 1 + 1 == 2\n}\n\npub struct Node {\n    next: Node,\n}\n",
        &expected,
    );
}

#[test]
fn a_type_error_hides_the_unused_names_of_its_declaration_and_the_unused_imports() {
    assert_check(
        "unused_beside_a_type_error",
        concat!(
            "import std.fs\n\n",
            "pub fn f(sizes: Vec) {\n    let a = 1\n}\n\n",
            "pub fn g() {\n    let b = 1\n}\n",
        ),
        concat!(
            "main.otk:3:17: error[E0210] invalid_type_arguments: `Vec<T>` takes 1 type argument, not 0\n",
            "main.otk:8:9: error[E0703] unused_name: the variable `b` is never used; ",
            "a name that is not needed is written `_`\n",
        ),
    );
}

#[test]
fn an_unknown_type_is_no_second_error() {
    assert_check(
        "unknown_types",
        concat!(
            "pub type Size = Int where self > 0\n\n",
            "pub struct Index {\n    places: Map<Place, i64>,\n}\n\n",
            "pub fn size(self: Placed) -> i64 {\n    return self.size\n}\n\n",
            "pub fn is_empty(line: Line<Str>) -> bool {\n    return line.size == 0\n}\n",
        ),
        concat!(
            "main.otk:1:17: error[E0206] unknown_type: there is no type `Int`\n",
            "main.otk:4:17: error[E0206] unknown_type: there is no type `Place`\n",
            "main.otk:7:19: error[E0206] unknown_type: there is no type `Placed`\n",
            "main.otk:11:23: error[E0206] unknown_type: there is no type `Line`\n",
        ),
    );
}

#[test]
fn an_error_of_an_imported_type_is_reported_only_in_its_module() {
    let expected = format!(
        "tree.otk:2:11: error[E0211] recursive_type: the type `Node` holds itself; {RECURSION_RULE}\n"
    );
    assert_check_of(
        "wrong_imported_type",
        &[
            (
                "main.otk",
                "import tree.Node\n\npub struct Names {\n    all: Map<Node, Str>,\n    first: Option<Node>,\n}\n",
            ),
            (
                "tree.otk",
                "pub struct Node {\n    next: Option<Node>,\n}\n",
            ),
        ],
        &expected,
    );
}

#[test]
fn a_type_of_a_module_that_does_not_parse_is_no_second_error() {
    assert_check_of(
        "type_of_a_broken_module",
        &[
            (
                "main.otk",
                concat!(
                    "import tree.Node\n\n",
                    "pub type Size = Node where self > 0\n\n",
                    "pub fn size(self: Node) -> Map<Node, i64> {\n    return self.sizes\n}\n",
                ),
            ),
            ("tree.otk", "pub struct Node {\n    size i64,\n}\n"),
        ],
        "tree.otk:2:10: error[E0101] unexpected_token: expected `:` and a type, found `i64`\n",
    );
}

#[test]
fn long_chains_of_types_are_checked() {
    let count = 20_000;
    let mut text = String::from("pub struct Index {\n    places: Map<Part0, i64>,\n}\n");
    for index in 0..count {
        text.push_str(&format!(
            "\nstruct Part{index} {{\n    next: Part{},\n}}\n",
            index + 1
        ));
    }
    text.push_str(&format!(
        "\nstruct Part{count} {{\n    all: Vec<i64>,\n}}\n"
    ));
    let expected = format!(
        concat!(
            "main.otk:2:17: error[E0210] invalid_type_arguments: ",
            "`Part0` cannot be the key of a `Map`, because it holds `Vec<i64>`: {}\n",
        ),
        KEY_RULE
    );
    assert_check("long_chain_of_types", &text, &expected);
}

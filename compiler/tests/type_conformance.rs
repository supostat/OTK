mod conformance_suite;
mod otk0_command;
mod source_directory;

use conformance_suite::assert_suite_passes;
use otk0_command::{assert_output, run_in};
use source_directory::directory_with;

const KEY_RULE: &str = "keys are integers, `bool`, `Str`, `Id<T>`, refinement types, and structs and enums built from them";
const RECURSION_RULE: &str =
    "a type holds itself only through `Id<T>`, `Vec<T>`, `Pool<T>` or the values of a `Map`";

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
fn every_wrong_program_gives_its_one_diagnostic() {
    assert_suite_passes(&["tests/compile-fail/types"]);
}

#[test]
fn right_programs_give_none() {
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
            "pub const AREA: i64 = -(2 * WIDTH) + width() + height()\n\n",
            "pub const TITLE: Str = \"width ${WIDTH}\"\n\n",
            "pub const SIZES: Vec<i64> = [1, -WIDTH, width(), height()]\n\n",
            "fn width() -> i64 {\n    return WIDTH\n}\n\n",
            "fn height() -> i64 {\n    return WIDTH\n}\n",
        ),
        concat!(
            "main.otk:3:38: error[E0222] invalid_constant: ",
            "the value of a constant is made of literals, other constants and operators only\n",
            "main.otk:5:33: error[E0222] invalid_constant: ",
            "the value of a constant is made of literals, other constants and operators only\n",
            "main.otk:7:41: error[E0222] invalid_constant: ",
            "the value of a constant is made of literals, other constants and operators only\n",
        ),
    );
}

#[test]
fn constants_in_a_cycle_are_reported_once_with_their_path() {
    assert_check(
        "constants_in_a_cycle",
        concat!(
            "pub const OWN: i64 = 1 + OWN\n\n",
            "const START: i64 = WIDTH\n\n",
            "const WIDTH: i64 = 2 * (START - HEIGHT)\n\n",
            "const HEIGHT: i64 = WIDTH + OWN\n\n",
            "pub fn total() -> i64 {\n    return START + HEIGHT\n}\n",
        ),
        concat!(
            "main.otk:1:26: error[E0222] invalid_constant: ",
            "the value of the constant `OWN` depends on itself\n",
            "main.otk:3:20: error[E0222] invalid_constant: ",
            "constants depend on each other: `START -> WIDTH -> START`\n",
            "main.otk:5:33: error[E0222] invalid_constant: ",
            "constants depend on each other: `WIDTH -> HEIGHT -> WIDTH`\n",
        ),
    );
}

#[test]
fn a_cycle_of_constants_is_found_after_a_test() {
    assert_check(
        "constants_in_a_cycle_after_a_test",
        concat!(
            "test \"sum\" {\n    assert 1 + 1 == 2\n}\n\n",
            "pub const FIRST: i64 = SECOND\n\n",
            "const SECOND: i64 = FIRST\n",
        ),
        concat!(
            "main.otk:5:24: error[E0222] invalid_constant: ",
            "constants depend on each other: `FIRST -> SECOND -> FIRST`\n",
        ),
    );
}

#[test]
fn constants_of_two_modules_in_a_cycle_are_an_error_beside_the_import_cycle() {
    assert_check_of(
        "constants_of_two_modules_in_a_cycle",
        &[
            (
                "main.otk",
                "import sizes\n\npub const WIDTH: i64 = 2 * sizes.HEIGHT\n",
            ),
            (
                "sizes.otk",
                "import main\n\npub const HEIGHT: i64 = main.WIDTH\n",
            ),
        ],
        concat!(
            "main.otk:1:8: error[E0203] import_cycle: modules import each other: `main -> sizes -> main`\n",
            "main.otk:3:28: error[E0222] invalid_constant: ",
            "constants depend on each other: `WIDTH -> HEIGHT -> WIDTH`\n",
        ),
    );
}

#[test]
fn a_constant_from_a_wrong_name_is_no_second_error() {
    assert_check_of(
        "constants_from_wrong_names",
        &[
            (
                "main.otk",
                concat!(
                    "import absent\nimport broken\n\n",
                    "pub const FIRST: i64 = absent.WIDTH\n\n",
                    "pub const SECOND: u8 = broken.WIDTH + 1\n\n",
                    "pub const THIRD: i64 = TWICE\n\n",
                    "const TWICE: i64 = THIRD\n\n",
                    "const TWICE: Str = \"\"\n",
                ),
            ),
            ("broken.otk", "pub const WIDTH i64 = 1\n"),
        ],
        concat!(
            "broken.otk:1:17: error[E0101] unexpected_token: expected `:` and a type, found `i64`\n",
            "main.otk:1:8: error[E0201] unknown_module: there is no module `absent`: no file `absent.otk`\n",
            "main.otk:12:7: error[E0204] duplicate_name: `TWICE` is already declared as a constant on line 10\n",
        ),
    );
}

#[test]
fn long_chains_of_constants_are_checked() {
    let count = 20_000;
    let mut text = String::from("pub const FIRST: i64 = PART_0\n");
    for index in 0..count {
        text.push_str(&format!(
            "\nconst PART_{index}: i64 = PART_{} + 1\n",
            index + 1
        ));
    }
    text.push_str(&format!("\nconst PART_{count}: i64 = 0\n"));
    assert_check("long_chain_of_constants", &text, "");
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

#[test]
fn a_line_that_starts_with_a_minus_does_not_continue_the_line_before_it() {
    assert_check(
        "minus_at_the_start_of_a_line",
        concat!(
            "pub fn difference(first: i64, second: i64) -> i64 {\n",
            "    let left = first\n",
            "    -second\n",
            "    return left\n",
            "}\n",
            "\n",
            "pub fn first_line(size: i64) {\n",
            "    -size\n",
            "}\n",
        ),
        concat!(
            "main.otk:3:5: error[E0704] unused_value: ",
            "nobody takes this value: a line that starts with `-` does not continue the line before it; write the `-` at the end of that line\n",
            "main.otk:8:5: error[E0704] unused_value: ",
            "nobody takes this value: give it back with `return` or discard it with `let _ = ...`\n",
        ),
    );
}

#[test]
fn an_integer_literal_takes_the_type_of_a_number_beside_it_and_of_nothing_else() {
    assert_check(
        "types_of_integer_literals",
        concat!(
            "pub fn of_numbers(size: u8, ratio: f64) -> bool {\n",
            "    let sizes = [1, size]\n",
            "    return 1 + size == sizes[0] && 1 + ratio > 2.5\n",
            "}\n",
            "\n",
            "pub fn of_text(name: Str, size: u8) {\n",
            "    debug(1 + name)\n",
            "    debug([1, 2, name])\n",
            "    debug(if size > 1 { 1 } else { name })\n",
            "    debug(match size {\n",
            "        1 => 1,\n",
            "        _ => name,\n",
            "    })\n",
            "    debug([name, 1])\n",
            "}\n",
        ),
        concat!(
            "main.otk:3:36: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:7:15: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:8:18: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:9:36: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:12:14: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:14:18: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
        ),
    );
}

#[test]
fn the_message_lists_all_missing_fields_unless_a_field_is_misspelled() {
    assert_check(
        "missing_fields",
        concat!(
            "pub struct Token {\n",
            "    text: Str,\n",
            "    start: i64,\n",
            "    end: i64,\n",
            "}\n",
            "\n",
            "pub fn tokens() -> Vec<Token> {\n",
            "    return [Token { text: \"a\", start: 0 }, Token { start: 1 }, Token { start: 1, ending: 2 }]\n",
            "}\n",
        ),
        concat!(
            "main.otk:8:13: error[E0217] missing_field: ",
            "the literal of `Token` lacks the field `end`\n",
            "main.otk:8:44: error[E0217] missing_field: ",
            "the literal of `Token` lacks the fields `text`, `end`\n",
            "main.otk:8:82: error[E0208] unknown_member: the type `Token` has no field `ending`\n",
        ),
    );
}

#[test]
fn the_message_shows_how_many_arguments_a_call_takes() {
    assert_check(
        "argument_counts",
        concat!(
            "pub enum Expr {\n",
            "    Int(i64),\n",
            "    Pair(i64, i64),\n",
            "    Nothing,\n",
            "}\n",
            "\n",
            "fn width(expr: Expr) -> i64 {\n",
            "    return match expr {\n",
            "        Expr.Int => 1,\n",
            "        Expr.Pair(first) => first,\n",
            "        Expr.Nothing => 0,\n",
            "    }\n",
            "}\n",
            "\n",
            "pub fn wrong_counts(text: Str) {\n",
            "    debug(width())\n",
            "    debug(width(Expr.Nothing, 2))\n",
            "    debug(text.slice(1))\n",
            "    debug(Expr.Int)\n",
            "    debug(Expr.Nothing())\n",
            "    debug(Some())\n",
            "    debug(None(1))\n",
            "}\n",
        ),
        concat!(
            "main.otk:9:14: error[E0216] wrong_argument_count: ",
            "the variant `Expr.Int` carries 1 value, not 0\n",
            "main.otk:10:14: error[E0216] wrong_argument_count: ",
            "the variant `Expr.Pair` carries 2 values, not 1\n",
            "main.otk:16:11: error[E0216] wrong_argument_count: `width` takes 1 argument, not 0\n",
            "main.otk:17:11: error[E0216] wrong_argument_count: `width` takes 1 argument, not 2\n",
            "main.otk:18:16: error[E0216] wrong_argument_count: `slice` takes 2 arguments, not 1\n",
            "main.otk:19:16: error[E0216] wrong_argument_count: ",
            "the variant `Expr.Int` carries 1 value, not 0\n",
            "main.otk:20:16: error[E0216] wrong_argument_count: ",
            "the variant `Expr.Nothing` carries no value: it is written without parentheses\n",
            "main.otk:21:11: error[E0216] wrong_argument_count: ",
            "the variant `Some` carries 1 value, not 0\n",
            "main.otk:22:11: error[E0216] wrong_argument_count: ",
            "the variant `None` carries no value: it is written without parentheses\n",
        ),
    );
}

#[test]
fn the_message_says_what_is_not_a_function_and_what_is_not_a_value() {
    assert_check(
        "functions_and_values",
        concat!(
            "import std.fs\n",
            "\n",
            "const LIMIT: i64 = 10\n",
            "\n",
            "pub struct Token {\n",
            "    width: i64,\n",
            "}\n",
            "\n",
            "pub fn wrong_calls(token: Token, size: i64) {\n",
            "    LIMIT()\n",
            "    token.width()\n",
            "    size(1)\n",
            "    Token(1)\n",
            "    fs(1)\n",
            "    [1][0]()\n",
            "}\n",
            "\n",
            "pub fn wrong_values(text: Str) {\n",
            "    let first = Token\n",
            "    let second = wrong_calls\n",
            "    let third = fs\n",
            "    let fourth = text.len\n",
            "    let fifth = Vec<i64>.new\n",
            "    debug(first)\n",
            "    debug(second)\n",
            "    debug(third)\n",
            "    debug(fourth)\n",
            "    debug(fifth)\n",
            "}\n",
        ),
        concat!(
            "main.otk:10:5: error[E0214] not_callable: ",
            "`LIMIT` is a value of the type `i64`, and only a function is called\n",
            "main.otk:11:11: error[E0214] not_callable: ",
            "`width` is a value of the type `i64`, and only a function is called\n",
            "main.otk:12:5: error[E0214] not_callable: ",
            "`size` is a value of the type `i64`, and only a function is called\n",
            "main.otk:13:5: error[E0214] not_callable: ",
            "`Token` is a type, and only a function is called\n",
            "main.otk:14:5: error[E0214] not_callable: ",
            "`fs` is a module, and only a function is called\n",
            "main.otk:15:5: error[E0214] not_callable: ",
            "this is a value of the type `i64`, and only a function is called\n",
            "main.otk:19:17: error[E0215] not_a_value: `Token` is a type, not a value\n",
            "main.otk:20:18: error[E0215] not_a_value: ",
            "`wrong_calls` is a function, not a value: only its call `wrong_calls(...)` gives one\n",
            "main.otk:21:17: error[E0215] not_a_value: `fs` is a module, not a value\n",
            "main.otk:22:23: error[E0215] not_a_value: ",
            "`len` is a function, not a value: only its call `len(...)` gives one\n",
            "main.otk:23:26: error[E0215] not_a_value: ",
            "`new` is a function, not a value: only its call `new(...)` gives one\n",
        ),
    );
}

#[test]
fn a_value_left_at_the_end_of_a_function_is_its_only_error() {
    assert_check(
        "ends_of_functions",
        concat!(
            "pub fn sign(size: i64) -> i64 {\n",
            "    if size > 0 {\n",
            "        1\n",
            "    } else {\n",
            "        match size {\n",
            "            0 => 0,\n",
            "            _ => return 5,\n",
            "        }\n",
            "    }\n",
            "}\n",
            "\n",
            "pub fn first(size: i64) -> i64 {\n",
            "    while true {\n",
            "        if size > 1 {\n",
            "            break\n",
            "        }\n",
            "    }\n",
            "}\n",
            "\n",
            "pub fn second(size: i64) -> i64 {\n",
            "    if size > 1 {\n",
            "        return 1\n",
            "    } else if size > 0 {\n",
            "        panic(\"a\")\n",
            "    } else {\n",
            "        debug(size)\n",
            "    }\n",
            "}\n",
        ),
        concat!(
            "main.otk:3:9: error[E0704] unused_value: ",
            "nobody takes this value: give it back with `return` or discard it with `let _ = ...`\n",
            "main.otk:6:18: error[E0704] unused_value: ",
            "nobody takes this value: give it back with `return` or discard it with `let _ = ...`\n",
            "main.otk:18:1: error[E0220] missing_return: ",
            "the function `first` can end here without a `return`: its result is `i64`\n",
            "main.otk:28:1: error[E0220] missing_return: ",
            "the function `second` can end here without a `return`: its result is `i64`\n",
        ),
    );
}

#[test]
fn the_message_shows_the_range_of_the_integer_type() {
    assert_check(
        "ranges_of_integer_literals",
        concat!(
            "type Percent = u8 where self <= 100\n",
            "\n",
            "pub fn literals(size: u8) {\n",
            "    let first: Percent = 300\n",
            "    let second: u32 = -1\n",
            "    let third = 9223372036854775808\n",
            "    let fourth = -9223372036854775808\n",
            "    let fifth = size + 256\n",
            "    let sixth: i64 = -9223372036854775809\n",
            "    let seventh: u64 = 0xFFFFFFFFFFFFFFFF\n",
            "    debug([first.raw(), size])\n",
            "    debug(second)\n",
            "    debug([third, fourth, sixth])\n",
            "    debug(fifth)\n",
            "    debug(seventh)\n",
            "}\n",
        ),
        concat!(
            "main.otk:4:26: error[E0224] literal_out_of_range: ",
            "`300` does not fit `u8`, whose values are 0 to 255\n",
            "main.otk:5:23: error[E0224] literal_out_of_range: ",
            "`-1` does not fit `u32`, whose values are 0 to 4294967295\n",
            "main.otk:6:17: error[E0224] literal_out_of_range: ",
            "`9223372036854775808` does not fit `i64`, whose values are -9223372036854775808 to 9223372036854775807\n",
            "main.otk:8:24: error[E0224] literal_out_of_range: ",
            "`256` does not fit `u8`, whose values are 0 to 255\n",
            "main.otk:9:22: error[E0224] literal_out_of_range: ",
            "`-9223372036854775809` does not fit `i64`, whose values are -9223372036854775808 to 9223372036854775807\n",
        ),
    );
}

#[test]
fn the_message_says_why_an_operation_is_not_defined() {
    assert_check(
        "undefined_operations",
        concat!(
            "type Percent = u8 where self <= 100\n",
            "\n",
            "pub struct Tree {\n",
            "    nodes: Pool<i64>,\n",
            "    names: Map<Str, Vec<i64>>,\n",
            "}\n",
            "\n",
            "pub fn undefined(first: Tree, second: Tree, part: Percent, index: i64) {\n",
            "    debug(first == second)\n",
            "    debug(first < second)\n",
            "    debug(part + 1)\n",
            "    debug(first.names.get(\"a\"))\n",
            "    debug(first.names.clone())\n",
            "    debug([first.nodes].clone())\n",
            "    debug(first[0])\n",
            "    debug(\"${first.nodes} ${part}\")\n",
            "    var trees = [first]\n",
            "    trees.sort()\n",
            "    for tree in index {\n",
            "        debug(tree)\n",
            "    }\n",
            "}\n",
        ),
        concat!(
            "main.otk:9:11: error[E0213] undefined_operation: ",
            "`==` is not defined for `Tree`, because it holds `Pool<i64>`\n",
            "main.otk:10:11: error[E0213] undefined_operation: `<` is not defined for `Tree`\n",
            "main.otk:11:11: error[E0213] undefined_operation: ",
            "`+` is not defined for `Percent`: take the value of the base type with `raw()`\n",
            "main.otk:12:23: error[E0213] undefined_operation: ",
            "`get` returns a copy, and a `Vec<i64>` is not copyable: read the value in its place, `map[key]`\n",
            "main.otk:13:23: error[E0208] unknown_member: ",
            "the type `Map<Str, Vec<i64>>` has no method `clone`\n",
            "main.otk:14:25: error[E0213] undefined_operation: ",
            "`Vec<Pool<i64>>` has no `clone`, because it holds `Pool<i64>`\n",
            "main.otk:15:11: error[E0213] undefined_operation: ",
            "`[...]` is not defined for `Tree`: `Str`, `Vec`, `Map` and `Pool` have it\n",
            "main.otk:16:14: error[E0213] undefined_operation: ",
            "a value in a string is an integer, an `f64`, a `bool` or a `Str`, and `first.nodes` is `Pool<i64>`\n",
            "main.otk:16:29: error[E0213] undefined_operation: ",
            "a value in a string is an integer, an `f64`, a `bool` or a `Str`, and `part` is `Percent`\n",
            "main.otk:18:11: error[E0213] undefined_operation: ",
            "`sort` orders integers and `Str`, and the elements here are `Tree`\n",
            "main.otk:19:17: error[E0213] undefined_operation: ",
            "`for` goes over a `Vec`, over the keys of a `Map` or over a range `from..to`, not over `i64`\n",
        ),
    );
}

#[test]
fn names_bound_by_patterns_have_their_types() {
    assert_check(
        "types_in_patterns",
        concat!(
            "import std.fs\n",
            "import std.fs.FsError\n",
            "import std.proc.ProcError\n",
            "\n",
            "pub enum Expr {\n",
            "    Int(i64),\n",
            "    Name(Str),\n",
            "}\n",
            "\n",
            "pub enum Color {\n",
            "    Red,\n",
            "}\n",
            "\n",
            "@spec(needs: { fs })\n",
            "pub fn patterns(expr: Expr, size: Option<i64>, path: Str) -> Str {\n",
            "    let first = match expr {\n",
            "        Expr.Int(value) => value.clone(),\n",
            "        Expr.Name(name) => name,\n",
            "        Color.Red => 1,\n",
            "        Some(_) => 2,\n",
            "        3 => 3,\n",
            "    }\n",
            "    let second = match size {\n",
            "        Some(found) => found.trim(),\n",
            "        Ok(_) => \"a\",\n",
            "        None => \"b\",\n",
            "    }\n",
            "    debug(first)\n",
            "    debug(second)\n",
            "    return match try fs.read_text(path) {\n",
            "        Ok(text) => text + 1,\n",
            "        Err(error: FsError) => error,\n",
            "        Err(_: ProcError) => \"\",\n",
            "    }\n",
            "}\n",
        ),
        concat!(
            "main.otk:17:34: error[E0208] unknown_member: the type `i64` has no method `clone`\n",
            "main.otk:19:9: error[E0209] type_mismatch: expected `Expr`, found `Color`\n",
            "main.otk:20:9: error[E0209] type_mismatch: ",
            "`Some` is a variant of an `Option`, and the matched value is `Expr`\n",
            "main.otk:21:9: error[E0209] type_mismatch: expected `Expr`, found `i64`\n",
            "main.otk:24:30: error[E0208] unknown_member: the type `i64` has no method `trim`\n",
            "main.otk:25:9: error[E0209] type_mismatch: ",
            "`Ok` is a variant of the result of `try`, and the matched value is `Option<i64>`\n",
            "main.otk:31:21: error[E0213] undefined_operation: `+` is not defined for `Str`\n",
            "main.otk:32:32: error[E0209] type_mismatch: expected `Str`, found `FsError`\n",
            "main.otk:33:16: error[E0209] type_mismatch: ",
            "the call never fails with `ProcError`: its errors are `FsError`\n",
        ),
    );
}

#[test]
fn conditions_of_a_specification_have_their_types() {
    assert_check(
        "types_in_conditions",
        concat!(
            "@spec(\n",
            "    requires: { size + 1 },\n",
            "    ensures: { result, old(size) == text, old(text) == text, old(size, 1) > 1, old() == 1 },\n",
            ")\n",
            "pub fn clamp(size: i64, text: Str) -> i64 {\n",
            "    return size\n",
            "}\n",
            "\n",
            "@spec(ensures: { result == 1 })\n",
            "pub fn nothing() {}\n",
        ),
        concat!(
            "main.otk:2:17: error[E0209] type_mismatch: expected `bool`, found `i64`\n",
            "main.otk:3:16: error[E0209] type_mismatch: expected `bool`, found `i64`\n",
            "main.otk:3:37: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:3:43: error[E0213] undefined_operation: ",
            "`old` keeps a copy of a value, and a `Str` is not copyable\n",
            "main.otk:3:62: error[E0216] wrong_argument_count: `old` takes 1 argument, not 2\n",
            "main.otk:3:80: error[E0216] wrong_argument_count: `old` takes 1 argument, not 0\n",
            "main.otk:9:18: error[E0209] type_mismatch: expected a value, found none\n",
        ),
    );
}

#[test]
fn a_value_of_an_unknown_type_is_no_second_error() {
    assert_check(
        "values_of_unknown_types",
        concat!(
            "pub fn silent(line: Line, sizes: Vec<Missing>) -> Other {\n",
            "    let found = unknown(1, \"a\", [], None)\n",
            "    let first = found.size + 1\n",
            "    let second = [found, 1, \"a\"]\n",
            "    let third = found[0](1)?\n",
            "    let fourth = if found { third } else { 1 }\n",
            "    let fifth: Missing = 1 + 2\n",
            "    let sixth = match found {\n",
            "        Some(size) => size + \"a\",\n",
            "        None => 1,\n",
            "        Line.Of(a, b) => a + b,\n",
            "    }\n",
            "    for size in line.all {\n",
            "        debug(size + 1)\n",
            "        debug(sizes[0].first + \"a\")\n",
            "    }\n",
            "    debug([first, second, fourth, fifth, sixth])\n",
            "    fail found\n",
            "}\n",
        ),
        concat!(
            "main.otk:1:21: error[E0206] unknown_type: there is no type `Line`\n",
            "main.otk:1:38: error[E0206] unknown_type: there is no type `Missing`\n",
            "main.otk:1:51: error[E0206] unknown_type: there is no type `Other`\n",
            "main.otk:2:17: error[E0205] unknown_name: there is no name `unknown` here\n",
            "main.otk:7:16: error[E0206] unknown_type: there is no type `Missing`\n",
            "main.otk:11:9: error[E0206] unknown_type: there is no type `Line`\n",
        ),
    );
}

#[test]
fn the_message_names_the_modules_of_two_types_with_one_name() {
    assert_check_of(
        "types_with_one_name",
        &[
            (
                "main.otk",
                concat!(
                    "import syntax.lexer\n\n",
                    "pub struct Token {\n    start: i64,\n}\n\n",
                    "pub fn copies(token: lexer.Token) -> Vec<Token> {\n    return [token]\n}\n",
                ),
            ),
            (
                "syntax/lexer.otk",
                "pub struct Token {\n    start: i64,\n}\n",
            ),
        ],
        "main.otk:8:13: error[E0209] type_mismatch: expected `main.Token`, found `syntax.lexer.Token`\n",
    );
}

#[test]
fn a_propagated_call_gives_the_result_of_the_call() {
    assert_check(
        "propagated_calls",
        concat!(
            "import std.fs\nimport std.fs.FsError\n\n",
            "@spec(needs: { fs }, fails: { FsError })\n",
            "pub fn copy(path: Str) -> i64 {\n",
            "    fs.write_text(path, \"a\")?\n",
            "    let empty = fs.write_text(path, \"b\")?\n",
            "    fs.read_text(path)?\n",
            "    return fs.read_text(path)?\n}\n",
        ),
        concat!(
            "main.otk:7:17: error[E0209] type_mismatch: expected a value, found none\n",
            "main.otk:8:5: error[E0704] unused_value: nobody takes this value: ",
            "give it back with `return` or discard it with `let _ = ...`\n",
            "main.otk:9:12: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
        ),
    );
}

#[test]
fn a_name_has_the_type_of_its_own_block() {
    assert_check(
        "names_of_two_blocks",
        concat!(
            "@spec(ensures: { result > 0 })\n",
            "pub fn total(names: Vec<Str>, sizes: Vec<i64>) -> i64 {\n",
            "    var result = \"\"\n",
            "    for item in names {\n        result = item.trim()\n    }\n",
            "    for item in sizes {\n        return item + 1\n    }\n",
            "    return result.len()\n}\n",
        ),
        "",
    );
}

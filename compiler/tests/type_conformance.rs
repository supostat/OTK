mod checked_program;
mod conformance_suite;
mod otk0_command;
mod source_directory;

use checked_program::{assert_check, assert_check_of};
use conformance_suite::assert_suite_passes;

const KEY_RULE: &str = "keys are integers, `bool`, `Str`, `Id<T>`, refinement types, and structs and enums built from them";
const RECURSION_RULE: &str =
    "a type holds itself only through `Id<T>`, `Vec<T>`, `Pool<T>` or the values of a `Map`";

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
            "main.otk:9:36: error[E0209] type_mismatch: expected `i64`, found `Str`",
            "; the type comes from the value at 9:25\n",
            "main.otk:12:14: error[E0209] type_mismatch: expected `i64`, found `Str`",
            "; the type comes from the value at 11:14\n",
            "main.otk:14:18: error[E0209] type_mismatch: expected `Str`, found `i64`",
            "; the type comes from the value at 14:12\n",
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

#[test]
fn the_message_shows_the_name_an_argument_needs() {
    assert_check(
        "argument_names",
        concat!(
            "pub struct Shape {\n",
            "    size: i64,\n",
            "}\n",
            "\n",
            "pub fn volume(width: i64, height: i64, depth: i64) -> i64 {\n",
            "    return width * height * depth\n",
            "}\n",
            "\n",
            "pub fn scaled(self: Shape, by: i64, times: i64) -> i64 {\n",
            "    return self.size * by * times\n",
            "}\n",
            "\n",
            "@spec(ensures: { result > old(value: shape.size) })\n",
            "pub fn calls(shape: Shape) -> i64 {\n",
            "    let first = volume(1, 2, 3)\n",
            "    let second = volume(4, depth: \"5\", height: 6)\n",
            "    let third = volume(7, 8, height: 9)\n",
            "    let fourth = shape.scaled(by: 10, times: 11)\n",
            "    let fifth = volume(12, height: 13)\n",
            "    return first + second + third + fourth + fifth\n",
            "}\n",
        ),
        concat!(
            "main.otk:13:31: error[E0705] wrong_argument_name: this argument takes no name, found `value`: ",
            "names are written from the second argument on, for functions with three or more parameters\n",
            "  fix: on line 13 replace `value: shape.size` with `shape.size`\n",
            "main.otk:15:27: error[E0705] wrong_argument_name: this argument needs its name, `height: ...`, ",
            "because `volume` has 3 parameters\n",
            "  fix: on line 15 replace `2` with `height: 2`\n",
            "main.otk:15:30: error[E0705] wrong_argument_name: this argument needs its name, `depth: ...`, ",
            "because `volume` has 3 parameters\n",
            "  fix: on line 15 replace `3` with `depth: 3`\n",
            "main.otk:16:28: error[E0705] wrong_argument_name: expected the name `height`, found `depth`: ",
            "arguments stand in the order of the parameters\n",
            "main.otk:17:27: error[E0705] wrong_argument_name: this argument needs its name, `height: ...`, ",
            "because `volume` has 3 parameters\n",
            "  fix: on line 17 replace `8` with `height: 8`\n",
            "main.otk:17:30: error[E0705] wrong_argument_name: expected the name `depth`, found `height`: ",
            "arguments stand in the order of the parameters\n",
            "main.otk:18:31: error[E0705] wrong_argument_name: this argument takes no name, found `by`: ",
            "names are written from the second argument on, for functions with three or more parameters\n",
            "  fix: on line 18 replace `by: 10` with `10`\n",
            "main.otk:18:39: error[E0705] wrong_argument_name: this argument takes no name, found `times`: ",
            "names are written from the second argument on, for functions with three or more parameters\n",
            "  fix: on line 18 replace `times: 11` with `11`\n",
            "main.otk:19:17: error[E0216] wrong_argument_count: `volume` takes 3 arguments, not 2\n",
        ),
    );
}

#[test]
fn the_message_names_what_a_match_leaves_out() {
    assert_check(
        "missing_arms",
        concat!(
            "import std.fs\n",
            "import std.fs.FsError\n",
            "\n",
            "pub enum SizeError {\n",
            "    TooLarge(i64),\n",
            "}\n",
            "\n",
            "@spec(\n",
            "    needs: { fs },\n",
            "    fails: { FsError, SizeError },\n",
            ")\n",
            "pub fn size_of(path: Str) -> i64 {\n",
            "    let size = fs.read_text(path)?.len()\n",
            "    if size > 10 {\n",
            "        fail SizeError.TooLarge(size)\n",
            "    }\n",
            "    return size\n",
            "}\n",
            "\n",
            "@spec(needs: { fs })\n",
            "pub fn matches(path: Str, size: f64) {\n",
            "    match try size_of(path) {}\n",
            "    match try size_of(path) {\n",
            "        Ok(_) => {},\n",
            "        Err(error: FsError) => match error {\n",
            "            FsError.Denied(_) => {},\n",
            "        },\n",
            "    }\n",
            "    match size {}\n",
            "    match size > 1.0 {}\n",
            "    match path.find(\"/\") {\n",
            "        None => {},\n",
            "    }\n",
            "}\n",
        ),
        concat!(
            "main.otk:22:5: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `Ok`, `Err(_: FsError)`, `Err(_: SizeError)`\n",
            "main.otk:23:5: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `Err(_: SizeError)`\n",
            "main.otk:25:32: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `FsError.NotFound`, `FsError.Other`\n",
            "main.otk:29:5: error[E0218] non_exhaustive_match: ",
            "this `match` needs an arm `_`: its arms do not name every value of `f64`\n",
            "main.otk:30:5: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `true`, `false`\n",
            "main.otk:31:5: error[E0218] non_exhaustive_match: this `match` has no arm for `Some`\n",
        ),
    );
}

#[test]
fn a_wrong_pattern_is_the_only_error_of_its_match() {
    assert_check(
        "wrong_patterns",
        concat!(
            "import std.fs\n",
            "import std.proc.ProcError\n",
            "\n",
            "pub enum Shape {\n",
            "    Circle(i64),\n",
            "    Rect(i64, i64),\n",
            "    Dot,\n",
            "}\n",
            "\n",
            "@spec(needs: { fs })\n",
            "pub fn patterns(shape: Shape, path: Str, size: Option<i64>) -> i64 {\n",
            "    let first = match shape {\n",
            "        Shape.Circle(width) | Shape.Rect(width) => width,\n",
            "    }\n",
            "    let second = match shape {\n",
            "        Shape.Circel(width) => width,\n",
            "        Shape.Dot => 0,\n",
            "    }\n",
            "    let third = match try fs.read_text(path) {\n",
            "        Ok(text) => text.len(),\n",
            "        Err(_: ProcError) => 0,\n",
            "        _ => 1,\n",
            "    }\n",
            "    let fourth = match size {\n",
            "        Err(_) => 0,\n",
            "    }\n",
            "    let fifth = match try fs.read_text(path) {\n",
            "        Err(error) => 0,\n",
            "    }\n",
            "    return first + second + third + fourth + fifth\n",
            "}\n",
        ),
        concat!(
            "main.otk:13:37: error[E0216] wrong_argument_count: ",
            "the variant `Shape.Rect` carries 2 values, not 1\n",
            "main.otk:16:15: error[E0208] unknown_member: the type `Shape` has no variant `Circel`\n",
            "main.otk:21:16: error[E0209] type_mismatch: ",
            "the call never fails with `ProcError`: its errors are `FsError`\n",
            "main.otk:25:9: error[E0209] type_mismatch: ",
            "`Err` is a variant of the result of `try`, and the matched value is `Option<i64>`\n",
            "main.otk:28:13: error[E0219] invalid_pattern: the type of the error is missing: ",
            "write `Err(error: Type)`; the errors of the call are `FsError`\n",
        ),
    );
}

#[test]
fn a_match_on_a_value_of_an_unknown_type_is_no_second_error() {
    assert_check_of(
        "match_on_an_unknown_type",
        &[
            (
                "main.otk",
                concat!(
                    "import shapes\n",
                    "\n",
                    "pub fn size() -> i64 {\n",
                    "    let first = match shapes.first() {\n",
                    "        1 => 2,\n",
                    "    }\n",
                    "    return match try shapes.first() {\n",
                    "        Ok(_) => first,\n",
                    "        Err(_: shapes.Broken) => first,\n",
                    "    }\n",
                    "}\n",
                ),
            ),
            ("shapes.otk", "pub fn first( {\n}\n"),
        ],
        "shapes.otk:1:15: error[E0101] unexpected_token: expected a parameter name, found `{`\n",
    );
}

#[test]
fn an_unknown_error_of_a_call_is_no_missing_arm() {
    assert_check(
        "unknown_error_of_a_call",
        concat!(
            "@spec(fails: { SizeEror })\n",
            "pub fn size() -> i64 {\n",
            "    return 1\n",
            "}\n",
            "\n",
            "pub fn sizes() -> i64 {\n",
            "    let first = match try size() {\n",
            "        Ok(found) => found,\n",
            "    }\n",
            "    return match try size() {\n",
            "        Ok(found) => found,\n",
            "        _ => first,\n",
            "    }\n",
            "}\n",
        ),
        "main.otk:1:16: error[E0206] unknown_type: there is no type `SizeEror`\n",
    );
}

#[test]
fn a_match_with_many_arms_is_checked() {
    let count = 4000;
    let mut variants = String::new();
    let mut arms_of_variants = String::new();
    let mut arms_of_integers = String::new();
    for number in 0..count {
        variants.push_str(&format!("    Kind{number},\n"));
        arms_of_variants.push_str(&format!("        Kind.Kind{number} => {number},\n"));
        arms_of_integers.push_str(&format!("        {number} => {number},\n"));
    }
    let text = format!(
        concat!(
            "pub enum Kind {{\n{variants}    Last,\n}}\n\n",
            "pub fn number_of(kind: Kind) -> i64 {{\n",
            "    return match kind {{\n{arms_of_variants}    }}\n}}\n\n",
            "pub fn known(number: i64) -> i64 {{\n",
            "    return match number {{\n{arms_of_integers}        _ => 0,\n    }}\n}}\n",
        ),
        variants = variants,
        arms_of_variants = arms_of_variants,
        arms_of_integers = arms_of_integers,
    );
    assert_check(
        "match_with_many_arms",
        &text,
        "main.otk:4006:12: error[E0218] non_exhaustive_match: this `match` has no arm for `Kind.Last`\n",
    );
}

#[test]
fn a_match_on_a_call_without_errors_may_have_an_arm_for_an_error() {
    let mut text = String::from(
        "pub enum SizeError {\n    TooLarge,\n}\n\npub fn size() -> i64 {\n    return 1\n}\n",
    );
    for (name, arms) in [
        ("first", ["Ok(found) => found", "Err(_: SizeError) => 0"]),
        ("second", ["Err(_: SizeError) => 0", "Ok(found) => found"]),
        ("third", ["Ok(found) => found", "_ => 0"]),
    ] {
        let arms = arms.join(",\n        ");
        text.push_str(&format!(
            "\npub fn {name}() -> i64 {{\n    return match try size() {{\n        {arms},\n    }}\n}}\n"
        ));
    }
    assert_check(
        "match_on_a_call_without_errors",
        &text,
        concat!(
            "main.otk:10:18: error[E0404] call_cannot_fail: `size` cannot fail: remove the `try`\n",
            "main.otk:17:18: error[E0404] call_cannot_fail: `size` cannot fail: remove the `try`\n",
            "main.otk:24:18: error[E0404] call_cannot_fail: `size` cannot fail: remove the `try`\n",
        ),
    );
}

#[test]
fn every_pattern_that_an_earlier_one_covers_is_reported() {
    assert_check(
        "covered_patterns",
        concat!(
            "pub enum Shape {\n",
            "    Circle(i64),\n",
            "    Square(i64),\n",
            "    Dot,\n",
            "}\n",
            "\n",
            "pub fn sizes(shape: Shape, size: i64, name: Str) -> i64 {\n",
            "    let first = match shape {\n",
            "        Shape.Circle(width) => width,\n",
            "        Shape.Circle(height) | Shape.Square(width) => width,\n",
            "        Shape.Square(_) => 0,\n",
            "    }\n",
            "    let second = match size {\n",
            "        -1 | - 1 => 0,\n",
            "        0 | -0 => 1,\n",
            "        _ | 2 => 3,\n",
            "        4 => 5,\n",
            "    }\n",
            "    let third = match name {\n",
            "        \"\\$\" => 0,\n",
            "        \"$\" => 1,\n",
            "        _ => 2,\n",
            "    }\n",
            "    return first + second + third\n",
            "}\n",
            "\n",
            "pub fn is_line_end(letter: u8) -> bool {\n",
            "    return match letter {\n",
            "        '\\n' | 10 => true,\n",
            "        'n' | '\\\\' => false,\n",
            "        _ => false,\n",
            "    }\n",
            "}\n",
        ),
        concat!(
            "main.otk:8:17: error[E0218] non_exhaustive_match: this `match` has no arm for `Shape.Dot`\n",
            "main.otk:10:9: error[E0706] unreachable_code: the pattern `Shape.Circle` is never reached: ",
            "a pattern on line 9 matches the same values\n",
            "main.otk:11:9: error[E0706] unreachable_code: the pattern `Shape.Square` is never reached: ",
            "a pattern on line 10 matches the same values\n",
            "main.otk:14:14: error[E0706] unreachable_code: the pattern `- 1` is never reached: ",
            "a pattern on line 14 matches the same values\n",
            "main.otk:15:13: error[E0706] unreachable_code: the pattern `-0` is never reached: ",
            "a pattern on line 15 matches the same values\n",
            "main.otk:16:13: error[E0706] unreachable_code: the pattern `2` is never reached: ",
            "the patterns before it match every value\n",
            "main.otk:21:9: error[E0706] unreachable_code: the pattern `\"$\"` is never reached: ",
            "a pattern on line 20 matches the same values\n",
            "main.otk:29:16: error[E0706] unreachable_code: the pattern `10` is never reached: ",
            "a pattern on line 29 matches the same values\n",
        ),
    );
}

#[test]
fn an_arm_whose_alternatives_bind_different_names_is_reported_once() {
    assert_check(
        "names_of_alternatives",
        concat!(
            "pub enum Value {\n",
            "    Number(i64),\n",
            "    Text(Str),\n",
            "    Pair(i64, Str),\n",
            "    Nothing,\n",
            "}\n",
            "\n",
            "pub fn show(value: Value) {\n",
            "    match value {\n",
            "        Value.Nothing | Value.Number(size) | Value.Pair(width, height) => {\n",
            "            debug(size)\n",
            "            debug(width)\n",
            "            debug(height)\n",
            "        },\n",
            "        Value.Text(_) => {},\n",
            "    }\n",
            "    match value {\n",
            "        Value.Number(first) | Value.Text(first) | Value.Pair(_, first) => debug(first),\n",
            "        Value.Nothing => {},\n",
            "    }\n",
            "    match value {\n",
            "        Value.Pair(size, name) | Value.Text(name) => {\n",
            "            debug(size)\n",
            "            debug(name)\n",
            "        },\n",
            "        _ => {},\n",
            "    }\n",
            "}\n",
        ),
        concat!(
            "main.otk:10:9: error[E0219] invalid_pattern: `Value.Nothing` does not bind `size`, ",
            "and `Value.Number` does: the alternatives of an arm bind the same names\n",
            "main.otk:18:42: error[E0219] invalid_pattern: `first` is `i64` in `Value.Number` ",
            "and `Str` in `Value.Text`: the alternatives of an arm bind a name with one type\n",
            "main.otk:22:34: error[E0219] invalid_pattern: `Value.Text` does not bind `size`, ",
            "and `Value.Pair` does: the alternatives of an arm bind the same names\n",
        ),
    );
}

fn sizes_with(arm: &str) -> String {
    let before = concat!(
        "import std.fs\nimport std.fs.FsError\n\n",
        "pub enum SizeError {\n    Empty,\n}\n\n",
        "@spec(needs: { fs }, fails: { FsError, SizeError })\n",
        "fn size_of(path: Str) -> i64 {\n",
        "    let text = fs.read_text(path)?\n",
        "    if text.len() == 0 {\n        fail SizeError.Empty\n    }\n",
        "    return text.len()\n}\n\n",
        "@spec(needs: { fs })\n",
        "pub fn show(path: Str) {\n",
        "    match try size_of(path) {\n",
        "        Ok(size) => debug(size),\n",
        "        Err(_: FsError) | Err(_: SizeError) => debug(1),\n",
        "    }\n",
        "    match try size_of(path) {\n",
        "        Ok(size) => debug(size),\n",
    );
    format!("{before}        {arm}\n    }}\n}}\n")
}

#[test]
fn a_message_shows_the_pattern_of_an_error_with_its_name_and_its_type() {
    let cases = [
        (
            "Err(_: FsError) | Err(_:  FsError) | Err(_: SizeError) => debug(2),",
            concat!(
                "main.otk:25:27: error[E0706] unreachable_code: ",
                "the pattern `Err(_: FsError)` is never reached: ",
                "a pattern on line 25 matches the same values\n",
            ),
        ),
        (
            "Err(cause: fs.FsError) => debug(cause),\n        Err(cause: fs.FsError) => debug(cause),\n        Err(_: SizeError) => {},",
            concat!(
                "main.otk:26:9: error[E0706] unreachable_code: ",
                "the pattern `Err(cause: fs.FsError)` is never reached: ",
                "a pattern on line 25 matches the same values\n",
            ),
        ),
        (
            "Err(cause: FsError) | Err(cause: SizeError) => debug(cause),",
            concat!(
                "main.otk:25:35: error[E0219] invalid_pattern: ",
                "`cause` is `FsError` in `Err(cause: FsError)` ",
                "and `SizeError` in `Err(cause: SizeError)`: ",
                "the alternatives of an arm bind a name with one type\n",
            ),
        ),
        (
            "Err(_: FsError) | Err(cause: SizeError) => debug(cause),",
            concat!(
                "main.otk:25:9: error[E0219] invalid_pattern: ",
                "`Err(_: FsError)` does not bind `cause`, and `Err(cause: SizeError)` does: ",
                "the alternatives of an arm bind the same names\n",
            ),
        ),
    ];
    for (arm, message) in cases {
        assert_check("patterns_of_errors", &sizes_with(arm), message);
    }
}

#[test]
fn a_match_with_its_own_diagnostic_does_not_end_the_code() {
    let after_a_match = |arms: &str| {
        format!(
            concat!(
                "pub enum Shape {{\n    Circle(i64),\n    Dot,\n}}\n\n",
                "pub fn size_of(shape: Shape, is_known: bool) -> i64 {{\n",
                "    if is_known {{\n        match shape {{\n{}        }}\n    }} else {{\n        return 1\n    }}\n",
                "    return 2\n}}\n",
            ),
            arms
        )
    };
    let cases = [
        (
            "Shape.Circle(size) => return size,",
            "main.otk:8:9: error[E0218] non_exhaustive_match: this `match` has no arm for `Shape.Dot`\n",
        ),
        (
            "Shape.Circle(_) => return 3,\n            Shape.Line => return 4,",
            "main.otk:10:19: error[E0208] unknown_member: the type `Shape` has no variant `Line`\n",
        ),
        (
            "Shape.Circle => return 3,\n            Shape.Dot => return 4,",
            "main.otk:9:19: error[E0216] wrong_argument_count: the variant `Shape.Circle` carries 1 value, not 0\n",
        ),
        (
            "_ => return 3,\n            Shape.Line => return 4,",
            "main.otk:10:19: error[E0208] unknown_member: the type `Shape` has no variant `Line`\n",
        ),
        (
            "_ => return 3,",
            "main.otk:14:5: error[E0706] unreachable_code: this code is never reached: the statement before it never ends\n",
        ),
    ];
    for (arms, message) in cases {
        let text = after_a_match(&format!("            {arms}\n"));
        assert_check("code_after_a_match", &text, message);
    }
}

#[test]
fn a_match_on_an_unknown_value_does_not_end_the_code() {
    assert_check(
        "code_after_a_match_on_an_unknown_value",
        concat!(
            "pub fn first() -> i64 {\n",
            "    match missing {\n        0 => return 1,\n    }\n",
            "    return 2\n}\n\n",
            "pub fn second() -> i64 {\n",
            "    match missing {\n        0 => return 1,\n        _ => return 2,\n    }\n",
            "    return 3\n}\n",
        ),
        concat!(
            "main.otk:2:11: error[E0205] unknown_name: there is no name `missing` here\n",
            "main.otk:9:11: error[E0205] unknown_name: there is no name `missing` here\n",
            "main.otk:13:5: error[E0706] unreachable_code: ",
            "this code is never reached: the statement before it never ends\n",
        ),
    );
}

#[test]
fn an_incomplete_match_in_a_branch_does_not_change_the_type_of_the_value() {
    let text = concat!(
        "pub fn first(done: bool, count: Option<i64>, size: u64) -> u64 {\n",
        "    let small = match count {\n",
        "        Some(_) => {\n",
        "            match done {\n                true => return size,\n            }\n",
        "            size\n        },\n",
        "        None => 42,\n    }\n",
        "    let large = if done {\n",
        "        match done {\n            false => return size,\n        }\n",
        "        let _ = size\n    } else {\n        size\n    }\n",
        "    return small + large\n}\n",
    );
    let message = "error[E0218] non_exhaustive_match: this `match` has no arm for";
    assert_check(
        "incomplete_match_in_a_branch",
        text,
        &format!("main.otk:4:13: {message} `false`\nmain.otk:12:9: {message} `true`\n"),
    );
}

#[test]
fn an_incomplete_match_does_not_ask_for_a_return_after_it() {
    for after_the_match in ["", "    debug(done)\n", "    let _ = done\n"] {
        assert_check(
            "incomplete_match_without_a_return_after_it",
            &format!(
                "pub fn first(done: bool) -> i64 {{\n    match done {{\n        true => return 1,\n    }}\n{after_the_match}}}\n"
            ),
            "main.otk:2:5: error[E0218] non_exhaustive_match: this `match` has no arm for `false`\n",
        );
    }
}

#[test]
fn a_call_of_a_method_with_an_unknown_self_is_no_second_error() {
    assert_check(
        "methods_with_an_unknown_self",
        concat!(
            "pub struct Token {\n    width: i64,\n}\n\n",
            "fn half(self: Tokn, size: i64) -> i64 {\n    debug(self)\n    return size\n",
            "}\n\n",
            "fn width(self: Tokn) -> i64 {\n    debug(self)\n    return 1\n}\n\n",
            "pub struct Name {\n    text: Str,\n}\n\n",
            "pub fn depth(self: Name) -> i64 {\n    return self.text.len()\n}\n\n",
            "pub fn sizes(token: Token, text: Str) -> Str {\n",
            "    let half = token.half()\n    let width = token.width()\n",
            "    debug(token.width.len())\n    debug(token.half)\n",
            "    debug(token.third())\n    debug(token.depth())\n    debug(text.half())\n",
            "    return half + width\n}\n",
        ),
        concat!(
            "main.otk:5:15: error[E0206] unknown_type: there is no type `Tokn`\n",
            "main.otk:10:16: error[E0206] unknown_type: there is no type `Tokn`\n",
            "main.otk:26:23: error[E0208] unknown_member: the type `i64` has no method `len`\n",
            "main.otk:27:17: error[E0208] unknown_member: the type `Token` has no field `half`\n",
            "main.otk:28:17: error[E0208] unknown_member: the type `Token` has no method `third`\n",
            "main.otk:29:17: error[E0208] unknown_member: the type `Token` has no method `depth`\n",
            "main.otk:30:16: error[E0208] unknown_member: the type `Str` has no method `half`\n",
        ),
    );
}

#[test]
fn a_method_with_an_unknown_self_is_known_in_other_modules_and_counts_as_called() {
    let two_methods = concat!(
        "pub struct Shape {\n    sides: i64,\n}\n\n",
        "pub fn width(self: Shpe) -> i64 {\n    debug(self)\n    return 1\n}\n\n",
        "fn height(self: Shpe) -> i64 {\n    debug(self)\n    return 1\n}\n",
    );
    assert_check_of(
        "method_with_an_unknown_self_of_another_module",
        &[
            (
                "main.otk",
                concat!(
                    "import shapes\n\n",
                    "pub fn size(shape: shapes.Shape) -> Str {\n",
                    "    return [shape.width(), shape.height(2), shape.depth()]\n}\n",
                ),
            ),
            ("shapes.otk", two_methods),
        ],
        concat!(
            "main.otk:4:51: error[E0208] unknown_member: the type `Shape` has no method `depth`\n",
            "shapes.otk:5:20: error[E0206] unknown_type: there is no type `Shpe`\n",
            "shapes.otk:10:17: error[E0206] unknown_type: there is no type `Shpe`\n",
        ),
    );
    assert_check_of(
        "called_method_with_an_unknown_self",
        &[
            (
                "main.otk",
                concat!(
                    "import shapes\n\n",
                    "pub struct Token {\n    width: i64,\n}\n\n",
                    "fn half(self: shapes.Token) -> i64 {\n    debug(self)\n    return 1\n}\n\n",
                    "fn third(self: shapes.Token) -> i64 {\n    debug(self)\n    return 1\n}\n\n",
                    "pub fn double(token: Token) -> i64 {\n",
                    "    return token.half() + token.width\n}\n",
                ),
            ),
            ("shapes.otk", "pub fn first( {\n}\n"),
        ],
        concat!(
            "main.otk:12:4: error[E0703] unused_name: the method `third` is never called; ",
            "one that other modules call is declared with `pub`\n",
            "shapes.otk:1:15: error[E0101] unexpected_token: expected a parameter name, found `{`\n",
        ),
    );
}

#[test]
fn an_operator_with_a_wrong_operand_has_no_known_type() {
    assert_check(
        "operators_with_a_wrong_operand",
        concat!(
            "pub struct Token {\n    width: i64,\n}\n\n",
            "pub fn answers(size: i64, name: Str, is_open: bool, token: Token) -> i64 {\n",
            "    let first: i64 = !size\n    let second: i64 = is_open || size\n",
            "    let third: i64 = size && is_open\n    let fourth: i64 = size == name\n",
            "    let fifth: i64 = 1 != name\n    let sixth: i64 = token < token\n",
            "    let seventh: i64 = missing > 1\n    let eighth: i64 = !missing\n",
            "    let ninth: Str = 1 - name\n    let tenth: i64 = 300 == 300 && is_open\n",
            "    for step in 1..name {\n        debug(step.len())\n    }\n",
            "    debug([first, second, third, fourth, fifth, sixth, seventh, eighth, tenth])\n",
            "    debug(ninth)\n    return !!size + 1\n}\n",
        ),
        concat!(
            "main.otk:6:23: error[E0209] type_mismatch: expected `bool`, found `i64`\n",
            "main.otk:7:34: error[E0209] type_mismatch: expected `bool`, found `i64`\n",
            "main.otk:8:22: error[E0209] type_mismatch: expected `bool`, found `i64`\n",
            "main.otk:9:31: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:10:27: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:11:22: error[E0213] undefined_operation: `<` is not defined for `Token`\n",
            "main.otk:12:24: error[E0205] unknown_name: there is no name `missing` here\n",
            "main.otk:13:24: error[E0205] unknown_name: there is no name `missing` here\n",
            "main.otk:14:26: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:15:22: error[E0209] type_mismatch: expected `i64`, found `bool`\n",
            "main.otk:16:20: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:21:14: error[E0209] type_mismatch: expected `bool`, found `i64`\n",
        ),
    );
}

#[test]
fn an_answer_about_a_value_that_never_exists_keeps_its_type() {
    assert_check(
        "answers_about_values_that_never_exist",
        concat!(
            "pub fn first() -> i64 {\n    let answer = panic(\"a\") == panic(\"b\")\n",
            "    return answer\n}\n\n",
            "pub fn second() -> i64 {\n    let value = [panic(\"a\")]\n",
            "    return value[0] == 1\n}\n\n",
            "pub fn third() -> i64 {\n    return panic(\"a\").size() && true\n}\n\n",
            "pub fn fourth() -> i64 {\n    return Some(panic(\"a\")).unwrap() == 1\n}\n\n",
            "pub fn fifth() -> i64 {\n    return -panic(\"a\") == 1\n}\n\n",
            "pub fn sixth(size: i64) -> i64 {\n    return !size\n}\n",
        ),
        concat!(
            "main.otk:3:12: error[E0209] type_mismatch: expected `i64`, found `bool`\n",
            "main.otk:8:12: error[E0209] type_mismatch: expected `i64`, found `bool`\n",
            "main.otk:12:12: error[E0209] type_mismatch: expected `i64`, found `bool`\n",
            "main.otk:16:12: error[E0209] type_mismatch: expected `i64`, found `bool`\n",
            "main.otk:20:12: error[E0209] type_mismatch: expected `i64`, found `bool`\n",
            "main.otk:24:13: error[E0209] type_mismatch: expected `bool`, found `i64`\n",
        ),
    );
}

#[test]
fn a_missing_arm_may_give_the_type_that_no_other_arm_gives() {
    assert_check(
        "missing_arms_that_give_the_type",
        concat!(
            "import std.fs\nimport std.fs.FsError\n\npub enum Shape {\n    Circle(i64),\n",
            "    Dot,\n}\n\n",
            "@spec(needs: { fs })\n",
            "pub fn show(name: Str, size: Option<i64>, path: Str) {\n",
            "    let first = match name {\n        \"a\" => [],\n        \"b\" => [],\n",
            "    }\n    let second = match size {\n        Some(_) => Some([]),\n    }\n",
            "    let third = match size {\n        Some(_) => {\n",
            "            let inner = []\n            debug(inner)\n            None\n",
            "        },\n    }\n    let fourth = match try fs.read_text(path) {\n",
            "        Err(_: FsError) => [],\n    }\n    let fifth = match size {\n",
            "        Some(_) => 1,\n    }\n    debug(first)\n    debug(second)\n",
            "    debug(third)\n    debug(fourth)\n    debug(fifth + \"a\")\n}\n",
        ),
        concat!(
            "main.otk:11:17: error[E0218] non_exhaustive_match: ",
            "this `match` needs an arm `_`: its arms do not name every value of `Str`\n",
            "main.otk:15:18: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `None`\n",
            "main.otk:18:17: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `None`\n",
            "main.otk:20:25: error[E0212] type_not_inferred: ",
            "nothing gives the type of this empty vector: write it, as in `let names: ",
            "Vec<Str> = []`\n",
            "main.otk:25:18: error[E0218] non_exhaustive_match: this `match` has no arm for `Ok`\n",
            "main.otk:28:17: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `None`\n",
            "main.otk:35:19: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
        ),
    );
}

#[test]
fn only_a_missing_arm_lifts_the_question_for_a_type() {
    assert_check(
        "wrong_and_missing_arms_without_a_type",
        concat!(
            "pub enum Shape {\n    Circle(i64),\n    Dot,\n}\n\n",
            "pub fn show(shape: Shape, size: Option<i64>, other: Option<i64>) {\n",
            "    let first = match shape {\n        Shape.Circel(_) => [],\n",
            "        Shape.Dot => [],\n    }\n    let second = match size {\n",
            "        Some(_) => match other {\n            None => [],\n        },\n",
            "        None => [],\n    }\n    let third = match size {\n",
            "        Some(_) => match other {\n            Some(_) => None,\n",
            "            None => None,\n        },\n        None => None,\n    }\n",
            "    let fourth = match missing {\n        0 => [],\n    }\n",
            "    debug(first)\n    debug(second)\n    debug(third)\n    debug(fourth)\n}\n",
        ),
        concat!(
            "main.otk:8:15: error[E0208] unknown_member: the type `Shape` has no variant `Circel`\n",
            "main.otk:8:28: error[E0212] type_not_inferred: ",
            "nothing gives the type of this empty vector: write it, as in `let names: ",
            "Vec<Str> = []`\n",
            "main.otk:12:20: error[E0218] non_exhaustive_match: ",
            "this `match` has no arm for `Some`\n",
            "main.otk:19:24: error[E0212] type_not_inferred: ",
            "nothing gives the type of this `None`: write it, as in `let size: ",
            "Option<i64> = None`\n",
            "main.otk:24:24: error[E0205] unknown_name: there is no name `missing` here\n",
            "main.otk:25:14: error[E0212] type_not_inferred: ",
            "nothing gives the type of this empty vector: write it, as in `let names: ",
            "Vec<Str> = []`\n",
        ),
    );
}

#[test]
fn a_missing_arm_lifts_the_question_only_in_its_own_match() {
    assert_check(
        "missing_arm_in_another_match",
        concat!(
            "pub fn show(size: Option<i64>, other: Option<i64>, is_open: bool) {\n",
            "    let first = match size {\n        None => [],\n",
            "        Some(_) => match other {\n            None => [],\n        },\n",
            "    }\n    let second = if is_open {\n        match other {\n",
            "            None => [],\n        }\n    } else {\n        []\n    }\n",
            "    debug(first)\n    debug(second)\n}\n",
        ),
        concat!(
            "main.otk:3:17: error[E0212] type_not_inferred: ",
            "nothing gives the type of this empty vector: write it, as in `let names: ",
            "Vec<Str> = []`\n",
            "main.otk:4:20: error[E0218] non_exhaustive_match: this `match` has no arm for `Some`\n",
            "main.otk:9:9: error[E0218] non_exhaustive_match: this `match` has no arm for `Some`\n",
        ),
    );
}

#[test]
fn a_type_that_no_other_value_shares_is_reported_once_with_its_place() {
    assert_check(
        "type_that_nobody_shares",
        concat!(
            "pub fn show(size: i64) {\n    debug([\"one\", size, size])\n",
            "    debug(if size > 1 { \"one\" } else if size > 0 { size } else { size })\n",
            "    debug(match size {\n        0 => \"one\",\n        1 => size,\n",
            "        _ => size,\n    })\n    debug([1, \"one\", \"two\"])\n",
            "    debug([1, [2], \"one\"])\n    match size {\n",
            "        \"one\" => debug(1),\n        \"two\" => debug(2),\n",
            "        _ => debug(3),\n    }\n}\n",
        ),
        concat!(
            "main.otk:2:19: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 2:12\n",
            "main.otk:3:52: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 3:25\n",
            "main.otk:6:14: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 5:14\n",
            "main.otk:9:15: error[E0209] type_mismatch: ",
            "expected `i64`, found `Str`; the type comes from the value at 9:12\n",
            "main.otk:10:15: error[E0209] type_mismatch: ",
            "expected `i64`, found `Vec<i64>`; the type comes from the value at 10:12\n",
            "main.otk:12:9: error[E0209] type_mismatch: ",
            "expected `i64`, found `Str`; the type comes from the value at 11:11\n",
        ),
    );
}

#[test]
fn two_values_of_different_types_are_reported_with_the_place_of_the_first() {
    assert_check(
        "two_values_of_different_types",
        concat!(
            "pub fn show(size: i64) {\n    debug([\"one\", size])\n",
            "    debug([1, \"one\"])\n    debug(if size > 1 { \"one\" } else { size })\n",
            "    debug(match size {\n        0 => \"one\",\n        _ => {\n",
            "            size\n        }\n    })\n    match size {\n",
            "        \"one\" => debug(1),\n        _ => debug(3),\n    }\n}\n",
        ),
        concat!(
            "main.otk:2:19: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 2:12\n",
            "main.otk:3:15: error[E0209] type_mismatch: ",
            "expected `i64`, found `Str`; the type comes from the value at 3:12\n",
            "main.otk:4:40: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 4:25\n",
            "main.otk:8:13: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 6:14\n",
            "main.otk:12:9: error[E0209] type_mismatch: ",
            "expected `i64`, found `Str`; the type comes from the value at 11:11\n",
        ),
    );
}

#[test]
fn one_value_that_shares_the_type_brings_every_wrong_place_back() {
    assert_check(
        "shared_type",
        concat!(
            "pub fn show(size: i64, name: Str) {\n",
            "    debug([\"one\", size, name, size])\n",
            "    debug(if size > 1 { size } else if size > 2 { name } else if size > 3 { name } else { size })\n",
            "    debug(if size > 1 { 1 } else if size > 2 { name } else if size > 3 { name } else { 2 })\n",
            "    debug(match size {\n        0 => \"one\",\n        1 => size,\n",
            "        2 => size,\n        _ => \"two\",\n    })\n",
            "    debug([1, \"one\", 2, \"two\"])\n    match size {\n",
            "        \"one\" => debug(1),\n        \"two\" => debug(2),\n",
            "        1 => debug(3),\n        _ => debug(4),\n    }\n    match size {\n",
            "        \"one\" => debug(1),\n        \"two\" => debug(2),\n",
            "        -1 => debug(3),\n        _ => debug(4),\n    }\n}\n",
        ),
        concat!(
            "main.otk:2:19: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:2:31: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:3:51: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:3:77: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:4:48: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:4:74: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:7:14: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:8:14: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:11:15: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:11:25: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:13:9: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:14:9: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:19:9: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:20:9: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
        ),
    );
}

#[test]
fn a_type_goes_down_into_vectors_and_options_with_the_place_of_its_giver() {
    assert_check(
        "type_inside_vectors_and_options",
        concat!(
            "pub fn show(size: i64, names: Vec<Str>) {\n",
            "    debug([[\"one\"], [size], [size]])\n",
            "    debug([Some(\"one\"), Some(size), Some(size)])\n",
            "    debug([[1], [2], [\"one\"]])\n",
            "    debug([[[size]], [[\"one\", \"two\"]], [[\"three\"]]])\n",
            "    debug([[\"one\"], [size, size]])\n",
            "    debug([[\"one\"], [size], [size], names])\n",
            "    debug([Some(\"one\"), Some(size), Some(\"two\"), Some(size)])\n",
            "    debug([[\"one\"], [size, \"two\", size]])\n}\n",
        ),
        concat!(
            "main.otk:2:22: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 2:12\n",
            "main.otk:3:30: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 3:12\n",
            "main.otk:4:13: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 4:22\n",
            "main.otk:5:24: error[E0209] type_mismatch: ",
            "expected `i64`, found `Str`; the type comes from the value at 5:12\n",
            "main.otk:6:22: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 6:12\n",
            "main.otk:7:22: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:7:30: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:8:30: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:8:55: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:9:22: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:9:35: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
        ),
    );
}

#[test]
fn a_value_without_a_type_of_its_own_gives_none_to_the_others() {
    assert_check(
        "values_that_give_no_type",
        concat!(
            "pub fn show(size: i64) {\n    debug([None, Some(size), Some(\"one\")])\n",
            "    debug([[], [size], [\"one\"]])\n",
            "    debug(if size > 1 { None } else if size > 0 { Some(size) } else { Some(\"one\") })\n",
            "    debug(match size {\n        0 => [],\n        1 => [size],\n",
            "        _ => [\"one\"],\n    })\n}\n",
        ),
        concat!(
            "main.otk:2:35: error[E0209] type_mismatch: ",
            "expected `i64`, found `Str`; the type comes from the value at 2:18\n",
            "main.otk:3:25: error[E0209] type_mismatch: ",
            "expected `i64`, found `Str`; the type comes from the value at 3:16\n",
            "main.otk:4:76: error[E0209] type_mismatch: ",
            "expected `i64`, found `Str`; the type comes from the value at 4:51\n",
            "main.otk:8:15: error[E0209] type_mismatch: ",
            "expected `i64`, found `Str`; the type comes from the value at 7:14\n",
        ),
    );
}

#[test]
fn a_value_without_a_type_of_its_own_shares_nothing() {
    assert_check(
        "values_without_a_type_of_their_own",
        concat!(
            "pub fn show(size: i64, wide: bool) -> i64 {\n",
            "    debug([Some(\"one\"), None, Some(size), None, Some(size)])\n",
            "    debug([[\"one\"], [], ([]), [size], [size]])\n",
            "    debug([Some([\"one\"]), Some([]), Some([size]), Some([size])])\n",
            "    debug([[\"one\"], if wide { [] } else { [] }, match size { _ => [] }, [size], [size]])\n",
            "    debug(match size {\n        0 => \"one\",\n        1 => return 1,\n",
            "        2 => size,\n        3 => panic(\"three\"),\n        _ => size,\n",
            "    })\n    return 2\n}\n\n",
            "pub fn unknown_values(size: i64) {\n    let nobody = [missing]\n",
            "    debug([\"one\", nobody[0], size, size])\n",
            "    debug([[\"one\"], nobody, [size], [size]])\n    match size {\n",
            "        \"one\" | \"two\" => debug(1),\n        _ => debug(2),\n    }\n}\n",
        ),
        concat!(
            "main.otk:2:36: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 2:12\n",
            "main.otk:3:32: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 3:12\n",
            "main.otk:4:43: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 4:12\n",
            "main.otk:5:74: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 5:12\n",
            "main.otk:9:14: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 7:14\n",
            "main.otk:17:19: error[E0205] unknown_name: there is no name `missing` here\n",
            "main.otk:18:30: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 18:12\n",
            "main.otk:19:30: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 19:12\n",
            "main.otk:21:9: error[E0209] type_mismatch: ",
            "expected `i64`, found `Str`; the type comes from the value at 20:11\n",
        ),
    );
}

#[test]
fn an_integer_literal_beside_a_fraction_is_reported_at_every_place() {
    assert_check(
        "integer_literals_beside_a_fraction",
        concat!(
            "pub fn show(ratio: f64, size: i64) {\n    debug([1, 2, ratio])\n",
            "    debug([ratio, -1, (2), 1 + 2])\n",
            "    debug([ratio, if size > 1 { 1 } else { 2 }])\n",
            "    debug([Some(ratio), Some(1), Some(2)])\n",
            "    debug([ratio, 1, 2, size, size])\n",
            "    debug([ratio, 1, 2.5, size, size])\n    match ratio {\n",
            "        1 => debug(1),\n        2 => debug(2),\n        _ => debug(3),\n",
            "    }\n}\n",
        ),
        concat!(
            "main.otk:2:12: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:2:15: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:3:19: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:3:24: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:3:28: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:4:33: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:4:44: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:5:30: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:5:39: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:6:19: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:6:22: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:6:25: error[E0209] type_mismatch: ",
            "expected `f64`, found `i64`; the type comes from the value at 6:12\n",
            "main.otk:7:19: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:7:27: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:7:33: error[E0209] type_mismatch: expected `f64`, found `i64`\n",
            "main.otk:9:9: error[E0209] type_mismatch: ",
            "expected `f64`, found `i64`; the type comes from the value at 8:11\n",
        ),
    );
}

#[test]
fn a_variable_of_a_wrong_type_is_reported_at_every_use() {
    assert_check(
        "uses_of_a_wrong_variable",
        concat!(
            "pub fn width_of(size: i64) -> i64 {\n    let width = \"wide\"\n",
            "    if size == 0 {\n        return width\n    }\n",
            "    return size + width\n}\n\n",
            "pub fn height_of(size: Option<u8>) -> u8 {\n",
            "    let height = match size {\n        _ => 1,\n    }\n",
            "    debug(height == size.unwrap())\n    return height\n}\n",
        ),
        concat!(
            "main.otk:4:16: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:6:19: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:13:21: error[E0209] type_mismatch: expected `i64`, found `u8`\n",
            "main.otk:14:12: error[E0209] type_mismatch: expected `u8`, found `i64`\n",
        ),
    );
}

#[test]
fn a_written_type_is_reported_at_every_wrong_place() {
    assert_check(
        "written_type_of_several_values",
        concat!(
            "struct Names {\n    names: Vec<Str>,\n}\n\n",
            "fn take(names: Vec<Str>) -> Vec<Str> {\n    return names\n}\n\n",
            "pub fn show(size: i64) -> Vec<Str> {\n",
            "    let names: Vec<Str> = [size, size]\n",
            "    let label: Str = if size > 1 { size } else { size }\n",
            "    let word: Str = match size {\n        0 => size,\n        _ => size,\n",
            "    }\n    let words: Vec<Str> = [1, \"one\", 2]\n",
            "    debug(take([size, size]))\n    debug(Names { names: [size, size] })\n",
            "    debug([names, words, [label, word]])\n    return [size, size]\n}\n",
        ),
        concat!(
            "main.otk:10:28: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:10:34: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:11:36: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:11:50: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:13:14: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:14:14: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:16:28: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:16:38: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:17:17: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:17:23: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:18:27: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:18:33: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:20:13: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:20:19: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
        ),
    );
}

#[test]
fn the_value_after_match_gives_the_type_of_its_patterns() {
    assert_check(
        "type_of_the_value_after_match",
        concat!(
            "enum Shade {\n    Dark,\n    Light,\n}\n\nenum Tone {\n    Warm,\n",
            "    Named(Str),\n}\n\n",
            "pub fn show(shade: Shade, size: i64, name: Option<i64>) {\n",
            "    match shade {\n        Tone.Warm => debug(1),\n",
            "        Tone.Named(tone: Str) => debug(tone),\n    }\n    match shade {\n",
            "        Shade.Grey => debug(1),\n        Tone.Warm => debug(2),\n",
            "        Tone.Named(tone) => debug(tone),\n    }\n    match size {\n",
            "        Some(found) => debug(found),\n        None => debug(2),\n    }\n",
            "    match size {\n        \"one\" => debug(1),\n",
            "        Ok(found) => debug(found),\n        Err(error) => debug(error),\n",
            "    }\n    match name {\n        1 => debug(1),\n        2 => debug(1),\n",
            "        Some(found) => debug(found),\n        None => debug(2),\n    }\n}\n",
        ),
        concat!(
            "main.otk:13:9: error[E0209] type_mismatch: ",
            "expected `Shade`, found `Tone`; the type comes from the value at 12:11\n",
            "main.otk:17:15: error[E0208] unknown_member: the type `Shade` has no variant `Grey`\n",
            "main.otk:18:9: error[E0209] type_mismatch: expected `Shade`, found `Tone`\n",
            "main.otk:19:9: error[E0209] type_mismatch: expected `Shade`, found `Tone`\n",
            "main.otk:22:9: error[E0209] type_mismatch: ",
            "`Some` is a variant of an `Option`, and the matched value is `i64`\n",
            "main.otk:26:9: error[E0209] type_mismatch: ",
            "expected `i64`, found `Str`; the type comes from the value at 25:11\n",
            "main.otk:31:9: error[E0209] type_mismatch: expected `Option<i64>`, found `i64`\n",
            "main.otk:32:9: error[E0209] type_mismatch: expected `Option<i64>`, found `i64`\n",
        ),
    );
}

#[test]
fn a_pattern_without_a_report_of_its_own_is_still_wrong() {
    assert_check(
        "pattern_without_a_report",
        concat!(
            "pub fn show(size: i64, flag: bool) {\n    match size {\n",
            "        \"one\" => debug(1),\n        \"two\" => debug(2),\n    }\n",
            "    match size {\n        \"one\" => debug(1),\n",
            "        \"one\" => debug(2),\n        _ => debug(3),\n    }\n",
            "    match flag {\n        None => debug(1),\n        None => debug(2),\n",
            "        true => debug(3),\n        true => debug(4),\n    }\n}\n",
        ),
        concat!(
            "main.otk:3:9: error[E0209] type_mismatch: ",
            "expected `i64`, found `Str`; the type comes from the value at 2:11\n",
            "main.otk:7:9: error[E0209] type_mismatch: ",
            "expected `i64`, found `Str`; the type comes from the value at 6:11\n",
            "main.otk:12:9: error[E0209] type_mismatch: ",
            "`None` is a variant of an `Option`, and the matched value is `bool`\n",
            "main.otk:13:9: error[E0209] type_mismatch: ",
            "`None` is a variant of an `Option`, and the matched value is `bool`\n",
            "main.otk:15:9: error[E0706] unreachable_code: ",
            "the pattern `true` is never reached: a pattern on line 14 matches the same values\n",
        ),
    );
}

#[test]
fn a_place_without_a_value_is_reported_by_itself() {
    assert_check(
        "places_without_a_value",
        concat!(
            "pub fn show(size: i64) {\n    debug([\"one\", debug(1), debug(2)])\n",
            "    debug([\"one\", size, debug(1), size])\n    let label = if size > 1 {\n",
            "        \"one\"\n    } else if size > 2 {\n        let other = 1\n",
            "    } else {\n        size\n    }\n    let word = if size > 1 {\n",
            "        \"one\"\n    } else if size > 2 {\n        size\n    }\n",
            "    debug(label)\n    debug(word)\n}\n",
        ),
        concat!(
            "main.otk:2:19: error[E0209] type_mismatch: expected `Str`, found no value\n",
            "main.otk:2:29: error[E0209] type_mismatch: expected `Str`, found no value\n",
            "main.otk:3:19: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 3:12\n",
            "main.otk:3:25: error[E0209] type_mismatch: expected `Str`, found no value\n",
            "main.otk:8:5: error[E0209] type_mismatch: ",
            "expected a value of `Str` at the end of this block, found none\n",
            "main.otk:9:9: error[E0209] type_mismatch: ",
            "expected `Str`, found `i64`; the type comes from the value at 5:9\n",
            "main.otk:13:12: error[E0209] type_mismatch: ",
            "expected a value, and an `if` without `else` has none\n",
        ),
    );
}

#[test]
fn a_bare_call_whose_result_shares_the_type_keeps_its_own_report() {
    assert_check(
        "shared_type_of_a_bare_call",
        concat!(
            "enum Shade {\n    Dark,\n}\n\n",
            "@spec(\n    fails: {Shade},\n",
            ")\n",
            "fn read(size: i64) -> Str {\n    if size > 1 {\n        fail Shade.Dark\n",
            "    }\n    return \"one\"\n}\n\n",
            "pub fn show(size: i64) {\n    let name = read(size)\n",
            "    debug([\"one\", size, size, name])\n}\n",
        ),
        concat!(
            "main.otk:16:16: error[E0402] error_not_handled: ",
            "`read` can fail with `Shade`: pass the error on with `read(...)?` or look ",
            "at it with `match try read(...)`\n",
            "main.otk:17:19: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:17:25: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
        ),
    );
}

#[test]
fn a_value_of_an_unknown_type_asks_nothing_of_the_others() {
    assert_check(
        "values_beside_an_unknown_type",
        concat!(
            "fn count() -> i64 {\n    return 1\n}\n\n",
            "pub fn unknown(size: i64) {\n    debug([missing, if size > 1 { size }])\n",
            "    debug([missing, \"one\", size])\n}\n\n",
            "pub fn marked(size: i64) {\n    debug([try count(), size])\n}\n",
        ),
        concat!(
            "main.otk:6:12: error[E0205] unknown_name: there is no name `missing` here\n",
            "main.otk:7:12: error[E0205] unknown_name: there is no name `missing` here\n",
            "main.otk:11:12: error[E0404] call_cannot_fail: `count` cannot fail: remove the `try`\n",
        ),
    );
}

#[test]
fn every_condition_of_a_chain_is_checked() {
    assert_check(
        "conditions_of_a_chain",
        concat!(
            "pub fn chain(size: i64) {\n",
            "    debug(if size > 1 { 1 } else if size { 2 } else if \"one\" { 3 } else { 4 })\n",
            "}\n",
        ),
        concat!(
            "main.otk:2:37: error[E0209] type_mismatch: expected `bool`, found `i64`\n",
            "main.otk:2:56: error[E0209] type_mismatch: expected `bool`, found `Str`\n",
        ),
    );
}

mod checked_program;
mod conformance_suite;
mod otk0_command;
mod source_directory;

use checked_program::assert_check;
use conformance_suite::assert_suite_passes;
use otk0_command::{assert_output, run_in};
use source_directory::directory_with;

const NOT_USED: &str = "is never used; a name that is not needed is written `_`";

#[test]
fn every_wrong_name_gives_its_one_diagnostic() {
    assert_suite_passes(&["tests/compile-fail/names"]);
}

#[test]
fn right_names_give_none() {
    assert_suite_passes(&["tests/check-pass/names"]);
}

#[test]
fn a_misspelled_variable_gives_one_diagnostic_and_not_two() {
    assert_check(
        "misspelled_variable",
        "pub fn f(size: i64) -> i64 {\n    let area = size\n    return aera\n}\n",
        "main.otk:3:12: error[E0205] unknown_name: there is no name `aera` here\n",
    );
}

#[test]
fn an_error_hides_the_unused_names_of_its_declaration_only() {
    let text = concat!(
        "fn f(a: i64) -> i64 {\n    let b = 1\n    return c\n}\n\n",
        "pub fn g(d: i64) -> i64 {\n    let e = 1\n    return f(1)\n}\n",
    );
    let expected = format!(
        concat!(
            "main.otk:3:12: error[E0205] unknown_name: there is no name `c` here\n",
            "main.otk:6:10: error[E0703] unused_name: the parameter `d` {0}\n",
            "main.otk:7:9: error[E0703] unused_name: the variable `e` {0}\n",
        ),
        NOT_USED
    );
    assert_check("unused_beside_an_error", text, &expected);
}

#[test]
fn an_error_anywhere_in_a_file_hides_its_unused_imports() {
    assert_check(
        "unused_import_beside_an_error",
        "import std.fs\n\npub fn f() -> i64 {\n    return a\n}\n",
        "main.otk:4:12: error[E0205] unknown_name: there is no name `a` here\n",
    );
    assert_check(
        "unused_import_beside_a_wrong_import",
        "import absent\nimport std.fs\n",
        "main.otk:1:8: error[E0201] unknown_module: there is no module `absent`: no file `absent.otk`\n",
    );
}

#[test]
fn unused_names_do_not_hide_each_other() {
    let expected = format!(
        concat!(
            "main.otk:1:12: error[E0703] unused_name: the import `fs` is never used\n",
            "  fix: delete line 1 `import std.fs`\n",
            "main.otk:2:12: error[E0703] unused_name: the import `io` is never used\n",
            "  fix: delete line 2 `import std.io`\n",
            "main.otk:4:10: error[E0703] unused_name: the parameter `a` {0}\n",
            "main.otk:5:9: error[E0703] unused_name: the variable `b` {0}\n",
        ),
        NOT_USED
    );
    assert_check(
        "several_unused_names",
        "import std.fs\nimport std.io\n\npub fn f(a: i64) {\n    let b = 1\n}\n",
        &expected,
    );
}

#[test]
fn an_error_in_one_module_does_not_hide_unused_imports_of_another() {
    let directory = directory_with(
        "unused_imports_of_two_modules",
        &[
            ("main.otk", "import std.fs\n\npub fn f() {}\n"),
            (
                "other.otk",
                "import std.fs\n\npub fn f() -> i64 {\n    return a\n}\n",
            ),
        ],
    );
    let expected = concat!(
        "./main.otk:1:12: error[E0703] unused_name: the import `fs` is never used\n",
        "  fix: delete line 1 `import std.fs`\n",
        "./other.otk:4:12: error[E0205] unknown_name: there is no name `a` here\n",
    );
    assert_output(&run_in(&directory, &["check", "."]), 1, "", expected);
}

#[test]
fn names_from_a_wrong_import_are_not_reported_again() {
    let text = concat!(
        "import absent\nimport absent.Token\nimport std.fs.Missing\n\n",
        "pub fn f(a: absent.Name, b: Token) -> Missing {\n",
        "    let c = absent.g(a, Token.Kind)\n",
        "    return match c {\n",
        "        absent.Name.First(d) => Missing { size: d },\n",
        "        Token.Second => b,\n",
        "        Missing.Third => Missing.new(\"${absent.LIMIT}\"),\n",
        "    }\n}\n",
    );
    let expected = concat!(
        "main.otk:1:8: error[E0201] unknown_module: there is no module `absent`: no file `absent.otk`\n",
        "main.otk:3:15: error[E0202] unknown_imported_type: module `std.fs` has no type `Missing`\n",
    );
    assert_check("names_from_a_wrong_import", text, expected);
}

#[test]
fn names_from_a_module_that_does_not_parse_are_not_reported() {
    let directory = directory_with(
        "names_from_a_broken_module",
        &[
            (
                "main.otk",
                concat!(
                    "import broken\nimport broken.Token\n\n",
                    "pub fn f(a: broken.Name) -> Token {\n",
                    "    return broken.g(a, broken.LIMIT)\n}\n",
                ),
            ),
            ("broken.otk", "struct\n"),
        ],
    );
    let expected = "./broken.otk:1:7: error[E0101] unexpected_token: expected a struct name, found the end of the line\n";
    assert_output(&run_in(&directory, &["check", "."]), 1, "", expected);
}

#[test]
fn a_name_declared_twice_is_reported_where_it_is_repeated_and_nowhere_else() {
    let text = concat!(
        "pub enum Shape {\n    Circle,\n}\n\n",
        "pub struct Shape {\n    size: i64,\n}\n\n",
        "pub fn f(a: Shape) -> Shape {\n",
        "    return match a {\n",
        "        Shape.Circle => Shape { size: 1 },\n",
        "        Shape.Square => Shape { width: 1 },\n",
        "    }\n}\n",
    );
    assert_check(
        "type_declared_twice",
        text,
        "main.otk:5:12: error[E0204] duplicate_name: `Shape` is already declared as a type on line 1\n",
    );
}

#[test]
fn a_wrong_name_is_reported_at_its_declaration_and_not_at_its_uses() {
    let text = concat!(
        "const maxSize: i64 = 3\n\n",
        "pub fn f(someSize: i64) -> i64 {\n",
        "    let nextSize = someSize + maxSize\n",
        "    return nextSize + someSize\n}\n",
    );
    let lowercase = "write it in lowercase letters, digits and `_`, such as `port_text`";
    let expected = format!(
        concat!(
            "main.otk:1:7: error[E0701] invalid_name: `maxSize` is not a name for a constant: ",
            "write it in capital letters, digits and `_`, at least two characters, such as `MAX_DEPTH`\n",
            "main.otk:3:10: error[E0701] invalid_name: `someSize` is not a name for a parameter: {0}\n",
            "main.otk:4:9: error[E0701] invalid_name: `nextSize` is not a name for a variable: {0}\n",
        ),
        lowercase
    );
    assert_check("wrong_names_with_uses", text, &expected);
}

#[test]
fn a_module_path_with_a_wrong_name_is_shown_with_its_wrong_part() {
    let directory = directory_with(
        "wrong_module_paths",
        &[
            ("right/a-b.otk", "pub fn f() {}\n"),
            ("two.dots.otk", "pub fn f() {}\n"),
            ("u8/lexer.otk", "pub fn f() {}\n"),
        ],
    );
    let rule = "is not a name for a module: write it in lowercase letters, digits and `_`, such as `port_text`";
    let expected = format!(
        concat!(
            "./right/a-b.otk:1:1: error[E0701] invalid_name: this file is module `right.a-b`, and `a-b` {0}\n",
            "./two.dots.otk:1:1: error[E0701] invalid_name: this file is module `two.dots`, and `two.dots` {0}\n",
            "./u8/lexer.otk:1:1: error[E0701] invalid_name: this file is module `u8.lexer`, and `u8` is a name of the language and cannot be declared\n",
        ),
        rule
    );
    assert_output(&run_in(&directory, &["check", "."]), 1, "", &expected);
}

#[test]
fn messages_say_what_to_write_instead() {
    let cases = [
        (
            "pub struct A1a {\n    b: i64,\n}\n\npub fn c(self: A1a, d: i64) -> i64 {\n    return self.b + d\n}\n\npub fn e(a: A1a) -> i64 {\n    return c(a, 1)\n}\n",
            "main.otk:10:12: error[E0205] unknown_name: `c` is a method and is called with a dot: `a.c(...)`\n",
        ),
        (
            "pub struct A1a {\n    b: i64,\n}\n\npub fn c(self: A1a) -> i64 {\n    return self.b\n}\n\npub fn e(a: Vec<A1a>) -> i64 {\n    return c(a[\n        0\n    ])\n}\n",
            "main.otk:10:12: error[E0205] unknown_name: `c` is a method and is called with a dot: `value.c()`\n",
        ),
        (
            "pub fn f() -> i64 {\n    return Ok(1)\n}\n",
            "main.otk:2:12: error[E0205] unknown_name: `Ok` exists only in patterns of a `match` on `try`: a function returns its value as it is and ends with an error through `fail`\n",
        ),
        (
            "pub enum Shape {\n    Circle,\n}\n\npub fn f() -> Shape {\n    return Circle\n}\n",
            "main.otk:6:12: error[E0205] unknown_name: a variant is written with its type: `Shape.Circle`\n",
        ),
        (
            "pub fn f() {\n    io.println(\"a\")\n}\n",
            "main.otk:2:5: error[E0205] unknown_name: there is no name `io` here; the module of the standard library needs `import std.io`\n",
        ),
        (
            "import std.fs\n\npub fn f(a: fs) -> fs.exists {\n    return a\n}\n",
            concat!(
                "main.otk:3:13: error[E0206] unknown_type: `fs` is a module, not a type\n",
                "main.otk:3:20: error[E0206] unknown_type: `fs.exists` is not a type\n",
            ),
        ),
    ];
    for (index, (text, expected)) in cases.iter().enumerate() {
        assert_check(&format!("message_{index}"), text, expected);
    }
}

#[test]
fn a_name_of_several_alternatives_is_one_name() {
    let enumeration = "pub enum Shape {\n    Square(i64),\n    Circle(i64),\n}\n\n";
    let function = "pub fn f(a: Shape, b: i64) -> i64 {\n    return match a {\n        Shape.Square(c) | Shape.Circle(c) => b,\n    }\n}\n";
    assert_check(
        "unused_name_of_alternatives",
        &format!("{enumeration}{function}"),
        &format!("main.otk:8:22: error[E0703] unused_name: the pattern name `c` {NOT_USED}\n"),
    );
    assert_check(
        "shadowing_name_of_alternatives",
        &format!("{enumeration}{}", function.replace("(c)", "(b)")),
        "main.otk:8:22: error[E0702] shadowed_name: `b` is already visible here: it is declared on line 6\n",
    );
}

#[test]
fn a_parameter_name_in_one_of_two_alternatives_gives_two_diagnostics() {
    assert_check(
        "parameter_name_in_one_alternative",
        concat!(
            "pub enum Shape {\n    Square(i64),\n    Circle(i64),\n}\n\n",
            "pub fn f(a: Shape, b: i64) -> i64 {\n    return match a {\n",
            "        Shape.Square(b) | Shape.Circle(_) => b,\n    }\n}\n",
        ),
        concat!(
            "main.otk:8:22: error[E0702] shadowed_name: ",
            "`b` is already visible here: it is declared on line 6\n",
            "main.otk:8:27: error[E0219] invalid_pattern: ",
            "`Shape.Circle` does not bind `b`, and `Shape.Square` does: ",
            "the alternatives of an arm bind the same names\n",
        ),
    );
}

#[test]
fn unreachable_code_is_reported_once_in_every_block() {
    let text = concat!(
        "pub fn f(a: i64) -> i64 {\n",
        "    if a > 0 {\n        return 1\n        let _ = f(2)\n        let _ = f(3)\n    }\n",
        "    return 4\n    let _ = f(5)\n    let _ = f(6)\n}\n",
    );
    let message = "error[E0706] unreachable_code: this code is never reached: the statement before it never ends\n";
    assert_check(
        "unreachable_code_in_two_blocks",
        text,
        &format!("main.otk:4:9: {message}main.otk:8:5: {message}"),
    );
}

#[test]
fn a_local_with_the_name_of_a_module_is_reported_once_with_the_line_of_the_import() {
    assert_check(
        "locals_named_like_modules",
        concat!(
            "import std.env\nimport std.fs\nimport std.io\nimport std.time\n\n",
            "pub enum Shape {\n    Circle(i64),\n    Square(i64),\n}\n\n",
            "pub fn first(fs: Vec<Str>, shape: Shape) -> i64 {\n",
            "    let text = fs.read_text(fs[0])\n",
            "    let time = text + 1\n",
            "    for env in 0..time {\n        debug(env.args() + time.now_ms())\n    }\n",
            "    return match shape {\n",
            "        Shape.Circle(io) | Shape.Square(io) => io + io.len(),\n",
            "    }\n}\n",
        ),
        concat!(
            "main.otk:11:14: error[E0702] shadowed_name: ",
            "`fs` is already visible here: it is the module imported on line 2\n",
            "main.otk:13:9: error[E0702] shadowed_name: ",
            "`time` is already visible here: it is the module imported on line 4\n",
            "main.otk:14:9: error[E0702] shadowed_name: ",
            "`env` is already visible here: it is the module imported on line 1\n",
            "main.otk:18:22: error[E0702] shadowed_name: ",
            "`io` is already visible here: it is the module imported on line 3\n",
        ),
    );
}

#[test]
fn every_local_with_the_name_of_a_module_is_reported_and_its_uses_are_not() {
    assert_check(
        "several_locals_named_like_one_module",
        concat!(
            "import std.fs\n\n",
            "pub fn count(mut fs: i64) {\n",
            "    fs = fs + 1\n",
            "    var fs = 0\n",
            "    fs = fs + 1\n",
            "}\n",
        ),
        concat!(
            "main.otk:3:18: error[E0702] shadowed_name: ",
            "`fs` is already visible here: it is the module imported on line 1\n",
            "main.otk:5:9: error[E0702] shadowed_name: ",
            "`fs` is already visible here: it is the module imported on line 1\n",
        ),
    );
}

#[test]
fn the_message_says_whether_a_function_is_called_only_by_itself() {
    assert_check(
        "unused_functions",
        concat!(
            "pub struct Counter {\n",
            "    count: i64,\n",
            "}\n",
            "\n",
            "test \"a test has no name of a function\" {}\n",
            "\n",
            "fn total(size: i64) -> i64 {\n",
            "    return total(size)\n",
            "}\n",
            "\n",
            "fn next(self: Counter) -> i64 {\n",
            "    return self.count\n",
            "}\n",
            "\n",
            "fn called(counter: Counter) -> i64 {\n",
            "    return counter.count\n",
            "}\n",
            "\n",
            "fn calling(counter: Counter) -> i64 {\n",
            "    return called(counter)\n",
            "}\n",
        ),
        concat!(
            "main.otk:7:4: error[E0703] unused_name: the function `total` is called only from its own body; ",
            "one that other modules call is declared with `pub`\n",
            "main.otk:11:4: error[E0703] unused_name: the method `next` is never called; ",
            "one that other modules call is declared with `pub`\n",
            "main.otk:19:4: error[E0703] unused_name: the function `calling` is never called; ",
            "one that other modules call is declared with `pub`\n",
        ),
    );
}

#[test]
fn functions_that_only_call_each_other_are_reported_once_at_the_first_of_them() {
    let one_that_calls = |name: &str, called: &str| {
        format!("fn {name}(size: i64) -> i64 {{\n    return {called}(size)\n}}\n\n")
    };
    let method = concat!(
        "pub struct Counter {\n    count: i64,\n}\n\n",
        "fn next(self: Counter) -> i64 {\n    return raised(self)\n}\n\n",
        "fn raised(counter: Counter) -> i64 {\n    return counter.next()\n}\n",
    );
    let cases = [
        (
            [
                one_that_calls("ping", "pong"),
                one_that_calls("pong", "ping"),
            ]
            .concat(),
            "main.otk:1:4: error[E0703] unused_name: the function `ping` is called only by `pong`",
        ),
        (
            [
                one_that_calls("last", "first"),
                one_that_calls("first", "middle"),
                one_that_calls("unused", "last"),
                one_that_calls("middle", "last"),
            ]
            .concat(),
            "main.otk:9:4: error[E0703] unused_name: the function `unused` is never called",
        ),
        (
            [
                one_that_calls("called", "called"),
                one_that_calls("last", "first"),
                one_that_calls("first", "middle"),
                one_that_calls("middle", "last(size) + called"),
            ]
            .concat(),
            "main.otk:5:4: error[E0703] unused_name: the function `last` is called only by `first`, `middle`",
        ),
        (
            String::from(method),
            "main.otk:5:4: error[E0703] unused_name: the method `next` is called only by `raised`",
        ),
    ];
    for (text, problem) in cases {
        let callers = if problem.contains(" by ") {
            ", which nothing else calls"
        } else {
            ""
        };
        assert_check(
            "functions_that_only_call_each_other",
            &text,
            &format!("{problem}{callers}; one that other modules call is declared with `pub`\n"),
        );
    }
}

#[test]
fn two_groups_of_unused_functions_are_two_diagnostics() {
    let text = concat!(
        "fn first() {\n    second()\n}\n\nfn third() {\n    fourth()\n}\n\n",
        "fn second() {\n    first()\n}\n\nfn fourth() {\n    third()\n}\n",
    );
    let advice = ", which nothing else calls; one that other modules call is declared with `pub`\n";
    assert_check(
        "two_groups_of_unused_functions",
        text,
        &format!(
            concat!(
                "main.otk:1:4: error[E0703] unused_name: the function `first` is called only by `second`{0}",
                "main.otk:5:4: error[E0703] unused_name: the function `third` is called only by `fourth`{0}",
            ),
            advice
        ),
    );
}

#[test]
fn an_error_anywhere_in_a_file_hides_its_unused_functions() {
    assert_check(
        "unused_function_beside_an_error",
        "fn f() -> i64 {\n    return 1\n}\n\npub fn g() -> i64 {\n    return a\n}\n",
        "main.otk:6:12: error[E0205] unknown_name: there is no name `a` here\n",
    );
}

#[test]
fn a_method_called_on_a_value_of_an_unknown_type_is_used() {
    let directory = directory_with(
        "method_on_an_unknown_type",
        &[
            (
                "main.otk",
                concat!(
                    "import tokens\n",
                    "\n",
                    "pub struct Token {\n",
                    "    size: i64,\n",
                    "}\n",
                    "\n",
                    "fn width(self: Token) -> i64 {\n",
                    "    return self.size\n",
                    "}\n",
                    "\n",
                    "fn height(self: Token) -> i64 {\n",
                    "    return self.size\n",
                    "}\n",
                    "\n",
                    "pub fn area() -> i64 {\n",
                    "    return tokens.first().width() * tokens.FIRST.height()\n",
                    "}\n",
                ),
            ),
            ("tokens.otk", "pub fn first( {\n}\n"),
        ],
    );
    let output = run_in(&directory, &["check", "main.otk"]);
    let expected =
        "tokens.otk:1:15: error[E0101] unexpected_token: expected a parameter name, found `{`\n";
    assert_output(&output, 1, "", expected);
}

mod file_text;
mod otk0_command;
mod source_directory;
mod usage_error;

use std::os::unix::fs::symlink;
use std::path::PathBuf;

use file_text::text_of;
use otk0_command::{assert_output, run_in};
use source_directory::directory_with;
use usage_error::assert_usage_error;

const COMMANDS: [&str; 4] = ["lex", "parse", "fmt", "check"];
const LEXER: &str = "\
import parse.token

pub fn first_kind() -> i64 {
    return token.kind_of(1)
}
";
const TOKEN: &str = "\
pub fn kind_of(byte: i64) -> i64 {
    return byte
}
";

fn lexer_below_src(name: &str) -> PathBuf {
    directory_with(
        name,
        &[
            ("src/parse/lexer.otk", LEXER),
            ("src/parse/token.otk", TOKEN),
            ("outside.otk", TOKEN),
        ],
    )
}

#[test]
fn an_import_is_resolved_below_the_root() {
    let directory = lexer_below_src("root_resolves");
    let absolute_root = directory.join("src").display().to_string();
    for arguments in [
        ["check", "src/parse/lexer.otk", "--root", "src"],
        ["check", "--root", "src", "src/parse/lexer.otk"],
        ["check", "src/parse/lexer.otk", "--root", "./src/parse/.."],
        ["check", "src/parse/lexer.otk", "--root", &absolute_root],
    ] {
        assert_output(&run_in(&directory, &arguments), 0, "", "");
    }
}

#[test]
fn without_a_root_the_import_starts_at_the_directory_of_the_file() {
    let directory = lexer_below_src("no_root");
    let line = concat!(
        "src/parse/lexer.otk:1:8: error[E0201] unknown_module: ",
        "there is no module `parse.token`: no file `src/parse/parse/token.otk`\n",
    );
    assert_output(
        &run_in(&directory, &["check", "src/parse/lexer.otk"]),
        1,
        "",
        line,
    );
}

#[test]
fn a_file_outside_of_the_root_is_a_usage_error() {
    let directory = lexer_below_src("file_outside_of_the_root");
    let link_out_of_the_root = directory.join("src/linked.otk");
    symlink("../outside.otk", link_out_of_the_root).expect("the file is linkable");
    let link_into_the_root = directory.join("linked.otk");
    symlink("src/parse/token.otk", link_into_the_root).expect("the file is linkable");
    for file in [
        "outside.otk",
        "src/../outside.otk",
        "src/linked.otk",
        "linked.otk",
    ] {
        for command in COMMANDS {
            assert_usage_error(
                &run_in(&directory, &[command, file, "--root", "src"]),
                &format!("`{file}` does not lie below the module root `src`"),
            );
        }
    }
}

#[test]
fn a_directory_whose_name_starts_with_that_of_the_root_is_outside_of_it() {
    let directory = directory_with(
        "similar_directory_names",
        &[("src/token.otk", TOKEN), ("src_old/token.otk", TOKEN)],
    );
    assert_usage_error(
        &run_in(&directory, &["check", "src_old/token.otk", "--root", "src"]),
        "`src_old/token.otk` does not lie below the module root `src`",
    );
}

#[test]
fn a_file_reached_through_the_parent_directory_or_a_link_inside_the_root_is_below_it() {
    let directory = lexer_below_src("file_inside_of_the_root");
    symlink("token.otk", directory.join("src/parse/linked.otk")).expect("the file is linkable");
    for file in ["src/parse/../parse/lexer.otk", "src/parse/linked.otk"] {
        assert_output(
            &run_in(&directory, &["check", file, "--root", "src"]),
            0,
            "",
            "",
        );
    }
}

#[test]
fn wrong_uses_of_the_root_are_usage_errors() {
    let directory = lexer_below_src("wrong_roots");
    let file = "outside.otk";
    let cases: [(&[&str], &str); 7] = [
        (&[file, "--root"], "`--root` needs a directory"),
        (&["--root", "--unknown", file], "`--root` needs a directory"),
        (
            &[file, "--root", ".", "--root", "."],
            "`--root` is given twice",
        ),
        (
            &[file, "--root", "absent"],
            "cannot read `absent`: No such file or directory (os error 2)",
        ),
        (&[file, "--root", file], "`outside.otk` is no directory"),
        (
            &["src", "--root", "."],
            "`--root` goes with a file, and `src` is a directory",
        ),
        (
            &["absent.otk", "--root", "."],
            "cannot read `absent.otk`: No such file or directory (os error 2)",
        ),
    ];
    for command in COMMANDS {
        for (arguments, problem) in cases {
            let mut command_and_arguments = vec![command];
            command_and_arguments.extend(arguments);
            assert_usage_error(&run_in(&directory, &command_and_arguments), problem);
        }
        assert_usage_error(
            &run_in(&directory, &[command, file, "--root=."]),
            &format!("`{command}` has no option `--root=.`"),
        );
        assert_usage_error(
            &run_in(&directory, &[command, "--root", "."]),
            &format!("`{command}` needs a path"),
        );
    }
}

#[test]
fn the_root_changes_nothing_else_in_lex_parse_and_fmt() {
    let directory = directory_with("root_of_other_commands", &[("src/a.otk", "fn  f( ) { }")]);
    for arguments in [
        vec!["lex", "src/a.otk"],
        vec!["parse", "src/a.otk"],
        vec!["fmt", "src/a.otk", "--check"],
    ] {
        let without_root = run_in(&directory, &arguments);
        let mut arguments_with_root = arguments;
        arguments_with_root.extend(["--root", "src"]);
        assert_eq!(run_in(&directory, &arguments_with_root), without_root);
    }
    assert_output(
        &run_in(&directory, &["fmt", "--root", ".", "src/a.otk"]),
        0,
        "",
        "",
    );
    assert_eq!(text_of(&directory, "src/a.otk"), "fn f() {}\n");
}

#[test]
fn the_given_file_keeps_its_spelling_and_an_imported_one_starts_with_the_root() {
    let directory = directory_with(
        "spelling_of_files",
        &[
            ("src/parse/lexer.otk", "import absent\nimport parse.token\n"),
            ("src/parse/token.otk", "import absent\nimport parse.lexer\n"),
        ],
    );
    let lines = concat!(
        "src/../src/parse/lexer.otk:1:8: error[E0201] unknown_module: ",
        "there is no module `absent`: no file `./src/absent.otk`\n",
        "src/../src/parse/lexer.otk:2:8: error[E0203] import_cycle: ",
        "modules import each other: `parse.lexer -> parse.token -> parse.lexer`\n",
        "./src/parse/token.otk:1:8: error[E0201] unknown_module: ",
        "there is no module `absent`: no file `./src/absent.otk`\n",
    );
    let arguments = ["check", "src/../src/parse/lexer.otk", "--root", "./src"];
    assert_output(&run_in(&directory, &arguments), 1, "", lines);
}

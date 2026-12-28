use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use otk0::formatter::formatted_text;
use otk0::lexer::lex;
use otk0::parser::parse;
use otk0::source_file::SourceFile;
use otk0::span::Span;
use otk0::syntax::declaration_kind::DeclarationKind;
use otk0::syntax::expression_kind::ExpressionKind;
use otk0::syntax::syntax_tree::SyntaxTree;
use otk0::syntax_dump::syntax_dump;

const PROGRAMS: &str = "100";
const SEED: &str = "1";
const MAXIMUM_WIDTH: usize = 100;
const KINDS_OF_LISTS: [&str; 4] = [
    "call arguments",
    "function parameters",
    "struct literal fields",
    "vector elements",
];

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn run_script(script: &str, arguments: &[&str]) -> Output {
    Command::new("sh")
        .current_dir(repository_root())
        .arg(script)
        .args(arguments)
        .output()
        .expect("the script starts")
}

fn directory_of_random_programs(name: &str) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if directory.exists() {
        fs::remove_dir_all(&directory).expect("the old directory is removable");
    }
    fs::create_dir(&directory).expect("the directory is creatable");
    let path = directory.to_str().expect("a path in UTF-8");
    let output = run_script("tests/random-programs.sh", &[path, PROGRAMS, SEED]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    directory
}

fn texts_in(directory: &Path, extension: &str) -> Vec<String> {
    let mut texts = Vec::new();
    for entry in fs::read_dir(directory).expect("the directory is readable") {
        let path = entry.expect("a file").path();
        if path.extension().is_some_and(|found| found == extension) {
            texts.push(fs::read_to_string(&path).expect("a text in UTF-8"));
        }
    }
    assert!(!texts.is_empty(), "no .{extension} file in {directory:?}");
    texts
}

fn parsed(text: String) -> (SourceFile, SyntaxTree) {
    let source = SourceFile::new(String::from("random.otk"), text);
    let lexed = lex(&source).expect("no lexical errors");
    let tree = parse(&source, lexed).expect("no syntax errors");
    (source, tree)
}

fn node_names(dump: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for word in dump.split_whitespace() {
        if let Some(name) = word.strip_prefix('(') {
            names.insert(String::from(name.trim_end_matches(')')));
        }
    }
    names
}

fn lists_of(tree: &SyntaxTree) -> Vec<(&'static str, Span, Vec<Span>)> {
    let mut lists = Vec::new();
    for declaration in &tree.declarations {
        if let DeclarationKind::Function(function) = &declaration.kind {
            let items = function.parameters.iter().map(|parameter| parameter.span);
            lists.push((
                "function parameters",
                function.parameter_list,
                items.collect(),
            ));
        }
    }
    for expression in tree.expressions() {
        match &expression.kind {
            ExpressionKind::Call {
                arguments, body, ..
            } => {
                let items = arguments.iter().map(|argument| argument.span);
                lists.push(("call arguments", *body, items.collect()));
            }
            ExpressionKind::StructLiteral { fields, body, .. } => {
                let items = fields.iter().map(|field| field.span);
                lists.push(("struct literal fields", *body, items.collect()));
            }
            ExpressionKind::Vector(elements) => {
                let items = elements.iter().map(|id| tree.expression(*id).span);
                lists.push(("vector elements", expression.span, items.collect()));
            }
            _ => {}
        }
    }
    lists
}

fn has_comment_between_items(tree: &SyntaxTree, items: &[Span]) -> bool {
    items.windows(2).any(|neighbours| {
        tree.has_comment_within(Span {
            start: neighbours[0].end,
            end: neighbours[1].start,
        })
    })
}

#[test]
fn formatting_is_stable_and_keeps_trees_and_comments_of_random_programs() {
    let directory = directory_of_random_programs("random_programs_to_format");
    let path = directory.to_str().expect("a path in UTF-8");
    let output = run_script(
        "tests/fmt-fixed-point.sh",
        &[env!("CARGO_BIN_EXE_otk0"), path],
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{PROGRAMS} passed, 0 failed, 0 skipped\n")
    );
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn random_programs_hold_every_node_of_the_golden_trees() {
    let golden_trees = repository_root().join("tests/golden/parse");
    let mut missing = BTreeSet::new();
    for dump in texts_in(&golden_trees, "tree") {
        missing.append(&mut node_names(&dump));
    }
    for text in texts_in(
        &directory_of_random_programs("random_programs_to_dump"),
        "otk",
    ) {
        let (source, tree) = parsed(text);
        for name in node_names(&syntax_dump(&source, &tree)) {
            missing.remove(&name);
        }
    }
    assert_eq!(missing, BTreeSet::new());
}

#[test]
fn random_programs_hold_a_comment_inside_each_kind_of_list() {
    let mut commented_lists = BTreeSet::new();
    for text in texts_in(
        &directory_of_random_programs("random_programs_to_parse"),
        "otk",
    ) {
        let (_, tree) = parsed(text);
        for (kind, _, items) in lists_of(&tree) {
            if has_comment_between_items(&tree, &items) {
                commented_lists.insert(kind);
            }
        }
    }
    assert_eq!(commented_lists, BTreeSet::from(KINDS_OF_LISTS));
}

#[test]
fn formatted_random_programs_hold_each_kind_of_list_on_one_line_and_broken() {
    let mut layouts = BTreeSet::new();
    for text in texts_in(
        &directory_of_random_programs("random_programs_to_lay_out"),
        "otk",
    ) {
        let (source, tree) = parsed(text);
        let (source, tree) = parsed(formatted_text(&source, &tree));
        for (kind, body, items) in lists_of(&tree) {
            if items.is_empty() {
                continue;
            }
            let line = source.line_of(body.start);
            if source.line_of(body.end) == line {
                let text = source.line_text(line);
                assert!(text.chars().count() <= MAXIMUM_WIDTH, "{text}");
                layouts.insert((kind, "on one line"));
            } else {
                let closing_delimiter = body.end - 1;
                let has_own_lines = items.iter().all(|item| source.starts_line(item.start))
                    && source.starts_line(closing_delimiter);
                assert!(has_own_lines, "{}", source.text_of(body));
                layouts.insert((kind, "broken"));
            }
        }
    }
    let mut expected = BTreeSet::new();
    for kind in KINDS_OF_LISTS {
        expected.insert((kind, "on one line"));
        expected.insert((kind, "broken"));
    }
    assert_eq!(layouts, expected);
}

#[test]
fn a_comment_turned_into_documentation_is_at_most_misplaced() {
    let mut misplaced = 0;
    for text in texts_in(
        &directory_of_random_programs("random_programs_to_document"),
        "otk",
    ) {
        let (_, tree) = parsed(text.clone());
        let mut documented = text;
        for comment in tree.comments.iter().rev() {
            documented.insert(comment.start, '/');
        }
        let source = SourceFile::new(String::from("random.otk"), documented);
        let lexed = lex(&source).expect("no lexical errors");
        if let Err(diagnostics) = parse(&source, lexed) {
            misplaced += diagnostics.len();
            for diagnostic in diagnostics {
                assert_eq!(
                    diagnostic.code.code(),
                    "E0110",
                    "{diagnostic:?}\n{}",
                    source.text
                );
            }
        }
    }
    assert!(misplaced > 1000, "only {misplaced} comments were misplaced");
}

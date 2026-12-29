mod source_directory;

use otk0::modules::module_loader::load_modules;
use otk0::names::program_names::ProgramNames;
use otk0::types::checked_type_id::CheckedTypeId;
use otk0::types::declaration_types::DeclarationTypes;
use otk0::types::program_types::ProgramTypes;
use otk0::types::type_text::type_text;
use source_directory::directory_with;

const DECLARATIONS: &str = "import std.fs.FsError

struct Plain {
    count: i64,
    share: f64,
}

struct Named {
    name: Str,
}

struct Deep {
    plain: Plain,
    inner: Inner,
}

struct Inner {
    names: Vec<Named>,
}

struct Nodes {
    all: Pool<Plain>,
}

struct Tree {
    nodes: Vec<Nodes>,
}

struct Table {
    names: Map<i64, Str>,
}

struct Folder {
    folders: Vec<Folder>,
}

struct Empty {}

enum Color {
    Red,
    Green,
}

enum Shape {
    Circle(f64),
    Point(i64, Color),
}

enum Key {
    Number(i64),
    Name(Named),
    Color(Color),
}

type Percent = i64 where self >= 0

type Name = Str where self.len() > 0

struct Shares {
    first: Percent,
}
";

fn answers(types: &ProgramTypes, id: CheckedTypeId) -> String {
    let answers = [
        ("copyable", types.is_copyable(id)),
        ("clone", types.part_without_clone(id).is_none()),
        ("equal", types.part_without_equality(id).is_none()),
        (
            "ordered",
            types.declared.arena.checked_type(id).is_ordered(),
        ),
        ("key", types.part_refused_as_key(id).is_none()),
    ];
    let mut given = Vec::new();
    for (answer, is_given) in answers {
        if is_given {
            given.push(answer);
        }
    }
    given.join(" ")
}

fn answers_about(name: &str, asked: &[&str]) -> Vec<String> {
    let mut text = String::from(DECLARATIONS);
    text.push_str("\nstruct Asked {\n");
    for (index, asked_type) in asked.iter().enumerate() {
        text.push_str(&format!("    field_{index}: {asked_type},\n"));
    }
    text.push_str("}\n");
    let directory = directory_with(name, &[("main.otk", &text)]);
    let graph = load_modules(&directory.join("main.otk"), None).expect("the file is readable");
    let names = ProgramNames::of(&graph);
    let types = ProgramTypes::of(&graph, &names);
    let last = *types
        .declared
        .declarations_of_types()
        .last()
        .expect("the program declares types");
    let DeclarationTypes::Structure(fields) = types.declared.declaration(last) else {
        panic!("the last type is a struct");
    };
    let mut found = Vec::new();
    for field in fields {
        found.push(format!(
            "{}: {}",
            type_text(&types.declared.arena, &names, field.declared_type),
            answers(&types, field.declared_type)
        ));
    }
    found
}

#[test]
fn built_in_types() {
    let found = answers_about(
        "questions_about_built_in_types",
        &[
            "i64",
            "u8",
            "u32",
            "u64",
            "f64",
            "bool",
            "Str",
            "Vec<i64>",
            "Map<Str, i64>",
            "Pool<i64>",
            "Id<Nodes>",
            "Option<i64>",
            "Vec<Map<i64, i64>>",
            "Option<Pool<i64>>",
            "Map<i64, Vec<Pool<i64>>>",
        ],
    );
    assert_eq!(
        found,
        [
            "i64: copyable clone equal ordered key",
            "u8: copyable clone equal ordered key",
            "u32: copyable clone equal ordered key",
            "u64: copyable clone equal ordered key",
            "f64: copyable clone equal ordered",
            "bool: copyable clone equal key",
            "Str: clone equal ordered key",
            "Vec<i64>: clone equal",
            "Map<Str, i64>: equal",
            "Pool<i64>: ",
            "Id<Nodes>: copyable clone equal key",
            "Option<i64>: clone equal",
            "Vec<Map<i64, i64>>: equal",
            "Option<Pool<i64>>: ",
            "Map<i64, Vec<Pool<i64>>>: ",
        ]
    );
}

#[test]
fn declared_types() {
    let found = answers_about(
        "questions_about_declared_types",
        &[
            "Plain", "Named", "Deep", "Nodes", "Tree", "Table", "Folder", "Empty", "Color",
            "Shape", "Key", "Percent", "Name", "Shares", "FsError",
        ],
    );
    assert_eq!(
        found,
        [
            "Plain: copyable clone equal",
            "Named: clone equal key",
            "Deep: clone equal",
            "Nodes: ",
            "Tree: ",
            "Table: equal",
            "Folder: clone equal",
            "Empty: copyable clone equal key",
            "Color: copyable clone equal key",
            "Shape: copyable clone equal",
            "Key: clone equal key",
            "Percent: copyable clone equal key",
            "Name: clone equal key",
            "Shares: copyable clone equal key",
            "FsError: clone equal key",
        ]
    );
}

#[test]
fn an_unknown_type_allows_everything() {
    let found = answers_about(
        "questions_about_unknown_types",
        &["Missing", "Vec", "Plain<i64>"],
    );
    let everything = "_: copyable clone equal ordered key";
    assert_eq!(found, [everything, everything, everything]);
}

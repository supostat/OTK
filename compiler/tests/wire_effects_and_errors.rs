mod applied_fixes;
mod corrected_file;
mod diagnostic_value;
mod file_text;
mod otk0_command;
mod program_report;
mod reported_fixes;
mod source_directory;

use std::fs;
use std::path::Path;

use applied_fixes::with_fixes_applied;
use corrected_file::replace_the_only;
use diagnostic_value::value_of;
use file_text::text_of;
use otk0_command::{assert_output, run_in};
use program_report::assert_reported;
use reported_fixes::fixes_by_file;
use source_directory::directory_with;

const SHOW: &str = "src/commands/show.otk";
const NOTE: &str = "src/notes/note.otk";
const SHELF: &str = "src/notes/shelf.otk";

const SHOW_PROGRAM: &str = r#"import notes.note
import notes.note.NoteError
import notes.shelf
import std.env
import std.fs
import std.fs.FsError
import std.io

const FAILURE: i64 = 1

@spec(needs: { env, fs, io })
fn main() -> i64 {
    let directory = match env.get("NOTES") {
        Some(chosen) => chosen,
        None => "notes",
    }
    match try show_notes(directory) {
        Ok(_) => return 0,
        Err(error: note.NoteError) => io.eprintln(error.text_of()),
        Err(_: fs.FsError) => io.eprintln("cannot read `${directory}`"),
    }
    return FAILURE
}

/// Prints the title of each note and the number of its words.
@spec(
    needs: { fs, io },
    fails: { FsError, NoteError },
)
fn show_notes(directory: Str) {
    for shown in shelf.read_notes(directory)? {
        let words = note.words_in(shown.text)
        io.println("${shown.title}: ${words}")
    }
}
"#;

const NOTE_PROGRAM: &str = r#"pub struct Note {
    title: Str,
    text: Str,
}

pub enum NoteError {
    NoTitle,
    LongTitle(Str),
}

/// Takes the first line as the title.
@spec(fails: { NoteError })
pub fn note_of(text: Str) -> Note {
    let end = match text.find("\n") {
        Some(place) => place,
        None => text.len(),
    }
    let title = text.slice(0, end).trim()
    if title.len() == 0 {
        fail NoteError.NoTitle
    }
    if title.len() > 40 {
        fail NoteError.LongTitle(title)
    }
    return Note { title: title, text: text.slice(end, text.len()).trim() }
}

pub fn size(self: Note) -> i64 {
    return self.text.len()
}

pub fn text_of(self: NoteError) -> Str {
    return match self {
        NoteError.NoTitle => "a note has no title",
        NoteError.LongTitle(title) => "the title `${title}` is too long",
    }
}

pub fn words_in(text: Str) -> i64 {
    let rest = text.trim()
    if rest.len() == 0 {
        return 0
    }
    return 1 + words_after_the_first(rest)
}

fn words_after_the_first(text: Str) -> i64 {
    return match text.find(" ") {
        Some(place) => words_in(text.slice(place, text.len())),
        None => 0,
    }
}
"#;

const SHELF_PROGRAM: &str = r#"import notes.note
import notes.note.Note
import notes.note.NoteError
import std.fs
import std.fs.FsError

@spec(
    needs: { fs },
    fails: { FsError, NoteError },
)
pub fn read_notes(directory: Str) -> Vec<Note> {
    var notes = Vec<Note>.new()
    for name in fs.list_dir(directory)? {
        notes.push(read_note("${directory}/${name}")?)
    }
    return notes
}

@spec(
    needs: { fs },
    fails: { FsError, NoteError },
)
fn read_note(path: Str) -> Note {
    return note.note_of(fs.read_text(path)?)?
}

@spec(
    needs: { fs },
    fails: { FsError },
)
pub fn remove_note(path: Str) {
    fs.remove(path)?
}

@spec(needs: { fs })
test "a note is read back from its file" {
    fs.write_text("tea.note", "Tea\nTwo spoons.")?
    let tea = read_note("tea.note")?
    remove_note("tea.note")?
    assert tea.title == "Tea"
    assert tea.size() == 11
}
"#;

const PROGRAM: [(&str, &str); 3] = [
    (SHOW, SHOW_PROGRAM),
    (NOTE, NOTE_PROGRAM),
    (SHELF, SHELF_PROGRAM),
];

const TITLE_IN_A_TEXT: &str = r#"
/// Names a text by its first line.
@spec(requires: { note.words_in(text) > 0 })
fn title_in(text: Str) -> Str {
    return match try note.note_of(text) {
        Ok(named) => named.title,
        Err(error: note.NoteError) => error.text_of(),
    }
}

test "a text is named by its first line" {
    assert title_in("Tea\nTwo spoons.") == "Tea"
}
"#;

const RUNS_WITH_FIXES: usize = 6;
const CODES_OF_MISSING_NAMES: [&str; 2] = ["E0301", "E0401"];

const BARE_CALL: &str = concat!(
    r#"{"code":"E0402","kind":"error_not_handled","severity":"error","#,
    r#""file":"src/commands/show.otk","line":31,"col":24,"#,
    r#""message":"`shelf.read_notes` can fail with `FsError`, `NoteError`: "#,
    r#"pass the error on with `shelf.read_notes(...)?` "#,
    r#"or look at it with `match try shelf.read_notes(...)`"}"#,
    "\n",
);
const TRY_ON_A_CALL_THAT_CANNOT_FAIL: &str = concat!(
    r#"{"code":"E0404","kind":"call_cannot_fail","severity":"error","#,
    r#""file":"src/notes/note.otk","line":18,"col":17,"#,
    r#""message":"`trim` cannot fail: remove the `try`"}"#,
    "\n",
);
const UNUSED_EFFECT: &str = concat!(
    r#"{"code":"E0303","kind":"unused_effect","severity":"error","#,
    r#""file":"src/notes/note.otk","line":32,"col":16,"#,
    r#""message":"`text_of` never uses `io`: remove it from `needs`","#,
    r#""fix":{"line":32,"delete":"@spec(needs: { io })"}}"#,
    "\n",
);
const TRY_BEFORE_A_NAME: &str = concat!(
    r#"{"code":"E0405","kind":"not_a_call","severity":"error","#,
    r#""file":"src/notes/shelf.otk","line":16,"col":12,"#,
    r#""message":"`try` applies only to a call, and `notes` is not one"}"#,
    "\n",
);
const UNUSED_ERROR: &str = concat!(
    r#"{"code":"E0403","kind":"unused_error","severity":"error","#,
    r#""file":"src/notes/shelf.otk","line":29,"col":23,"#,
    r#""message":"`remove_note` never fails with `NoteError`: remove it from `fails`","#,
    r#""fix":{"line":29,"replace":"{ FsError, NoteError }","with":"{ FsError }"}}"#,
    "\n",
);
const SORTED_DIAGNOSTICS: [&str; 5] = [
    BARE_CALL,
    TRY_ON_A_CALL_THAT_CANNOT_FAIL,
    UNUSED_EFFECT,
    TRY_BEFORE_A_NAME,
    UNUSED_ERROR,
];

const CORRECTIONS_IN_THE_SAME_ORDER: [(&str, &str, &str); 5] = [
    (
        SHOW,
        "in shelf.read_notes(directory) {",
        "in shelf.read_notes(directory)? {",
    ),
    (NOTE, "let title = try text", "let title = text"),
    (
        NOTE,
        "@spec(needs: { io })\npub fn text_of",
        "pub fn text_of",
    ),
    (SHELF, "return try notes", "return notes"),
    (
        SHELF,
        "fails: { FsError, NoteError },\n)\npub fn remove_note",
        "fails: { FsError },\n)\npub fn remove_note",
    ),
];

const UNUSED_NAMES_AND_MARKS: [(&str, &str, &str); 8] = [
    (
        SHOW,
        "needs: { env, fs, io }",
        "needs: { env, fs, io, time }",
    ),
    (
        SHOW,
        "note.words_in(shown.text)",
        "note.words_in(shown.text)?",
    ),
    (
        NOTE,
        "pub struct Note {",
        "import std.fs.FsError\n\npub struct Note {",
    ),
    (
        NOTE,
        "@spec(fails: { NoteError })",
        "@spec(\n    needs: { fs },\n    fails: { FsError, NoteError },\n)",
    ),
    (
        NOTE,
        "pub fn words_in",
        "@spec(needs: { io })\npub fn words_in",
    ),
    (
        NOTE,
        "fn words_after_the_first",
        "@spec(needs: { io })\nfn words_after_the_first",
    ),
    (
        SHELF,
        "import std.fs.FsError\n",
        "import std.fs.FsError\nimport std.io\n",
    ),
    (
        SHELF,
        "fails: { FsError },\n)\npub fn remove_note",
        "fails: { FsError, NoteError },\n)\npub fn remove_note",
    ),
];
const CODES_OF_EVERY_ROUND: [&[&str]; 3] = [
    &["E0404", "E0303", "E0403", "E0303", "E0403"],
    &["E0303", "E0303", "E0703"],
    &["E0703"],
];

const NAMES_THAT_NO_CALLER_LISTS: [(&str, &str, &str); 2] = [
    (
        NOTE,
        "@spec(fails: { NoteError })",
        "@spec(\n    needs: { time },\n    fails: { NoteError, Str },\n)",
    ),
    (
        NOTE,
        "pub fn words_in",
        "@spec(\n    needs: { time },\n    fails: { Str },\n)\npub fn words_in",
    ),
];
const CODES_WITHOUT_A_WORD_TO_THE_CALLERS: [&[&str]; 2] =
    [&["E0303", "E0403", "E0303", "E0403"], &["E0403"]];

fn without_sets(canonical_text: &str) -> String {
    let mut text = String::new();
    let mut is_inside_a_block = false;
    for line in canonical_text.lines() {
        let is_import_of_an_error = line.starts_with("import ") && line.ends_with("Error");
        is_inside_a_block |= line.starts_with("@spec(");
        if !is_inside_a_block && !is_import_of_an_error {
            text.push_str(line);
            text.push('\n');
        }
        is_inside_a_block &= !line.ends_with(')');
    }
    text
}

#[track_caller]
fn report_of(directory: &Path) -> String {
    let output = run_in(directory, &["check", "src", "--json"]);
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(output.status.code(), Some(1));
    String::from_utf8(output.stdout).expect("diagnostics in UTF-8")
}

fn codes_in(report: &str) -> Vec<&str> {
    let mut codes = Vec::new();
    for diagnostic in report.lines() {
        codes.push(value_of(diagnostic, "code"));
    }
    codes
}

#[track_caller]
fn apply_the_fixes(directory: &Path, report: &str) {
    let fixes = fixes_by_file(report);
    assert!(!fixes.is_empty(), "no fix in {report}");
    for (file, fixes) in fixes {
        let repaired = with_fixes_applied(&text_of(directory, &file), &fixes);
        fs::write(directory.join(file), repaired).expect("the file is writable");
    }
}

#[track_caller]
fn assert_repaired_by_rounds(directory: &Path, codes_of_every_round: &[&[&str]]) {
    for codes in codes_of_every_round {
        let report = report_of(directory);
        assert_eq!(codes_in(&report), *codes, "{report}");
        apply_the_fixes(directory, &report);
        assert_output(&run_in(directory, &["fmt", "src"]), 0, "", "");
    }
}

#[track_caller]
fn assert_right_and_canonical(directory: &Path, program: &[(&str, &str)]) {
    assert_reported(directory, SHOW, &[]);
    assert_output(&run_in(directory, &["fmt", "--check", "src"]), 0, "", "");
    for (file, canonical_text) in program {
        assert_eq!(text_of(directory, file), *canonical_text);
    }
}

#[test]
fn a_program_without_sets_is_repaired_by_its_fixes_and_then_shows_one_error_of_each_kind() {
    let bare_program = PROGRAM.map(|(file, text)| (file, without_sets(text)));
    let bare_files = bare_program.each_ref().map(|(file, text)| (*file, &**text));
    let directory = directory_with("wire_effects_and_errors", &bare_files);
    for (file, _) in PROGRAM {
        let text = text_of(&directory, file);
        for absent in ["@spec", "needs", "fails", "Error\n"] {
            assert!(!text.contains(absent), "`{absent}` in {file}");
        }
    }

    for _ in 0..RUNS_WITH_FIXES {
        let report = report_of(&directory);
        for code in codes_in(&report) {
            assert!(CODES_OF_MISSING_NAMES.contains(&code), "{report}");
        }
        apply_the_fixes(&directory, &report);
    }
    assert_right_and_canonical(&directory, &PROGRAM);

    for (file, wrong, right) in CORRECTIONS_IN_THE_SAME_ORDER {
        replace_the_only(&directory, file, right, wrong);
    }
    for (corrected, (file, wrong, right)) in CORRECTIONS_IN_THE_SAME_ORDER.iter().enumerate() {
        assert_reported(&directory, SHOW, &SORTED_DIAGNOSTICS[corrected..]);
        replace_the_only(&directory, file, wrong, right);
    }
    assert_reported(&directory, SHOW, &[]);
}

#[test]
fn unused_names_and_marks_leave_a_program_by_rounds_of_fixes_and_formatting() {
    let directory = directory_with("wire_unused_names_and_marks", &PROGRAM);
    for (file, right, wrong) in UNUSED_NAMES_AND_MARKS {
        replace_the_only(&directory, file, right, wrong);
    }
    assert_repaired_by_rounds(&directory, &CODES_OF_EVERY_ROUND);
    assert_right_and_canonical(&directory, &PROGRAM);
}

#[test]
fn unused_names_are_reported_where_they_are_listed_and_not_in_the_modules_that_call() {
    let show_program = format!("{SHOW_PROGRAM}{TITLE_IN_A_TEXT}");
    let program = [
        (SHOW, &*show_program),
        (NOTE, NOTE_PROGRAM),
        (SHELF, SHELF_PROGRAM),
    ];
    let directory = directory_with("wire_names_that_no_caller_lists", &program);
    assert_right_and_canonical(&directory, &program);
    for (file, right, wrong) in NAMES_THAT_NO_CALLER_LISTS {
        replace_the_only(&directory, file, right, wrong);
    }
    assert_repaired_by_rounds(&directory, &CODES_WITHOUT_A_WORD_TO_THE_CALLERS);
    assert_right_and_canonical(&directory, &program);
}

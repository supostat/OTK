use otk0::fix::Fix;
use otk0::source_file::SourceFile;
use otk0::span::Span;

const CORRECTION: &str = "NEW";

fn fix_in(text: &str, start: usize, end: usize) -> Option<Fix> {
    let source = SourceFile::new(String::from("source.otk"), String::from(text));
    Fix::of_single_occurrence(&source, Span { start, end }, CORRECTION)
}

#[track_caller]
fn assert_fix(line: &str, start: usize, end: usize, replace: &str, with: &str) {
    let text = format!("{line}\n{line}\n");
    let second_line = line.len() + 1;
    let expected = Fix::Replace {
        line: 2,
        replace: String::from(replace),
        with: String::from(with),
    };
    let found = fix_in(&text, second_line + start, second_line + end);
    assert_eq!(found, Some(expected), "{line}");
}

#[test]
fn a_text_that_occurs_once_is_not_widened() {
    assert_fix("a, b, c", 3, 4, "b", "NEW");
    assert_fix("whole line", 0, 10, "whole line", "NEW");
}

#[test]
fn overlapping_occurrences_are_counted() {
    assert_fix("1, 1, 1", 0, 4, "1, 1,", "NEW,");
    assert_fix("1, 1, 1", 3, 7, " 1, 1", " NEW");
    assert_fix("//// a", 0, 3, "////", "NEW/");
}

#[test]
fn a_text_grows_in_turn_on_the_right_and_on_the_left() {
    assert_fix("(b) [b]", 1, 2, "b)", "NEW)");
    assert_fix("(b) [b)", 5, 6, "[b)", "[NEW)");
    assert_fix("(b) c [b) d", 7, 8, "[b)", "[NEW)");
    assert_fix("(b) c (b) d", 7, 8, " (b) ", " (NEW) ");
}

#[test]
fn a_text_grows_on_the_other_side_when_one_end_of_the_line_is_reached() {
    assert_fix("a a a", 0, 1, "a a ", "NEW a ");
    assert_fix("a a a", 4, 5, " a a", " a NEW");
    assert_fix("aaa", 1, 2, "aaa", "aNEWa");
}

#[test]
fn a_text_grows_by_whole_characters() {
    assert_fix("é→é→", 0, 2, "é→é", "NEW→é");
    assert_fix("→é→é", 8, 10, "é→é", "é→NEW");
}

#[test]
fn a_correction_of_several_lines_has_no_fix() {
    assert_eq!(fix_in("a\nb\n", 0, 3), None);
    assert_eq!(fix_in("a\nb\n", 0, 2), None);
}

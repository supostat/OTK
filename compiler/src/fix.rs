use crate::source_file::SourceFile;
use crate::span::Span;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fix {
    pub line: usize,
    pub replace: String,
    pub with: String,
}

impl Fix {
    pub fn of_single_occurrence(
        source: &SourceFile,
        corrected: Span,
        correction: &str,
    ) -> Option<Fix> {
        if source.text_of(corrected).contains('\n') {
            return None;
        }
        let line = source.line_of(corrected.start);
        let text = source.line_text(line);
        let start = source.line_before(corrected.start).len();
        let end = start + corrected.end - corrected.start;
        let widened = widened_to_single_occurrence(text, Span { start, end });
        Some(Fix {
            line,
            replace: String::from(&text[widened.start..widened.end]),
            with: format!(
                "{}{correction}{}",
                &text[widened.start..start],
                &text[end..widened.end]
            ),
        })
    }
}

fn widened_to_single_occurrence(line: &str, corrected: Span) -> Span {
    if occurs_once(line, corrected) {
        return corrected;
    }
    let widened = widened_spans(line, corrected);
    widened[widened.partition_point(|span| !occurs_once(line, *span))]
}

fn occurs_once(line: &str, span: Span) -> bool {
    let text = &line[span.start..span.end];
    line.find(text) == Some(span.start) && !line[next_boundary(line, span.start)..].contains(text)
}

fn widened_spans(line: &str, corrected: Span) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut span = corrected;
    let mut is_turn_of_the_right = true;
    while span.start > 0 || span.end < line.len() {
        if span.start == 0 || is_turn_of_the_right && span.end < line.len() {
            span.end = next_boundary(line, span.end);
        } else {
            span.start = line.floor_char_boundary(span.start - 1);
        }
        spans.push(span);
        is_turn_of_the_right = !is_turn_of_the_right;
    }
    spans
}

fn next_boundary(line: &str, offset: usize) -> usize {
    line.ceil_char_boundary(offset + 1)
}

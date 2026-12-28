use std::mem;

use crate::formatter::layout::Layout;
use crate::formatter::layout_piece::LayoutPiece;
use crate::source_file::SourceFile;
use crate::span::Span;

const INDENTATION: &str = "    ";
const MAXIMUM_WIDTH: usize = 100;

pub struct LineWriter {
    comments: Vec<Span>,
    next_comment: usize,
    text: String,
    line: String,
    line_width: usize,
    indentation: usize,
    comment_indentation: usize,
}

impl LineWriter {
    pub fn new(comments: Vec<Span>) -> LineWriter {
        LineWriter {
            comments,
            next_comment: 0,
            text: String::new(),
            line: String::new(),
            line_width: 0,
            indentation: 0,
            comment_indentation: 0,
        }
    }

    pub fn written_text(&mut self, source: &SourceFile, layout: &Layout) -> String {
        self.write_pieces(source, &layout.pieces);
        mem::take(&mut self.text)
    }

    pub fn detached_comment_groups(
        &mut self,
        source: &SourceFile,
        declaration_start: usize,
    ) -> Vec<String> {
        let declaration_line = source.line_of(declaration_start);
        let mut groups = Vec::new();
        while let Some(last) = self.last_of_next_group(source, declaration_start)
            && source.line_of(self.comments[last].start) + 1 < declaration_line
        {
            groups.push(self.comment_group(source, last));
        }
        groups
    }

    pub fn remaining_comment_groups(&mut self, source: &SourceFile) -> Vec<String> {
        let mut groups = Vec::new();
        while let Some(last) = self.last_of_next_group(source, source.text.len()) {
            groups.push(self.comment_group(source, last));
        }
        groups
    }

    fn last_of_next_group(&self, source: &SourceFile, end: usize) -> Option<usize> {
        let mut last = self.next_comment;
        if self.comments.get(last)?.start >= end {
            return None;
        }
        while let Some(following) = self.comments.get(last + 1)
            && following.start < end
            && source.line_of(following.start) == source.line_of(self.comments[last].start) + 1
        {
            last += 1;
        }
        Some(last)
    }

    fn comment_group(&mut self, source: &SourceFile, last: usize) -> String {
        self.write_comments_before(source, self.comments[last].end, 0);
        mem::take(&mut self.text)
    }

    fn write_pieces(&mut self, source: &SourceFile, pieces: &[LayoutPiece]) {
        for (index, piece) in pieces.iter().enumerate() {
            match piece {
                LayoutPiece::Text(text) => self.extend_line(text),
                LayoutPiece::LineEnd { source_end } => self.end_line(source, *source_end),
                LayoutPiece::BlockStart => {
                    self.indentation += 1;
                    self.comment_indentation = self.indentation;
                }
                LayoutPiece::BlockEnd { closing_delimiter } => {
                    self.write_comments_before(source, *closing_delimiter, self.indentation);
                    self.indentation -= 1;
                }
                LayoutPiece::Choice {
                    one_line,
                    several_lines,
                    body,
                } => {
                    let following = &pieces[index + 1..];
                    if self.fits_on_the_line(source, one_line, following) {
                        self.extend_line(one_line);
                    } else {
                        self.write_comments_outside(source, *body, following);
                        self.write_pieces(source, several_lines);
                    }
                }
            }
        }
    }

    fn extend_line(&mut self, text: &str) {
        self.line.push_str(text);
        self.line_width += text.chars().count();
    }

    fn end_line(&mut self, source: &SourceFile, source_end: usize) {
        self.write_comments_before(source, source_end, self.comment_indentation);
        let line = mem::take(&mut self.line);
        self.text.push_str(&INDENTATION.repeat(self.indentation));
        self.text.push_str(&line);
        if let Some(comment) = self.comment_after_line(source, source_end) {
            self.text.push(' ');
            self.text
                .push_str(source.text_without_trailing_blanks(comment));
            self.next_comment += 1;
        }
        self.text.push('\n');
        self.line_width = 0;
        self.comment_indentation = self.indentation;
    }

    fn write_comments_outside(
        &mut self,
        source: &SourceFile,
        body: Span,
        following: &[LayoutPiece],
    ) {
        self.write_comments_before(source, body.start, self.comment_indentation);
        let next_comment = self.comments.get(self.next_comment);
        let has_comment_in_body = next_comment.is_some_and(|comment| comment.start < body.end);
        if !has_comment_in_body && let Some(line_end) = LayoutPiece::first_line_end(following) {
            self.write_comments_before(source, line_end, self.comment_indentation);
        }
    }

    fn write_comments_before(&mut self, source: &SourceFile, offset: usize, indentation: usize) {
        while let Some(comment) = self.comments.get(self.next_comment)
            && comment.start < offset
        {
            self.text.push_str(&INDENTATION.repeat(indentation));
            self.text
                .push_str(source.text_without_trailing_blanks(*comment));
            self.text.push('\n');
            self.next_comment += 1;
        }
    }

    fn comment_after_line(&self, source: &SourceFile, source_end: usize) -> Option<Span> {
        let next = self
            .comments
            .partition_point(|comment| comment.start < source_end);
        let comment = *self.comments.get(next)?;
        let text_between = &source.text[source_end..comment.start];
        let follows_line = text_between
            .chars()
            .all(|character| matches!(character, ' ' | '\t' | '\r' | '\n' | ','));
        if follows_line && !source.starts_line(comment.start) {
            Some(comment)
        } else {
            None
        }
    }

    fn fits_on_the_line(
        &self,
        source: &SourceFile,
        one_line: &str,
        following: &[LayoutPiece],
    ) -> bool {
        let width_before = INDENTATION.len() * self.indentation + self.line_width;
        let width_after = self.width_until_line_end(source, following);
        width_before + one_line.chars().count() + width_after <= MAXIMUM_WIDTH
    }

    fn width_until_line_end(&self, source: &SourceFile, pieces: &[LayoutPiece]) -> usize {
        let mut width = 0;
        for piece in pieces {
            match piece {
                LayoutPiece::Text(text) => width += text.chars().count(),
                LayoutPiece::Choice { several_lines, .. } => {
                    return width + self.width_until_line_end(source, several_lines);
                }
                LayoutPiece::LineEnd { source_end } => {
                    if let Some(comment) = self.comment_after_line(source, *source_end) {
                        let comment_text = source.text_without_trailing_blanks(comment);
                        width += " ".len() + comment_text.chars().count();
                    }
                    return width;
                }
                LayoutPiece::BlockStart | LayoutPiece::BlockEnd { .. } => {}
            }
        }
        width
    }
}

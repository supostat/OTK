use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::position::Position;
use crate::span::Span;

pub const BLANKS: [char; 3] = [' ', '\t', '\r'];

pub struct SourceFile {
    pub path: String,
    pub text: String,
    line_starts: Vec<usize>,
}

impl SourceFile {
    pub fn new(path: String, text: String) -> SourceFile {
        let mut line_starts = vec![0];
        for (offset, _) in text.match_indices('\n') {
            line_starts.push(offset + 1);
        }
        SourceFile {
            path,
            text,
            line_starts,
        }
    }

    pub fn decode(path: String, bytes: Vec<u8>) -> Result<SourceFile, Vec<Diagnostic>> {
        match String::from_utf8(bytes) {
            Ok(text) => Ok(SourceFile::new(path, text)),
            Err(error) => {
                let bad_byte_offset = error.utf8_error().valid_up_to();
                let bad_byte = error.as_bytes()[bad_byte_offset];
                let text_before = String::from_utf8_lossy(&error.as_bytes()[..bad_byte_offset]);
                let readable_part = SourceFile::new(path, text_before.into_owned());
                let position = readable_part.position(bad_byte_offset);
                Err(vec![Diagnostic {
                    code: DiagnosticCode::InvalidUtf8,
                    file: readable_part.path,
                    line: position.line,
                    col: position.column,
                    message: format!(
                        "byte 0x{bad_byte:02X} is not valid UTF-8; the file is not checked further"
                    ),
                    fix: None,
                }])
            }
        }
    }

    pub fn byte_at(&self, offset: usize) -> Option<u8> {
        self.text.as_bytes().get(offset).copied()
    }

    pub fn text_of(&self, span: Span) -> &str {
        &self.text[span.start..span.end]
    }

    pub fn texts_of(&self, spans: &[Span]) -> BTreeSet<&str> {
        let mut texts = BTreeSet::new();
        for span in spans {
            texts.insert(self.text_of(*span));
        }
        texts
    }

    pub fn text_without_trailing_blanks(&self, span: Span) -> &str {
        self.text_of(span).trim_end_matches(BLANKS)
    }

    pub fn dotted_text(&self, path: &[Span]) -> String {
        let mut names = Vec::new();
        for name in path {
            names.push(self.text_of(*name));
        }
        names.join(".")
    }

    pub fn line_end(&self, offset: usize) -> usize {
        match self.text[offset..].find('\n') {
            Some(distance) => offset + distance,
            None => self.text.len(),
        }
    }

    pub fn position(&self, offset: usize) -> Position {
        Position {
            line: self.line_of(offset),
            column: self.line_before(offset).chars().count() + 1,
        }
    }

    pub fn line_of(&self, offset: usize) -> usize {
        self.line_starts.partition_point(|start| *start <= offset)
    }

    pub fn line_before(&self, offset: usize) -> &str {
        &self.text[self.line_starts[self.line_of(offset) - 1]..offset]
    }

    pub fn starts_line(&self, offset: usize) -> bool {
        self.line_before(offset).trim().is_empty()
    }

    pub fn line_text(&self, line: usize) -> &str {
        let start = self.line_starts[line - 1];
        &self.text[start..self.line_end(start)]
    }
}

use super::Parser;
use super::recovery::starts_declaration;
use crate::diagnostic_code::DiagnosticCode;
use crate::fix::Fix;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::syntax_error::SyntaxError;
use crate::token_kind::TokenKind;

const DOCUMENTATION_START: &str = "///";
const COMMENT_START: &str = "//";

impl Parser {
    pub(super) fn parse_documentation(&mut self, source: &SourceFile) -> Vec<Span> {
        let mut lines = Vec::new();
        let item_start = self.start();
        let Some(first) = self.next_documentation_before(item_start) else {
            return lines;
        };
        let documents_nothing = matches!(
            self.kind(),
            TokenKind::KwImport | TokenKind::RBrace | TokenKind::Eof
        );
        if documents_nothing || !source.starts_line(first.start) {
            self.reject_documentation_before(item_start);
            return lines;
        }
        while let Some(line) = self.next_documentation_before(item_start) {
            lines.push(line);
            self.next_documentation += 1;
        }
        lines
    }

    pub(super) fn start_with_documentation(&self, documentation: &[Span]) -> usize {
        match documentation.first() {
            Some(first) => first.start,
            None => self.start(),
        }
    }

    pub(super) fn reject_documentation_before(&mut self, offset: usize) {
        if let Some(first) = self.next_documentation_before(offset) {
            self.misplaced_documentation.push(first.start);
            self.skip_documentation_before(offset);
        }
    }

    pub(super) fn skip_documentation_before(&mut self, offset: usize) {
        while self.next_documentation_before(offset).is_some() {
            self.next_documentation += 1;
        }
    }

    pub(super) fn next_documentation_before(&self, offset: usize) -> Option<Span> {
        let line = *self.documentation.get(self.next_documentation)?;
        (line.start < offset).then_some(line)
    }

    pub(super) fn documentation_of_next_declaration(&self, source: &SourceFile) -> Option<Span> {
        let first = self.next_documentation_before(self.start())?;
        let is_indented = !source.line_before(first.start).is_empty();
        let is_before_declaration = starts_declaration(self.kind());
        (!is_indented && is_before_declaration).then_some(first)
    }
}

pub(super) fn misplaced_documentation(source: &SourceFile, start: usize) -> SyntaxError {
    let slashes = Span {
        start,
        end: start + DOCUMENTATION_START.len(),
    };
    SyntaxError {
        code: DiagnosticCode::MisplacedDocumentation,
        offset: start,
        message: String::from(
            "misplaced documentation comment: it stands on its own line before a declaration, \
             a struct field or an enum variant",
        ),
        fix: Fix::of_single_occurrence(source, slashes, COMMENT_START),
    }
}

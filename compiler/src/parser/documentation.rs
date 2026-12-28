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
    pub(super) fn parse_documentation(
        &mut self,
        source: &SourceFile,
    ) -> Result<Vec<Span>, SyntaxError> {
        let start = self.start();
        let mut lines = Vec::new();
        while self.kind() == TokenKind::Doc {
            lines.push(self.advance().span);
        }
        let documents_nothing = matches!(
            self.kind(),
            TokenKind::KwImport | TokenKind::RBrace | TokenKind::Eof
        );
        if !lines.is_empty() && (documents_nothing || !source.starts_line(start)) {
            return Err(misplaced_documentation(source, start));
        }
        Ok(lines)
    }

    pub(super) fn skip_documentation(&mut self) {
        while self.kind() == TokenKind::Doc {
            self.advance();
        }
    }

    pub(super) fn kind_after_documentation(&self, mut distance: usize) -> Option<TokenKind> {
        while self.following_kind(distance) == Some(TokenKind::Doc) {
            distance += 1;
        }
        self.following_kind(distance)
    }

    pub(super) fn is_at_misplaced_documentation(&self, source: &SourceFile) -> bool {
        self.kind() == TokenKind::Doc && !self.is_at_declaration_after_unclosed_body(source)
    }

    fn is_at_declaration_after_unclosed_body(&self, source: &SourceFile) -> bool {
        let is_indented = !source.line_before(self.start()).is_empty();
        let is_before_declaration = self
            .kind_after_documentation(0)
            .is_some_and(starts_declaration);
        self.open_delimiters > 0 && !is_indented && is_before_declaration
    }
}

pub(super) fn misplaced_documentation(source: &SourceFile, start: usize) -> SyntaxError {
    let line = source.line_of(start);
    let occurrences = source.line_text(line).matches(DOCUMENTATION_START).count();
    let fix = if occurrences == 1 {
        Some(Fix {
            line,
            replace: String::from(DOCUMENTATION_START),
            with: String::from(COMMENT_START),
        })
    } else {
        None
    };
    SyntaxError {
        code: DiagnosticCode::MisplacedDocumentation,
        offset: start,
        message: String::from(
            "misplaced documentation comment: it stands on its own line before a declaration, \
             a struct field or an enum variant",
        ),
        fix,
    }
}

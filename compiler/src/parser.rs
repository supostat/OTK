mod compound_assignment;
mod declarations;
mod documentation;
mod expressions;
mod patterns;
mod recovery;
mod specifications;
mod statements;
mod types;

use std::mem;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::lexed_source::LexedSource;
use crate::parser::compound_assignment::compound_assignment;
use crate::parser::documentation::misplaced_documentation;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::syntax::syntax_tree::SyntaxTree;
use crate::syntax_error::SyntaxError;
use crate::token::Token;
use crate::token_kind::TokenKind;

const MAXIMUM_NESTING: usize = 128;

struct Parser {
    lexed: LexedSource,
    position: usize,
    previous_end: usize,
    tree: SyntaxTree,
    open_delimiters: usize,
    condition_level: Option<usize>,
    nesting: usize,
    deepest_nesting: usize,
}

pub fn parse(source: &SourceFile, mut lexed: LexedSource) -> Result<SyntaxTree, Vec<Diagnostic>> {
    let tree = SyntaxTree::new(mem::take(&mut lexed.comments));
    let mut parser = Parser {
        lexed,
        position: 0,
        previous_end: 0,
        tree,
        open_delimiters: 0,
        condition_level: None,
        nesting: 0,
        deepest_nesting: 0,
    };
    let mut diagnostics = Vec::new();
    while parser.kind() != TokenKind::Eof {
        let start = parser.position;
        if let Err(error) = parser.parse_item(source) {
            if error.code == DiagnosticCode::MisplacedDocumentation {
                parser.skip_documentation();
            }
            let mut diagnostic = Diagnostic::at(source, error.code, error.offset, error.message);
            diagnostic.fix = error.fix;
            diagnostics.push(diagnostic);
            parser.skip_to_next_declaration(source, start);
        }
    }
    if diagnostics.is_empty() {
        Ok(parser.tree)
    } else {
        Err(diagnostics)
    }
}

impl Parser {
    fn current(&self) -> Token {
        self.lexed.tokens[self.position]
    }

    fn kind(&self) -> TokenKind {
        self.current().kind
    }

    fn start(&self) -> usize {
        self.current().span.start
    }

    fn following(&self, distance: usize) -> Option<Token> {
        self.lexed.tokens.get(self.position + distance).copied()
    }

    fn following_kind(&self, distance: usize) -> Option<TokenKind> {
        self.following(distance).map(|token| token.kind)
    }

    fn span_from(&self, start: usize) -> Span {
        Span {
            start,
            end: self.previous_end,
        }
    }

    fn advance(&mut self) -> Token {
        let token = self.current();
        match token.kind {
            TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => {
                self.open_delimiters += 1;
            }
            TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                self.open_delimiters -= 1;
            }
            _ => {}
        }
        if token.kind != TokenKind::Eof {
            self.position += 1;
        }
        self.previous_end = token.span.end;
        token
    }

    fn consume(&mut self, kind: TokenKind) -> bool {
        let is_present = self.kind() == kind;
        if is_present {
            self.advance();
        }
        is_present
    }

    fn expect(
        &mut self,
        source: &SourceFile,
        kind: TokenKind,
        expected: &str,
    ) -> Result<Token, SyntaxError> {
        if self.kind() == kind {
            Ok(self.advance())
        } else {
            Err(self.unexpected(source, expected))
        }
    }

    fn end_line(&mut self, source: &SourceFile) -> Result<(), SyntaxError> {
        let is_line_end_hidden_by_unclosed_delimiter = source.starts_line(self.start());
        if self.consume(TokenKind::Newline)
            || self.kind() == TokenKind::Eof
            || is_line_end_hidden_by_unclosed_delimiter
        {
            Ok(())
        } else {
            Err(self.unexpected(source, "the end of the line"))
        }
    }

    fn separate(
        &mut self,
        source: &SourceFile,
        closer: TokenKind,
        expected: &str,
    ) -> Result<(), SyntaxError> {
        let ends_after_line_end =
            self.kind() == TokenKind::Newline && self.kind_after_documentation(1) == Some(closer);
        if ends_after_line_end {
            self.advance();
        }
        if self.kind() == closer || self.consume(TokenKind::Comma) {
            Ok(())
        } else {
            Err(self.unexpected(source, expected))
        }
    }

    fn unexpected(&self, source: &SourceFile, expected: &str) -> SyntaxError {
        if self.is_at_misplaced_documentation(source) {
            return misplaced_documentation(source, self.start());
        }
        if let Some(operator) = self.compound_operator() {
            return compound_assignment(operator, self.start());
        }
        let found = match self.kind() {
            TokenKind::Newline => String::from("the end of the line"),
            TokenKind::Eof => String::from("the end of the file"),
            TokenKind::Doc => String::from("a documentation comment"),
            TokenKind::Text => String::from("a string"),
            _ => format!("`{}`", source.text_of(self.current().span)),
        };
        SyntaxError {
            code: DiagnosticCode::UnexpectedToken,
            offset: self.start(),
            message: format!("expected {expected}, found {found}"),
            fix: None,
        }
    }

    fn enter(&mut self, construct: &str) -> Result<(), SyntaxError> {
        self.nesting += 1;
        self.deepest_nesting = self.deepest_nesting.max(self.nesting);
        check_level(self.nesting, construct, self.start())
    }

    fn leave(&mut self) {
        self.nesting -= 1;
    }

    fn begin_chain(&mut self) -> usize {
        mem::replace(&mut self.deepest_nesting, self.nesting)
    }

    fn extend_chain(&mut self, construct: &str, link_start: usize) -> Result<(), SyntaxError> {
        self.deepest_nesting += 1;
        check_level(self.deepest_nesting, construct, link_start)
    }

    fn end_chain(&mut self, deepest_nesting_before: usize) {
        self.deepest_nesting = self.deepest_nesting.max(deepest_nesting_before);
    }
}

fn check_level(level: usize, construct: &str, offset: usize) -> Result<(), SyntaxError> {
    if level > MAXIMUM_NESTING {
        Err(SyntaxError {
            code: DiagnosticCode::NestingTooDeep,
            offset,
            message: format!("{construct} goes past the bound of {MAXIMUM_NESTING} nested levels"),
            fix: None,
        })
    } else {
        Ok(())
    }
}

fn starts_with_uppercase(source: &SourceFile, token: Token) -> bool {
    source
        .text_of(token.span)
        .starts_with(|first: char| first.is_ascii_uppercase())
}

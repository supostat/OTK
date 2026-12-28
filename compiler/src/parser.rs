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
    documentation: Vec<Span>,
    next_documentation: usize,
    misplaced_documentation: Vec<usize>,
    errors: Vec<SyntaxError>,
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
    let documentation = lexed.take_documentation();
    let mut parser = Parser {
        lexed,
        documentation,
        next_documentation: 0,
        misplaced_documentation: Vec::new(),
        errors: Vec::new(),
        position: 0,
        previous_end: 0,
        tree,
        open_delimiters: 0,
        condition_level: None,
        nesting: 0,
        deepest_nesting: 0,
    };
    while parser.kind() != TokenKind::Eof {
        let start = parser.position;
        if let Err(error) = parser.parse_item(source) {
            if parser.documentation_of_next_declaration(source).is_none() {
                parser.reject_documentation_before(parser.start());
            }
            parser.errors.push(error);
            parser.skip_to_next_declaration(source, start);
        }
    }
    parser.reject_documentation_before(source.text.len());
    parser.into_result(source)
}

impl Parser {
    fn into_result(mut self, source: &SourceFile) -> Result<SyntaxTree, Vec<Diagnostic>> {
        for offset in self.misplaced_documentation {
            self.errors.push(misplaced_documentation(source, offset));
        }
        if self.errors.is_empty() {
            return Ok(self.tree);
        }
        self.errors.sort_by_key(|error| error.offset);
        let mut diagnostics = Vec::new();
        for error in self.errors {
            let mut diagnostic = Diagnostic::at(source, error.code, error.offset, error.message);
            diagnostic.fix = error.fix;
            diagnostics.push(diagnostic);
        }
        Err(diagnostics)
    }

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
        if token.kind != TokenKind::Newline {
            self.reject_documentation_before(token.span.start);
        }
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
            self.kind() == TokenKind::Newline && self.following_kind(1) == Some(closer);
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
        if let Some(operator) = self.compound_operator() {
            return compound_assignment(operator, self.start());
        }
        if let Some(documentation) = self.documentation_of_next_declaration(source) {
            return SyntaxError {
                code: DiagnosticCode::UnexpectedToken,
                offset: documentation.start,
                message: format!("expected {expected}, found a documentation comment"),
                fix: None,
            };
        }
        let found = match self.kind() {
            TokenKind::Newline => String::from("the end of the line"),
            TokenKind::Eof => String::from("the end of the file"),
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

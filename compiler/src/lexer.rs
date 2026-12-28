use crate::built_in_generic_type::is_built_in_generic_type;
use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::fix::Fix;
use crate::lexed_source::LexedSource;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::text_segment::TextSegment;
use crate::token::Token;
use crate::token_kind::TokenKind;

const TEXT_ESCAPES: &[u8] = b"ntr0\\\"$";
const BYTE_ESCAPES: &[u8] = b"ntr0\\'";

struct Lexer {
    offset: usize,
    tokens: Vec<Token>,
    comments: Vec<Span>,
    text_segments: Vec<TextSegment>,
    diagnostics: Vec<Diagnostic>,
    open_delimiters: Vec<TokenKind>,
    pending_newline: Option<Span>,
    open_type_arguments: usize,
    last_token_closes_type_arguments: bool,
    semicolons_of_line: Option<usize>,
    documentation_hiding_line_ends: Vec<usize>,
}

pub fn lex(source: &SourceFile) -> Result<LexedSource, Vec<Diagnostic>> {
    let mut lexer = Lexer {
        offset: 0,
        tokens: Vec::new(),
        comments: Vec::new(),
        text_segments: Vec::new(),
        diagnostics: Vec::new(),
        open_delimiters: Vec::new(),
        pending_newline: None,
        open_type_arguments: 0,
        last_token_closes_type_arguments: false,
        semicolons_of_line: None,
        documentation_hiding_line_ends: Vec::new(),
    };
    while let Some(byte) = source.byte_at(lexer.offset) {
        lexer.scan(source, byte);
    }
    let file_end = Span {
        start: lexer.offset,
        end: lexer.offset,
    };
    lexer.end_line(file_end);
    lexer.push_token(source, TokenKind::Eof, file_end);
    if lexer.diagnostics.is_empty() {
        Ok(LexedSource {
            tokens: lexer.tokens,
            comments: lexer.comments,
            text_segments: lexer.text_segments,
            documentation_hiding_line_ends: lexer.documentation_hiding_line_ends,
        })
    } else {
        Err(lexer.diagnostics)
    }
}

impl Lexer {
    fn scan(&mut self, source: &SourceFile, byte: u8) {
        match byte {
            b' ' | b'\t' | b'\r' => self.offset += 1,
            b'\n' => self.scan_line_end(),
            b'/' if source.byte_at(self.offset + 1) == Some(b'/') => self.scan_comment(source),
            b'"' => self.scan_text(source),
            b'\'' => self.scan_byte(source),
            b'0'..=b'9' => self.scan_number(source),
            b'A'..=b'Z' | b'a'..=b'z' | b'_' => self.scan_word(source),
            b';' => self.reject_semicolons(source),
            _ => self.scan_symbol(source),
        }
    }

    fn scan_line_end(&mut self) {
        let start = self.offset;
        self.offset += 1;
        self.semicolons_of_line = None;
        self.end_line(Span {
            start,
            end: self.offset,
        });
    }

    fn end_line(&mut self, line_end: Span) {
        if self.may_end_line() {
            self.pending_newline = Some(line_end);
        }
    }

    fn may_end_line(&self) -> bool {
        let is_inside_parentheses = matches!(
            self.open_delimiters.last(),
            Some(TokenKind::LParen | TokenKind::LBracket)
        );
        let follows_complete_token = match self.tokens.last() {
            Some(token) => {
                token.kind.may_precede_newline() || self.last_token_closes_type_arguments
            }
            None => false,
        };
        self.pending_newline.is_none() && !is_inside_parentheses && follows_complete_token
    }

    fn push_token(&mut self, source: &SourceFile, kind: TokenKind, span: Span) {
        if let Some(line_end) = self.pending_newline.take()
            && kind != TokenKind::Dot
        {
            self.tokens.push(Token {
                kind: TokenKind::Newline,
                span: line_end,
            });
        }
        self.track_delimiter(kind);
        self.track_type_arguments(source, kind);
        self.tokens.push(Token { kind, span });
    }

    fn track_type_arguments(&mut self, source: &SourceFile, kind: TokenKind) {
        self.last_token_closes_type_arguments =
            kind == TokenKind::Greater && self.open_type_arguments > 0;
        self.open_type_arguments = match kind {
            TokenKind::Less if self.follows_generic_type_name(source) => {
                self.open_type_arguments + 1
            }
            TokenKind::Greater => self.open_type_arguments.saturating_sub(1),
            TokenKind::Ident | TokenKind::Dot | TokenKind::Comma => self.open_type_arguments,
            _ => 0,
        };
    }

    fn follows_generic_type_name(&self, source: &SourceFile) -> bool {
        self.tokens.last().is_some_and(|token| {
            token.kind == TokenKind::Ident
                && (self.open_type_arguments > 0
                    || is_built_in_generic_type(source.text_of(token.span)))
        })
    }

    fn track_delimiter(&mut self, kind: TokenKind) {
        match kind {
            TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => {
                self.open_delimiters.push(kind);
            }
            TokenKind::RParen | TokenKind::RBracket => {
                if self.open_delimiters.last() != Some(&TokenKind::LBrace) {
                    self.open_delimiters.pop();
                }
            }
            TokenKind::RBrace => {
                while let Some(closed) = self.open_delimiters.pop() {
                    if closed == TokenKind::LBrace {
                        break;
                    }
                }
            }
            _ => {}
        }
    }

    fn finish_token(&mut self, source: &SourceFile, kind: TokenKind, start: usize) {
        self.push_token(
            source,
            kind,
            Span {
                start,
                end: self.offset,
            },
        );
    }

    fn scan_comment(&mut self, source: &SourceFile) {
        let start = self.offset;
        let line_end = source.line_end(start);
        self.offset = if source.byte_at(line_end - 1) == Some(b'\r') {
            line_end - 1
        } else {
            line_end
        };
        let comment = Span {
            start,
            end: self.offset,
        };
        if is_documentation(source.text_of(comment)) {
            if self.may_end_line() {
                self.documentation_hiding_line_ends.push(start);
            }
            self.push_token(source, TokenKind::Doc, comment);
        } else {
            self.comments.push(comment);
        }
    }

    fn scan_word(&mut self, source: &SourceFile) {
        let start = self.offset;
        self.skip_word_bytes(source);
        let word = Span {
            start,
            end: self.offset,
        };
        self.push_token(source, TokenKind::of_word(source.text_of(word)), word);
    }

    fn skip_word_bytes(&mut self, source: &SourceFile) {
        while let Some(b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_') = source.byte_at(self.offset)
        {
            self.offset += 1;
        }
    }

    fn skip_digits(&mut self, source: &SourceFile) {
        while let Some(b'0'..=b'9') = source.byte_at(self.offset) {
            self.offset += 1;
        }
    }

    fn skip_hexadecimal_digits(&mut self, source: &SourceFile) {
        while let Some(b'0'..=b'9' | b'A'..=b'F' | b'a'..=b'f') = source.byte_at(self.offset) {
            self.offset += 1;
        }
    }

    fn scan_number(&mut self, source: &SourceFile) {
        let start = self.offset;
        let is_hexadecimal = source.text[start..].starts_with("0x");
        let digits_start = if is_hexadecimal { start + 2 } else { start };
        let mut kind = TokenKind::Int;
        self.offset = digits_start;
        if is_hexadecimal {
            self.skip_hexadecimal_digits(source);
        } else {
            self.skip_digits(source);
            if source.byte_at(self.offset) == Some(b'.')
                && let Some(b'0'..=b'9') = source.byte_at(self.offset + 1)
            {
                kind = TokenKind::Float;
                self.offset += 1;
                self.skip_digits(source);
            }
        }
        let digits = Span {
            start: digits_start,
            end: self.offset,
        };
        self.skip_word_bytes(source);
        let number = source.text_of(Span {
            start,
            end: self.offset,
        });
        if self.offset > digits.end {
            let message = format!("the number `{number}` runs into a letter or an underscore");
            self.report(source, DiagnosticCode::MalformedNumber, start, message);
        } else if digits.start == digits.end {
            let message = format!("`{number}` has no hexadecimal digits");
            self.report(source, DiagnosticCode::MalformedNumber, start, message);
        } else if kind == TokenKind::Int && exceeds_u64(source.text_of(digits), is_hexadecimal) {
            let message = format!("`{number}` is larger than the maximum of `u64`");
            self.report(source, DiagnosticCode::IntegerOutOfRange, start, message);
        } else {
            self.finish_token(source, kind, start);
        }
    }

    fn scan_byte(&mut self, source: &SourceFile) {
        let start = self.offset;
        if source.text[start..].starts_with("'''") {
            self.offset = start + 3;
            let message = String::from("the byte literal of a quote is written `'\\''`");
            self.report(source, DiagnosticCode::InvalidByteLiteral, start, message);
            return;
        }
        let Some(closing_quote) = find_closing_quote(source, start + 1, b'\'') else {
            self.offset = source.line_end(start);
            let message = String::from("the byte literal has no closing quote on its line");
            self.report(source, DiagnosticCode::InvalidByteLiteral, start, message);
            return;
        };
        self.offset = closing_quote + 1;
        let content = source.text_of(Span {
            start: start + 1,
            end: closing_quote,
        });
        match content.as_bytes() {
            [b'\\', escaped, ..] if !BYTE_ESCAPES.contains(escaped) => {
                self.report_escape(source, start + 1, "a byte literal");
            }
            [b'\\', _] => self.finish_token(source, TokenKind::Byte, start),
            [byte] if byte.is_ascii() => self.finish_token(source, TokenKind::Byte, start),
            _ => {
                let message = String::from(
                    "a byte literal holds exactly one ASCII character or one byte escape",
                );
                self.report(source, DiagnosticCode::InvalidByteLiteral, start, message);
            }
        }
    }

    fn scan_text(&mut self, source: &SourceFile) {
        let start = self.offset;
        let Some(closing_quote) = find_closing_quote(source, start + 1, b'"') else {
            self.offset = source.line_end(start);
            let message = String::from("the string has no closing quote on its line");
            self.report(source, DiagnosticCode::UnterminatedString, start, message);
            return;
        };
        self.split_text(
            source,
            Span {
                start: start + 1,
                end: closing_quote,
            },
        );
        self.offset = closing_quote + 1;
        self.finish_token(source, TokenKind::Text, start);
    }

    fn split_text(&mut self, source: &SourceFile, content: Span) {
        let mut literal_start = content.start;
        let mut offset = content.start;
        while offset < content.end {
            let next = source.byte_at(offset + 1);
            match source.byte_at(offset) {
                Some(b'\\') => {
                    if !next.is_some_and(|escaped| TEXT_ESCAPES.contains(&escaped)) {
                        self.report_escape(source, offset, "a string");
                    }
                    offset += 2;
                }
                Some(b'$') if next == Some(b'{') => {
                    self.push_literal_segment(literal_start, offset);
                    offset = self.scan_interpolation(source, offset, content.end);
                    literal_start = offset;
                }
                _ => offset += 1,
            }
        }
        self.push_literal_segment(literal_start, content.end);
    }

    fn push_literal_segment(&mut self, start: usize, end: usize) {
        if start < end {
            self.text_segments
                .push(TextSegment::Literal(Span { start, end }));
        }
    }

    fn scan_interpolation(&mut self, source: &SourceFile, start: usize, text_end: usize) -> usize {
        let path_start = start + 2;
        let rest = source.text_of(Span {
            start: path_start,
            end: text_end,
        });
        let Some(path_length) = rest.find('}') else {
            let message = String::from("`${` has no closing `}` in its string");
            self.report(source, DiagnosticCode::InvalidInterpolation, start, message);
            return text_end;
        };
        let path = Span {
            start: path_start,
            end: path_start + path_length,
        };
        if is_field_path(source.text_of(path)) {
            self.text_segments.push(TextSegment::Path(path));
        } else {
            let message = format!(
                "`${{{}}}` does not hold a name or a field path such as `user.name`",
                printable(source.text_of(path))
            );
            self.report(source, DiagnosticCode::InvalidInterpolation, start, message);
        }
        path.end + 1
    }

    fn scan_symbol(&mut self, source: &SourceFile) {
        match symbol_at(source, self.offset) {
            Some(symbol) => {
                self.offset = symbol.span.end;
                self.push_token(source, symbol.kind, symbol.span);
            }
            None => self.reject_unexpected_characters(source),
        }
    }

    fn reject_semicolons(&mut self, source: &SourceFile) {
        let mut diagnostic = Diagnostic::at(
            source,
            DiagnosticCode::UnexpectedCharacter,
            self.offset,
            String::from("unexpected `;`: a statement ends at the end of its line"),
        );
        while source.byte_at(self.offset) == Some(b';') {
            self.offset += 1;
        }
        let semicolons_of_line = *self
            .semicolons_of_line
            .get_or_insert_with(|| source.line_text(diagnostic.line).matches(';').count());
        if semicolons_of_line == 1 {
            diagnostic.fix = Some(Fix {
                line: diagnostic.line,
                replace: String::from(";"),
                with: String::new(),
            });
        }
        self.diagnostics.push(diagnostic);
    }

    fn reject_unexpected_characters(&mut self, source: &SourceFile) {
        let start = self.offset;
        while is_unexpected_character(source, self.offset) {
            self.offset += 1;
        }
        let characters = source.text_of(Span {
            start,
            end: self.offset,
        });
        let mut message = format!("unexpected `{}`", printable(characters));
        if !characters.is_ascii() {
            message.push_str(": only comments and strings may hold non-ASCII characters");
        }
        self.report(source, DiagnosticCode::UnexpectedCharacter, start, message);
    }

    fn report_escape(&mut self, source: &SourceFile, backslash: usize, literal: &str) {
        let escape = source.text_of(Span {
            start: backslash,
            end: source.text.ceil_char_boundary(backslash + 2),
        });
        let message = format!("`{}` is not an escape of {literal}", printable(escape));
        self.report(source, DiagnosticCode::InvalidEscape, backslash, message);
    }

    fn report(
        &mut self,
        source: &SourceFile,
        code: DiagnosticCode,
        offset: usize,
        message: String,
    ) {
        self.diagnostics
            .push(Diagnostic::at(source, code, offset, message));
    }
}

fn is_documentation(comment: &str) -> bool {
    comment.starts_with("///") && !comment.starts_with("////")
}

fn is_unexpected_character(source: &SourceFile, offset: usize) -> bool {
    match source.byte_at(offset) {
        None | Some(b' ' | b'\t' | b'\r' | b'\n' | b';' | b'"' | b'\'') => false,
        Some(b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z' | b'_') => false,
        Some(_) => symbol_at(source, offset).is_none(),
    }
}

fn symbol_at(source: &SourceFile, start: usize) -> Option<Token> {
    let (kind, length) = match (source.byte_at(start)?, source.byte_at(start + 1)) {
        (b'|', Some(b'|')) => (TokenKind::PipePipe, 2),
        (b'&', Some(b'&')) => (TokenKind::AmpAmp, 2),
        (b'=', Some(b'=')) => (TokenKind::Eq, 2),
        (b'=', Some(b'>')) => (TokenKind::FatArrow, 2),
        (b'!', Some(b'=')) => (TokenKind::NotEq, 2),
        (b'<', Some(b'=')) => (TokenKind::LessEq, 2),
        (b'>', Some(b'=')) => (TokenKind::GreaterEq, 2),
        (b'-', Some(b'>')) => (TokenKind::Arrow, 2),
        (b'.', Some(b'.')) => (TokenKind::DotDot, 2),
        (b'|', _) => (TokenKind::Pipe, 1),
        (b'=', _) => (TokenKind::Assign, 1),
        (b'!', _) => (TokenKind::Not, 1),
        (b'<', _) => (TokenKind::Less, 1),
        (b'>', _) => (TokenKind::Greater, 1),
        (b'-', _) => (TokenKind::Minus, 1),
        (b'.', _) => (TokenKind::Dot, 1),
        (b'+', _) => (TokenKind::Plus, 1),
        (b'*', _) => (TokenKind::Star, 1),
        (b'/', _) => (TokenKind::Slash, 1),
        (b'%', _) => (TokenKind::Percent, 1),
        (b'(', _) => (TokenKind::LParen, 1),
        (b')', _) => (TokenKind::RParen, 1),
        (b'[', _) => (TokenKind::LBracket, 1),
        (b']', _) => (TokenKind::RBracket, 1),
        (b'{', _) => (TokenKind::LBrace, 1),
        (b'}', _) => (TokenKind::RBrace, 1),
        (b',', _) => (TokenKind::Comma, 1),
        (b':', _) => (TokenKind::Colon, 1),
        (b'@', _) => (TokenKind::At, 1),
        (b'?', _) => (TokenKind::Question, 1),
        _ => return None,
    };
    let span = Span {
        start,
        end: start + length,
    };
    Some(Token { kind, span })
}

fn find_closing_quote(source: &SourceFile, content_start: usize, quote: u8) -> Option<usize> {
    let mut offset = content_start;
    loop {
        match source.byte_at(offset) {
            None | Some(b'\n') => return None,
            Some(b'\\') if source.byte_at(offset + 1) != Some(b'\n') => offset += 2,
            Some(byte) if byte == quote => return Some(offset),
            _ => offset += 1,
        }
    }
}

fn exceeds_u64(digits: &str, is_hexadecimal: bool) -> bool {
    let radix = if is_hexadecimal { 16 } else { 10 };
    u64::from_str_radix(digits, radix).is_err()
}

fn is_field_path(path: &str) -> bool {
    let mut fields = path.split('.');
    let starts_with_name = fields
        .next()
        .is_some_and(|name| name == "self" || is_identifier(name));
    starts_with_name && fields.all(is_identifier)
}

fn is_identifier(word: &str) -> bool {
    let starts_like_name =
        word.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_');
    let has_only_word_bytes = word
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
    starts_like_name && has_only_word_bytes && TokenKind::of_word(word) == TokenKind::Ident
}

fn printable(characters: &str) -> String {
    if characters.bytes().all(|byte| byte.is_ascii_graphic()) {
        String::from(characters)
    } else {
        characters.escape_debug().to_string().replace(r"\\", r"\")
    }
}

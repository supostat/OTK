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
    };
    while let Some(byte) = source.byte_at(lexer.offset) {
        lexer.scan(source, byte);
    }
    let file_end = Span {
        start: lexer.offset,
        end: lexer.offset,
    };
    lexer.end_line(file_end);
    lexer.push_token(TokenKind::Eof, file_end);
    if lexer.diagnostics.is_empty() {
        Ok(LexedSource {
            tokens: lexer.tokens,
            comments: lexer.comments,
            text_segments: lexer.text_segments,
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
            _ => self.scan_symbol(source, byte),
        }
    }

    fn scan_line_end(&mut self) {
        let start = self.offset;
        self.offset += 1;
        self.end_line(Span {
            start,
            end: self.offset,
        });
    }

    fn end_line(&mut self, line_end: Span) {
        let is_inside_parentheses = matches!(
            self.open_delimiters.last(),
            Some(TokenKind::LParen | TokenKind::LBracket)
        );
        let follows_complete_token = match self.tokens.last() {
            Some(token) => token.kind.may_precede_newline(),
            None => false,
        };
        if self.pending_newline.is_none() && !is_inside_parentheses && follows_complete_token {
            self.pending_newline = Some(line_end);
        }
    }

    fn push_token(&mut self, kind: TokenKind, span: Span) {
        if let Some(line_end) = self.pending_newline.take()
            && kind != TokenKind::Dot
        {
            self.tokens.push(Token {
                kind: TokenKind::Newline,
                span: line_end,
            });
        }
        self.track_delimiter(kind);
        self.tokens.push(Token { kind, span });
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

    fn finish_token(&mut self, kind: TokenKind, start: usize) {
        self.push_token(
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
        if source.text_of(comment).starts_with("///") {
            self.push_token(TokenKind::Doc, comment);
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
        self.push_token(TokenKind::of_word(source.text_of(word)), word);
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
            self.finish_token(kind, start);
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
            [b'\\', _] => self.finish_token(TokenKind::Byte, start),
            [byte] if byte.is_ascii() => self.finish_token(TokenKind::Byte, start),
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
        self.finish_token(TokenKind::Text, start);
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

    fn scan_symbol(&mut self, source: &SourceFile, byte: u8) {
        let start = self.offset;
        let (kind, length) = match (byte, source.byte_at(start + 1)) {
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
            (b';', _) => {
                self.reject_semicolon(source);
                return;
            }
            _ => {
                self.reject_unexpected_characters(source);
                return;
            }
        };
        self.offset += length;
        self.finish_token(kind, start);
    }

    fn reject_semicolon(&mut self, source: &SourceFile) {
        let mut diagnostic = diagnostic_at(
            source,
            DiagnosticCode::UnexpectedCharacter,
            self.offset,
            String::from("unexpected `;`: a statement ends at the end of its line"),
        );
        self.offset += 1;
        if source.line_text(diagnostic.line).matches(';').count() == 1 {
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
        self.offset += 1;
        let is_ascii = source.text.is_char_boundary(self.offset);
        if !is_ascii {
            while source
                .byte_at(self.offset)
                .is_some_and(|byte| !byte.is_ascii())
            {
                self.offset += 1;
            }
        }
        let characters = printable(source.text_of(Span {
            start,
            end: self.offset,
        }));
        let message = if is_ascii {
            format!("unexpected `{characters}`")
        } else {
            format!(
                "unexpected `{characters}`: only comments and strings may hold non-ASCII characters"
            )
        };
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
            .push(diagnostic_at(source, code, offset, message));
    }
}

fn diagnostic_at(
    source: &SourceFile,
    code: DiagnosticCode,
    offset: usize,
    message: String,
) -> Diagnostic {
    let position = source.position(offset);
    Diagnostic {
        code,
        file: source.path.clone(),
        line: position.line,
        col: position.column,
        message,
        fix: None,
    }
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
        characters.escape_debug().to_string()
    }
}

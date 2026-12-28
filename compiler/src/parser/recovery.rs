use super::Parser;
use crate::source_file::SourceFile;
use crate::token::Token;
use crate::token_kind::TokenKind;

impl Parser {
    pub(super) fn skip_to_next_declaration(&mut self, source: &SourceFile, failed_start: usize) {
        let mut open_delimiters: usize = 0;
        let mut skips_specified_function = self.failed_inside_specification(failed_start);
        let mut position = failed_start;
        loop {
            let token = self.lexed.tokens[position];
            if token.kind == TokenKind::Eof {
                break;
            }
            let can_resume = position > failed_start
                && position >= self.position
                && starts_item(token.kind)
                && is_at_top_level(source, token, open_delimiters);
            if can_resume {
                let is_specified_function = matches!(
                    token.kind,
                    TokenKind::KwPub | TokenKind::KwFn | TokenKind::KwTest
                );
                if !(skips_specified_function && is_specified_function) {
                    break;
                }
                skips_specified_function = false;
            }
            match token.kind {
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => open_delimiters += 1,
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                    open_delimiters = open_delimiters.saturating_sub(1);
                }
                _ => {}
            }
            position += 1;
        }
        self.position = position;
    }

    fn failed_inside_specification(&self, failed_start: usize) -> bool {
        let parsed = &self.lexed.tokens[failed_start..self.position];
        let has_specification = parsed.iter().any(|token| token.kind == TokenKind::At);
        let has_reached_function = parsed
            .iter()
            .any(|token| matches!(token.kind, TokenKind::KwFn | TokenKind::KwTest));
        has_specification && !has_reached_function
    }
}

fn starts_item(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::Doc | TokenKind::KwImport) || starts_declaration(kind)
}

pub(super) fn starts_declaration(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::At
            | TokenKind::KwPub
            | TokenKind::KwConst
            | TokenKind::KwStruct
            | TokenKind::KwEnum
            | TokenKind::KwType
            | TokenKind::KwFn
            | TokenKind::KwTest
    )
}

fn is_at_top_level(source: &SourceFile, token: Token, open_delimiters: usize) -> bool {
    let is_indented = !source.line_before(token.span.start).is_empty();
    let follows_unclosed_body = !is_indented && token.kind != TokenKind::Doc;
    source.starts_line(token.span.start) && (open_delimiters == 0 || follows_unclosed_body)
}

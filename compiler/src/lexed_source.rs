use std::mem;

use crate::span::Span;
use crate::text_segment::TextSegment;
use crate::token::Token;
use crate::token_kind::TokenKind;

#[derive(Debug)]
pub struct LexedSource {
    pub tokens: Vec<Token>,
    pub comments: Vec<Span>,
    pub text_segments: Vec<TextSegment>,
    pub documentation_hiding_line_ends: Vec<usize>,
}

impl LexedSource {
    pub fn take_documentation(&mut self) -> Vec<Span> {
        let mut documentation = Vec::new();
        let mut hidden_line_end = None;
        for token in mem::take(&mut self.tokens) {
            if token.kind == TokenKind::Doc {
                if self.hides_line_end(token) {
                    hidden_line_end = Some(token.span.end);
                }
                documentation.push(token.span);
                continue;
            }
            let hidden_line_end = hidden_line_end.take();
            if token.kind == TokenKind::Dot {
                self.tokens
                    .pop_if(|previous| previous.kind == TokenKind::Newline);
            } else if let Some(offset) = hidden_line_end {
                self.tokens.push(Token {
                    kind: TokenKind::Newline,
                    span: Span {
                        start: offset,
                        end: offset,
                    },
                });
            }
            self.tokens.push(token);
        }
        documentation
    }

    fn hides_line_end(&self, documentation: Token) -> bool {
        self.documentation_hiding_line_ends
            .binary_search(&documentation.span.start)
            .is_ok()
    }

    pub fn segments_of(&self, text: Token) -> &[TextSegment] {
        let first = self
            .text_segments
            .partition_point(|segment| segment.span().start < text.span.start);
        let after_last = self
            .text_segments
            .partition_point(|segment| segment.span().start < text.span.end);
        &self.text_segments[first..after_last]
    }
}

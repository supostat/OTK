use crate::span::Span;
use crate::text_segment::TextSegment;
use crate::token::Token;

#[derive(Debug)]
pub struct LexedSource {
    pub tokens: Vec<Token>,
    pub comments: Vec<Span>,
    pub text_segments: Vec<TextSegment>,
}

impl LexedSource {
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

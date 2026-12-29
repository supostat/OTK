use crate::span::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextSegment {
    Literal(Span),
    Path(Span),
}

impl TextSegment {
    pub fn span(self) -> Span {
        match self {
            TextSegment::Literal(span) | TextSegment::Path(span) => span,
        }
    }
}

pub fn has_interpolation(segments: &[TextSegment]) -> bool {
    segments
        .iter()
        .any(|segment| matches!(segment, TextSegment::Path(_)))
}

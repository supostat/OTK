use crate::span::Span;

pub enum LayoutPiece {
    Text(String),
    LineEnd {
        source_end: usize,
    },
    BlockStart,
    BlockEnd {
        closing_delimiter: usize,
    },
    Choice {
        one_line: String,
        several_lines: Vec<LayoutPiece>,
        body: Span,
    },
}

impl LayoutPiece {
    pub fn first_line_end(pieces: &[LayoutPiece]) -> Option<usize> {
        pieces.iter().find_map(|piece| match piece {
            LayoutPiece::LineEnd { source_end } => Some(*source_end),
            _ => None,
        })
    }
}

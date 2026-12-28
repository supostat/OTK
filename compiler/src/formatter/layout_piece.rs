#[derive(Clone)]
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
    },
}

use crate::formatter::layout_piece::LayoutPiece;
use crate::span::Span;

pub struct Layout {
    pub pieces: Vec<LayoutPiece>,
}

impl Layout {
    pub fn new() -> Layout {
        Layout { pieces: Vec::new() }
    }

    pub fn text(&mut self, text: &str) {
        if let Some(LayoutPiece::Text(last)) = self.pieces.last_mut() {
            last.push_str(text);
        } else {
            self.pieces.push(LayoutPiece::Text(String::from(text)));
        }
    }

    pub fn separate(&mut self, index: usize, separator: &str) {
        if index > 0 {
            self.text(separator);
        }
    }

    pub fn append(&mut self, layout: Layout) {
        self.pieces.extend(layout.pieces);
    }

    pub fn end_line(&mut self, source_end: usize) {
        self.pieces.push(LayoutPiece::LineEnd { source_end });
    }

    pub fn open_block(&mut self, delimiter: &str, body: Span) {
        self.open_lines(delimiter, body.start + delimiter.len());
    }

    pub fn open_list(&mut self, delimiter: &str, body: Span) {
        self.open_lines(delimiter, body.start);
    }

    pub fn close_block(&mut self, delimiter: &str, body: Span) {
        self.pieces.push(LayoutPiece::BlockEnd {
            closing_delimiter: body.end - delimiter.len(),
        });
        self.text(delimiter);
    }

    pub fn choose(&mut self, one_line: Option<String>, several_lines: Layout, body: Span) {
        match one_line {
            Some(one_line) => self.pieces.push(LayoutPiece::Choice {
                one_line,
                several_lines: several_lines.pieces,
                body,
            }),
            None => self.append(several_lines),
        }
    }

    pub fn first_line_end(&self) -> Option<usize> {
        LayoutPiece::first_line_end(&self.pieces)
    }

    pub fn is_plain_text(&self) -> bool {
        self.pieces
            .iter()
            .all(|piece| matches!(piece, LayoutPiece::Text(_)))
    }

    pub fn text_of_one_line(&self) -> Option<String> {
        let mut line = String::new();
        for piece in &self.pieces {
            match piece {
                LayoutPiece::Text(text) => line.push_str(text),
                LayoutPiece::Choice { one_line, .. } => line.push_str(one_line),
                LayoutPiece::LineEnd { .. }
                | LayoutPiece::BlockStart
                | LayoutPiece::BlockEnd { .. } => return None,
            }
        }
        Some(line)
    }

    fn open_lines(&mut self, delimiter: &str, source_end: usize) {
        self.text(delimiter);
        self.end_line(source_end);
        self.pieces.push(LayoutPiece::BlockStart);
    }
}

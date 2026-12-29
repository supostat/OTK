#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    Propagation,
    Try,
}

impl MarkKind {
    pub fn text(self) -> &'static str {
        match self {
            MarkKind::Propagation => "?",
            MarkKind::Try => "try",
        }
    }
}

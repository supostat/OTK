#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassingMode {
    ReadOnly,
    Mutable,
    Move,
}

impl PassingMode {
    pub fn keyword(self) -> Option<&'static str> {
        match self {
            PassingMode::ReadOnly => None,
            PassingMode::Mutable => Some("mut"),
            PassingMode::Move => Some("move"),
        }
    }
}

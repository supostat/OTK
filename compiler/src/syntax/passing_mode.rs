#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassingMode {
    ReadOnly,
    Mutable,
    Move,
}

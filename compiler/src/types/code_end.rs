#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CodeEnd {
    Reached,
    Undecided,
    NeverReached,
}

use crate::effects::mark_kind::MarkKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallMark {
    pub kind: MarkKind,
    pub offset: usize,
}

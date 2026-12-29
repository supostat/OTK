use crate::effects::call_mark::CallMark;
use crate::span::Span;

pub struct MisplacedMark {
    pub mark: CallMark,
    pub operand: Span,
}

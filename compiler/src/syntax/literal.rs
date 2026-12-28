use crate::text_segment::TextSegment;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Literal {
    Integer,
    Float,
    Boolean,
    Byte,
    Text(Vec<TextSegment>),
}

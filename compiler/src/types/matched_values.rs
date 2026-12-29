use crate::types::checked_type_id::CheckedTypeId;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MatchedValues {
    Everything,
    Variant(String),
    ErrorOfType(CheckedTypeId),
    Integer(i128),
    Boolean(bool),
    Text(String),
    Unknown,
}

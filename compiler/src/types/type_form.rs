use crate::integer_type::IntegerType;
use crate::modules::standard_type::StandardType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TypeForm {
    Integer(IntegerType),
    Boolean,
    Text,
    Receiver,
    Argument(usize),
    Vector(&'static TypeForm),
    Identifier(&'static TypeForm),
    Option(&'static TypeForm),
    Standard(&'static StandardType),
}

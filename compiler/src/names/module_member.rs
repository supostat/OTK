use crate::names::meaning::Meaning;

#[derive(Clone, Copy)]
pub enum ModuleMember {
    Public(Meaning),
    Private,
    Method,
    Missing,
}

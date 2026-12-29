use crate::types::type_form::TypeForm;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StandardVariant {
    pub name: &'static str,
    pub payload: &'static [TypeForm],
}

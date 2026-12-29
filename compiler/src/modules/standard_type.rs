use crate::modules::standard_variant::StandardVariant;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StandardType {
    pub name: &'static str,
    pub variants: &'static [StandardVariant],
}

impl StandardType {
    pub fn has_variant(&self, name: &str) -> bool {
        for variant in self.variants {
            if variant.name == name {
                return true;
            }
        }
        false
    }
}

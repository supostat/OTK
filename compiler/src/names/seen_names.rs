use std::collections::BTreeMap;

#[derive(Default)]
pub struct SeenNames {
    offsets: BTreeMap<String, usize>,
}

impl SeenNames {
    pub fn first_offset(&mut self, name: &str, offset: usize) -> usize {
        *self.offsets.entry(String::from(name)).or_insert(offset)
    }
}

use std::collections::BTreeMap;

use crate::names::name_check::DISCARD;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::local_type::LocalType;
use crate::types::type_arena::TypeArena;

#[derive(Default)]
pub struct LocalTypes {
    open: Vec<LocalType>,
    indexes: BTreeMap<String, usize>,
}

impl LocalTypes {
    pub fn count(&self) -> usize {
        self.open.len()
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.indexes.get(name).copied()
    }

    pub fn type_of(&self, name: &str) -> Option<CheckedTypeId> {
        let index = self.index_of(name)?;
        Some(self.open[index].checked_type)
    }

    pub fn declare(&mut self, name: &str, checked_type: CheckedTypeId) {
        if name == DISCARD {
            return;
        }
        if let Some(earlier) = self.index_of(name) {
            let local = &mut self.open[earlier];
            if local.checked_type != checked_type {
                local.checked_type = TypeArena::UNKNOWN;
            }
            return;
        }
        self.indexes.insert(String::from(name), self.open.len());
        self.open.push(LocalType {
            name: String::from(name),
            checked_type,
        });
    }

    pub fn close_from(&mut self, first: usize) {
        for local in self.open.split_off(first) {
            self.indexes.remove(&local.name);
        }
    }
}

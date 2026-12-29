use std::collections::BTreeMap;

use crate::names::local::Local;
use crate::names::local_kind::LocalKind;

#[derive(Default)]
pub struct Locals {
    open: Vec<Local>,
    indexes: BTreeMap<String, usize>,
}

impl Locals {
    pub fn count(&self) -> usize {
        self.open.len()
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.indexes.get(name).copied()
    }

    pub fn offset_of(&self, index: usize) -> usize {
        self.open[index].offset
    }

    pub fn declare(&mut self, name: &str, offset: usize, kind: LocalKind) {
        self.indexes.insert(String::from(name), self.open.len());
        self.open.push(Local {
            name: String::from(name),
            offset,
            kind,
            is_assigned: false,
            is_used: kind == LocalKind::Implicit,
        });
    }

    pub fn read(&mut self, name: &str) -> bool {
        let Some(index) = self.index_of(name) else {
            return false;
        };
        self.open[index].is_used = true;
        true
    }

    pub fn assign(&mut self, name: &str) -> bool {
        let Some(index) = self.index_of(name) else {
            return false;
        };
        let local = &mut self.open[index];
        local.is_assigned = true;
        local.is_used = local.is_used || local.kind == LocalKind::MutableParameter;
        true
    }

    pub fn close_from(&mut self, first: usize) -> Vec<Local> {
        let closed = self.open.split_off(first);
        for local in &closed {
            self.indexes.remove(&local.name);
        }
        closed
    }
}

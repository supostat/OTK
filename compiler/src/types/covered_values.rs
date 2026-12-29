use std::collections::{BTreeMap, BTreeSet};

use crate::types::checked_pattern::CheckedPattern;
use crate::types::matched_values::MatchedValues;

pub struct CoveredValues<'a> {
    has_listed_values: bool,
    remaining: BTreeSet<&'a MatchedValues>,
    first_patterns: BTreeMap<&'a MatchedValues, &'a CheckedPattern>,
}

impl<'a> CoveredValues<'a> {
    pub fn none_of(listed: &'a [MatchedValues]) -> CoveredValues<'a> {
        CoveredValues {
            has_listed_values: !listed.is_empty(),
            remaining: listed.iter().collect(),
            first_patterns: BTreeMap::new(),
        }
    }

    pub fn add(&mut self, pattern: &'a CheckedPattern) {
        self.remaining.remove(&pattern.matched);
        self.first_patterns.insert(&pattern.matched, pattern);
    }

    pub fn first_pattern_with(&self, matched: &MatchedValues) -> Option<&'a CheckedPattern> {
        self.first_patterns.get(matched).copied()
    }

    pub fn are_complete(&self) -> bool {
        let has_every_listed_value = self.has_listed_values && self.remaining.is_empty();
        has_every_listed_value || self.first_patterns.contains_key(&MatchedValues::Everything)
    }

    pub fn lacks(&self, listed: &MatchedValues) -> bool {
        self.remaining.contains(listed)
    }
}

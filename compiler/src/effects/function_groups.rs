use crate::connected_groups::connected_groups;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::function_group::FunctionGroup;
use crate::effects::name_use::NameUse;
use crate::names::declaration_id::DeclarationId;

pub struct FunctionGroups<Name> {
    groups: Vec<FunctionGroup<Name>>,
    group_of_node: Vec<usize>,
}

impl<Name: Ord> FunctionGroups<Name> {
    pub fn of(
        facts: &[DeclarationFacts],
        called: &[Vec<usize>],
        names_declared_by: impl Fn(DeclarationId) -> Vec<Name>,
        uses_in: impl Fn(&DeclarationFacts) -> Vec<NameUse<Name>>,
    ) -> FunctionGroups<Name> {
        let mut groups = Vec::new();
        let mut group_of_node = vec![0; facts.len()];
        for members in connected_groups(called) {
            for node in &members {
                group_of_node[*node] = groups.len();
            }
            groups.push(FunctionGroup::of(
                &members,
                facts,
                &names_declared_by,
                &uses_in,
            ));
        }
        FunctionGroups {
            groups,
            group_of_node,
        }
    }

    pub fn with(&self, node: usize) -> &FunctionGroup<Name> {
        &self.groups[self.group_of_node[node]]
    }
}

use crate::effects::body_facts::BodyFacts;
use crate::modules::module_id::ModuleId;
use crate::names::declaration_id::DeclarationId;
use crate::names::program_names::ProgramNames;

pub struct DeclarationFacts {
    pub module: ModuleId,
    pub position: usize,
    pub id: Option<DeclarationId>,
    pub body: BodyFacts,
}

impl DeclarationFacts {
    pub fn text(&self, names: &ProgramNames) -> String {
        match self.id {
            Some(id) => format!("`{}`", names.declared(id).name),
            None => String::from("this test"),
        }
    }
}

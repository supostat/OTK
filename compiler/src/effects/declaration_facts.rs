use crate::effects::body_facts::BodyFacts;
use crate::modules::module_id::ModuleId;
use crate::names::declaration_id::DeclarationId;

pub struct DeclarationFacts {
    pub module: ModuleId,
    pub position: usize,
    pub id: Option<DeclarationId>,
    pub body: BodyFacts,
}

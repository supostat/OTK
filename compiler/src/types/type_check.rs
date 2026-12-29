use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::modules::module_id::ModuleId;
use crate::names::program_names::ProgramNames;
use crate::source_file::SourceFile;
use crate::syntax::statement_id::StatementId;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::local_types::LocalTypes;
use crate::types::type_arena::TypeArena;

pub struct TypeCheck {
    pub module: ModuleId,
    pub locals: LocalTypes,
    pub loops_with_break: BTreeSet<StatementId>,
    pub returned_type: CheckedTypeId,
    pub is_in_ensures: bool,
    pub errors: Vec<Diagnostic>,
}

impl TypeCheck {
    pub fn of_module(module: ModuleId, loops_with_break: BTreeSet<StatementId>) -> TypeCheck {
        TypeCheck {
            module,
            locals: LocalTypes::default(),
            loops_with_break,
            returned_type: TypeArena::UNKNOWN,
            is_in_ensures: false,
            errors: Vec::new(),
        }
    }

    pub fn declare_local(&mut self, names: &ProgramNames, name: &str, checked_type: CheckedTypeId) {
        let has_the_name_of_a_module = names.module(self.module).module_import(name).is_some();
        let local_type = if has_the_name_of_a_module {
            TypeArena::UNKNOWN
        } else {
            checked_type
        };
        self.locals.declare(name, local_type);
    }

    pub fn report(
        &mut self,
        source: &SourceFile,
        code: DiagnosticCode,
        offset: usize,
        message: String,
    ) {
        self.errors
            .push(Diagnostic::at(source, code, offset, message));
    }
}

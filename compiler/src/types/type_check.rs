use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::effects::body_facts::BodyFacts;
use crate::effects::waiting_pattern::WaitingPattern;
use crate::fix::Fix;
use crate::modules::module_id::ModuleId;
use crate::names::declaration_id::DeclarationId;
use crate::names::program_names::ProgramNames;
use crate::source_file::SourceFile;
use crate::syntax::statement_id::StatementId;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::control_flow::ControlFlow;
use crate::types::held_mismatch::HeldMismatch;
use crate::types::local_types::LocalTypes;
use crate::types::type_arena::TypeArena;
use crate::types::type_giver_id::TypeGiverId;
use crate::types::type_givers::TypeGivers;

pub struct TypeCheck {
    pub module: ModuleId,
    pub locals: LocalTypes,
    pub control_flow: ControlFlow,
    pub givers: TypeGivers,
    pub returned_type: CheckedTypeId,
    pub is_in_ensures: bool,
    pub is_in_condition: bool,
    pub is_under_a_misplaced_mark: bool,
    pub knows_types_of_bare_calls: bool,
    pub keeps_a_bare_call: bool,
    pub has_a_value_that_never_exists: bool,
    pub called_functions: BTreeSet<usize>,
    pub facts: BodyFacts,
    pub errors: Vec<Diagnostic>,
}

impl TypeCheck {
    pub fn of_module(module: ModuleId, loops_with_break: BTreeSet<StatementId>) -> TypeCheck {
        TypeCheck {
            module,
            locals: LocalTypes::default(),
            control_flow: ControlFlow::with_loops(loops_with_break),
            givers: TypeGivers::default(),
            returned_type: TypeArena::UNKNOWN,
            is_in_ensures: false,
            is_in_condition: false,
            is_under_a_misplaced_mark: false,
            knows_types_of_bare_calls: false,
            keeps_a_bare_call: false,
            has_a_value_that_never_exists: false,
            called_functions: BTreeSet::new(),
            facts: BodyFacts::default(),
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

    pub fn value_type(&mut self, found: CheckedTypeId) -> CheckedTypeId {
        if found == TypeArena::NEVER {
            self.has_a_value_that_never_exists = true;
            return TypeArena::UNKNOWN;
        }
        found
    }

    pub fn count_of_mistakes(&self) -> usize {
        self.errors.len()
            + self.givers.count_of_silent_mismatches()
            + self.facts.misplaced_marks.len()
    }

    pub fn close_giver(&mut self, giver: TypeGiverId) {
        self.errors.extend(self.givers.close(giver));
    }

    pub fn add_call_of(&mut self, function: DeclarationId) {
        if function.module == self.module {
            self.called_functions.insert(function.index);
        }
    }

    pub fn add_call_on_an_unknown_type(&mut self, names: &ProgramNames, method: &str) {
        for method in names.methods_named(self.module, method) {
            self.add_call_of(method);
        }
    }

    pub fn report_unless_the_called_function_is_doubtful(
        &mut self,
        source: &SourceFile,
        code: DiagnosticCode,
        offset: usize,
        message: String,
        outcome: CheckedTypeId,
    ) {
        self.facts.waiting_patterns.push(WaitingPattern {
            outcome,
            diagnostic: Diagnostic::at(source, code, offset, message),
        });
    }

    pub fn report_beside(
        &mut self,
        source: &SourceFile,
        giver: TypeGiverId,
        offset: usize,
        message: String,
        message_with_the_giver: String,
    ) {
        let diagnostic = Diagnostic::at(source, DiagnosticCode::TypeMismatch, offset, message);
        let mismatch = HeldMismatch {
            diagnostic,
            message_with_the_giver,
        };
        self.givers.hold(giver, mismatch);
    }

    pub fn report(
        &mut self,
        source: &SourceFile,
        code: DiagnosticCode,
        offset: usize,
        message: String,
    ) {
        self.report_with_fix(source, code, offset, message, None);
    }

    pub fn report_with_fix(
        &mut self,
        source: &SourceFile,
        code: DiagnosticCode,
        offset: usize,
        message: String,
        fix: Option<Fix>,
    ) {
        let mut diagnostic = Diagnostic::at(source, code, offset, message);
        diagnostic.fix = fix;
        self.errors.push(diagnostic);
    }
}

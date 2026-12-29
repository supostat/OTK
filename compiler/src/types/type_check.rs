use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::modules::module_id::ModuleId;
use crate::source_file::SourceFile;

pub struct TypeCheck {
    pub module: ModuleId,
    pub errors: Vec<Diagnostic>,
}

impl TypeCheck {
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

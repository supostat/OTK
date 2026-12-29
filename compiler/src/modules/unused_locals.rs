use crate::diagnostic::Diagnostic;

pub struct UnusedLocals {
    pub declaration: usize,
    pub diagnostics: Vec<Diagnostic>,
}

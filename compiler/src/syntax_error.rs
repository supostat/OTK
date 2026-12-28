use crate::diagnostic_code::DiagnosticCode;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxError {
    pub code: DiagnosticCode,
    pub offset: usize,
    pub message: String,
}

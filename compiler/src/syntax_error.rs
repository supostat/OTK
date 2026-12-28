use crate::diagnostic_code::DiagnosticCode;
use crate::fix::Fix;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxError {
    pub code: DiagnosticCode,
    pub offset: usize,
    pub message: String,
    pub fix: Option<Fix>,
}

use crate::diagnostic_code::DiagnosticCode;
use crate::fix::Fix;
use crate::json_text::json_text;
use crate::position::Position;
use crate::source_file::SourceFile;

const SEVERITY: &str = "error";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub file: String,
    pub line: usize,
    pub col: usize,
    pub message: String,
    pub fix: Option<Fix>,
}

impl Diagnostic {
    pub fn at(
        source: &SourceFile,
        code: DiagnosticCode,
        offset: usize,
        message: String,
    ) -> Diagnostic {
        let position = source.position(offset);
        Diagnostic {
            code,
            file: source.path.clone(),
            line: position.line,
            col: position.column,
            message,
            fix: None,
        }
    }

    pub fn position(&self) -> Position {
        Position {
            line: self.line,
            column: self.col,
        }
    }

    pub fn to_json(&self) -> String {
        let fix = match &self.fix {
            Some(fix) => format!(
                ",\"fix\":{{\"line\":{},\"replace\":{},\"with\":{}}}",
                fix.line,
                json_text(&fix.replace),
                json_text(&fix.with)
            ),
            None => String::new(),
        };
        format!(
            "{{\"code\":{},\"kind\":{},\"severity\":{},\"file\":{},\"line\":{},\"col\":{},\"message\":{}{fix}}}",
            json_text(self.code.code()),
            json_text(self.code.kind()),
            json_text(SEVERITY),
            json_text(&self.file),
            self.line,
            self.col,
            json_text(&self.message)
        )
    }

    pub fn to_text(&self) -> String {
        let fix = match &self.fix {
            Some(fix) => format!(
                "\n  fix: on line {} replace `{}` with `{}`",
                fix.line, fix.replace, fix.with
            ),
            None => String::new(),
        };
        format!(
            "{}:{}:{}: {SEVERITY}[{}] {}: {}{fix}",
            self.file,
            self.line,
            self.col,
            self.code.code(),
            self.code.kind(),
            self.message
        )
    }
}

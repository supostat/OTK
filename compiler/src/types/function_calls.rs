use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::names::declared_kind::DeclaredKind;
use crate::names::module_names::ModuleNames;
use crate::source_file::SourceFile;

const ENTRY_FUNCTION: &str = "main";

#[derive(Default)]
pub struct FunctionCalls {
    called_by_others: BTreeSet<usize>,
    called_by_themselves: BTreeSet<usize>,
}

impl FunctionCalls {
    pub fn add(&mut self, caller: Option<usize>, called: BTreeSet<usize>) {
        for function in called {
            if caller == Some(function) {
                self.called_by_themselves.insert(function);
            } else {
                self.called_by_others.insert(function);
            }
        }
    }

    pub fn unused_functions(&self, names: &ModuleNames, source: &SourceFile) -> Vec<Diagnostic> {
        let mut unused = Vec::new();
        for (index, declared) in names.declared.iter().enumerate() {
            let noun = match declared.kind {
                DeclaredKind::Function if declared.name != ENTRY_FUNCTION => "function",
                DeclaredKind::Method => "method",
                _ => continue,
            };
            if declared.is_public || self.called_by_others.contains(&index) {
                continue;
            }
            let problem = if self.called_by_themselves.contains(&index) {
                "is called only from its own body"
            } else {
                "is never called"
            };
            unused.push(Diagnostic::at(
                source,
                DiagnosticCode::UnusedName,
                declared.offset,
                format!(
                    "the {noun} `{}` {problem}; one that other modules call is declared with `pub`",
                    declared.name
                ),
            ));
        }
        unused
    }
}

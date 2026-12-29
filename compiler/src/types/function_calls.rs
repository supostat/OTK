use std::collections::BTreeSet;

use crate::connected_groups::{connected_groups, sources_of, visit_from};
use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::names::declared_kind::DeclaredKind;
use crate::names::declared_name::DeclaredName;
use crate::names::module_names::ModuleNames;
use crate::source_file::SourceFile;

const ENTRY_FUNCTION: &str = "main";

pub struct FunctionCalls {
    called: Vec<Vec<usize>>,
    called_from_outside: BTreeSet<usize>,
}

impl FunctionCalls {
    pub fn between(declaration_count: usize) -> FunctionCalls {
        FunctionCalls {
            called: vec![Vec::new(); declaration_count],
            called_from_outside: BTreeSet::new(),
        }
    }

    pub fn add_calls_of_function(&mut self, caller: usize, called: BTreeSet<usize>) {
        self.called[caller].extend(called);
    }

    pub fn add_calls_from_outside(&mut self, called: BTreeSet<usize>) {
        self.called_from_outside.extend(called);
    }

    pub fn unused_functions(&self, names: &ModuleNames, source: &SourceFile) -> Vec<Diagnostic> {
        let is_used = self.used_declarations(names);
        let callers = sources_of(&self.called);
        let mut unused = Vec::new();
        for group in connected_groups(&self.called) {
            let first = &names.declared[group[0]];
            let Some(noun) = noun_of(first) else {
                continue;
            };
            let is_called_by_another = group
                .iter()
                .flat_map(|function| &callers[*function])
                .any(|caller| group.binary_search(caller).is_err());
            if is_used[group[0]] || is_called_by_another {
                continue;
            }
            unused.push(Diagnostic::at(
                source,
                DiagnosticCode::UnusedName,
                first.offset,
                format!(
                    "the {noun} `{}` {}; one that other modules call is declared with `pub`",
                    first.name,
                    self.problem_of(names, &group)
                ),
            ));
        }
        unused
    }

    fn used_declarations(&self, names: &ModuleNames) -> Vec<bool> {
        let mut is_used = vec![false; self.called.len()];
        for (index, declared) in names.declared.iter().enumerate() {
            if is_called_by_other_modules(declared) || self.called_from_outside.contains(&index) {
                visit_from(index, &self.called, &mut is_used);
            }
        }
        is_used
    }

    fn problem_of(&self, names: &ModuleNames, group: &[usize]) -> String {
        let mut others = Vec::new();
        for function in &group[1..] {
            others.push(format!("`{}`", names.declared[*function].name));
        }
        if !others.is_empty() {
            let others = others.join(", ");
            return format!("is called only by {others}, which nothing else calls");
        }
        if self.called[group[0]].contains(&group[0]) {
            String::from("is called only from its own body")
        } else {
            String::from("is never called")
        }
    }
}

fn is_called_by_other_modules(declared: &DeclaredName) -> bool {
    let is_function = matches!(declared.kind, DeclaredKind::Function);
    declared.is_public || is_function && declared.name == ENTRY_FUNCTION
}

fn noun_of(declared: &DeclaredName) -> Option<&'static str> {
    match declared.kind {
        DeclaredKind::Function => Some("function"),
        DeclaredKind::Method => Some("method"),
        _ => None,
    }
}

use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::fix::Fix;
use crate::modules::unused_locals::UnusedLocals;

#[derive(Default)]
pub struct ModuleReport {
    errors: Vec<Diagnostic>,
    declarations_with_errors: BTreeSet<usize>,
    declarations_with_a_deleted_line: BTreeSet<usize>,
    lines_with_fixes: BTreeSet<usize>,
    unused_locals: Vec<UnusedLocals>,
    unused_names_of_module: Vec<Diagnostic>,
}

impl ModuleReport {
    pub fn add_errors(&mut self, errors: Vec<Diagnostic>) {
        for error in &errors {
            if let Some(fix) = &error.fix {
                self.lines_with_fixes.insert(fix.line());
            }
        }
        self.errors.extend(errors);
    }

    pub fn add_errors_in(&mut self, declaration: usize, errors: Vec<Diagnostic>) {
        if !errors.is_empty() {
            self.declarations_with_errors.insert(declaration);
        }
        self.add_errors(errors);
    }

    pub fn add_errors_with_one_fix_for_a_line(
        &mut self,
        declaration: usize,
        mut errors: Vec<Diagnostic>,
    ) {
        for error in &mut errors {
            if let Some(fix) = &error.fix
                && !self.has_a_place_for(declaration, fix)
            {
                error.fix = None;
            }
        }
        self.add_errors_in(declaration, errors);
    }

    fn has_a_place_for(&mut self, declaration: usize, fix: &Fix) -> bool {
        if matches!(fix, Fix::Delete { .. })
            && !self.declarations_with_a_deleted_line.insert(declaration)
        {
            return false;
        }
        self.lines_with_fixes.insert(fix.line())
    }

    pub fn add_unused_locals(&mut self, declaration: usize, diagnostics: Vec<Diagnostic>) {
        self.unused_locals.push(UnusedLocals {
            declaration,
            diagnostics,
        });
    }

    pub fn add_unused_names_of_module(&mut self, diagnostics: Vec<Diagnostic>) {
        self.unused_names_of_module.extend(diagnostics);
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    pub fn has_errors_in(&self, declaration: usize) -> bool {
        self.declarations_with_errors.contains(&declaration)
    }

    pub fn into_diagnostics(self) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        if !self.has_errors() {
            diagnostics.extend(self.unused_names_of_module);
        }
        for unused in self.unused_locals {
            if !self.declarations_with_errors.contains(&unused.declaration) {
                diagnostics.extend(unused.diagnostics);
            }
        }
        diagnostics.extend(self.errors);
        diagnostics.sort_by_key(Diagnostic::position);
        diagnostics
    }
}

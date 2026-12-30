use std::collections::BTreeSet;
use std::mem;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::fix::Fix;
use crate::modules::import_path::ImportPath;
use crate::modules::module_id::ModuleId;
use crate::modules::module_name::ModuleName;
use crate::modules::module_report::ModuleReport;
use crate::names::declaration_names::check_declaration;
use crate::names::local::Local;
use crate::names::local_kind::LocalKind;
use crate::names::locals::Locals;
use crate::names::name_kind::NameKind;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::syntax::statement_id::StatementId;

pub const DISCARD: &str = "_";

pub struct NameCheck {
    pub module: ModuleId,
    pub locals: Locals,
    pub enclosing_loops: Vec<StatementId>,
    pub loops_with_break: BTreeSet<StatementId>,
    pub is_in_ensures: bool,
    used_imports: BTreeSet<String>,
    errors: Vec<Diagnostic>,
    unused_locals: Vec<Diagnostic>,
}

pub fn check_names(
    names: &ProgramNames,
    module: ModuleId,
    parsed: &ParsedSource,
    report: &mut ModuleReport,
) -> BTreeSet<StatementId> {
    let mut check = NameCheck {
        module,
        locals: Locals::default(),
        enclosing_loops: Vec::new(),
        loops_with_break: BTreeSet::new(),
        is_in_ensures: false,
        used_imports: BTreeSet::new(),
        errors: Vec::new(),
        unused_locals: Vec::new(),
    };
    check.check_module_name(&parsed.source, &names.module(module).module_name);
    check.check_names_of_imports(names, parsed);
    report.add_errors(mem::take(&mut check.errors));
    for (index, declaration) in parsed.tree.declarations.iter().enumerate() {
        check_declaration(&mut check, names, parsed, declaration);
        report.add_errors_in(index, mem::take(&mut check.errors));
        report.add_unused_locals(index, mem::take(&mut check.unused_locals));
    }
    report.add_unused_names_of_module(check.unused_imports(names, parsed));
    check.loops_with_break
}

impl NameCheck {
    fn check_module_name(&mut self, source: &SourceFile, module_name: &ModuleName) {
        for segment in &module_name.segments {
            let problem = if NameKind::Module.is_built_in(segment) {
                reserved_message(segment)
            } else if NameKind::Module.accepts(segment) {
                continue;
            } else {
                spelling_message(segment, NameKind::Module)
            };
            let place = format!("this file is module `{}`", module_name.dotted());
            self.report(
                source,
                DiagnosticCode::InvalidName,
                0,
                format!("{place}, and {problem}"),
            );
            return;
        }
    }

    fn check_names_of_imports(&mut self, names: &ProgramNames, parsed: &ParsedSource) {
        let imports = &names.module(self.module).imports;
        for import in &parsed.tree.imports {
            let path = ImportPath::of(&parsed.source, import);
            if let Some(first) = imports.get(path.last())
                && first.offset != path.start_of_last
            {
                self.report_duplicate(
                    &parsed.source,
                    path.start_of_last,
                    path.last(),
                    "imported",
                    first.offset,
                );
            }
        }
    }

    fn unused_imports(&self, names: &ProgramNames, parsed: &ParsedSource) -> Vec<Diagnostic> {
        let imports = &names.module(self.module).imports;
        let mut unused = Vec::new();
        for import in &parsed.tree.imports {
            let path = ImportPath::of(&parsed.source, import);
            let name = path.last();
            if !imports[name].is_unknown() && !self.used_imports.contains(name) {
                let mut diagnostic = Diagnostic::at(
                    &parsed.source,
                    DiagnosticCode::UnusedName,
                    path.start_of_last,
                    format!("the import `{name}` is never used"),
                );
                diagnostic.fix = Fix::of_whole_line(&parsed.source, import.span);
                unused.push(diagnostic);
            }
        }
        unused
    }

    pub fn use_import(&mut self, name: &str) {
        self.used_imports.insert(String::from(name));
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

    pub fn report_duplicate(
        &mut self,
        source: &SourceFile,
        offset: usize,
        name: &str,
        origin: &str,
        first_offset: usize,
    ) {
        self.report(
            source,
            DiagnosticCode::DuplicateName,
            offset,
            format!(
                "`{name}` is already {origin} on line {}",
                source.line_of(first_offset)
            ),
        );
    }

    pub fn check_spelling(&mut self, source: &SourceFile, name: Span, kind: NameKind) {
        let text = source.text_of(name);
        if kind.is_built_in(text) {
            self.report(
                source,
                DiagnosticCode::DuplicateName,
                name.start,
                reserved_message(text),
            );
        } else if !kind.accepts(text) {
            self.report(
                source,
                DiagnosticCode::InvalidName,
                name.start,
                spelling_message(text, kind),
            );
        }
    }

    pub fn declare_local(
        &mut self,
        names: &ProgramNames,
        source: &SourceFile,
        name: Span,
        kind: LocalKind,
    ) {
        let text = source.text_of(name);
        if text == DISCARD {
            return;
        }
        if let Some(import) = names.module(self.module).module_import(text) {
            self.report_name_of_module(source, name, import.offset);
            return;
        }
        if let Some(earlier) = self.locals.index_of(text) {
            self.report_shadowing(source, name, earlier);
            return;
        }
        self.check_spelling(source, name, kind.name_kind());
        self.locals.declare(text, name.start, kind);
    }

    fn report_name_of_module(&mut self, source: &SourceFile, name: Span, import_offset: usize) {
        let text = source.text_of(name);
        let import_line = source.line_of(import_offset);
        self.report(
            source,
            DiagnosticCode::ShadowedName,
            name.start,
            format!(
                "`{text}` is already visible here: it is the module imported on line {import_line}"
            ),
        );
        if self.locals.index_of(text).is_none() {
            self.locals.declare(text, name.start, LocalKind::Implicit);
        }
    }

    pub fn report_shadowing(&mut self, source: &SourceFile, name: Span, earlier: usize) {
        let earlier_line = source.line_of(self.locals.offset_of(earlier));
        self.report(
            source,
            DiagnosticCode::ShadowedName,
            name.start,
            format!(
                "`{}` is already visible here: it is declared on line {earlier_line}",
                source.text_of(name)
            ),
        );
    }

    pub fn close_scope(&mut self, source: &SourceFile, first_local: usize) {
        for local in self.locals.close_from(first_local) {
            if !local.is_used {
                self.unused_locals.push(Diagnostic::at(
                    source,
                    DiagnosticCode::UnusedName,
                    local.offset,
                    unused_message(&local),
                ));
            }
        }
    }
}

fn reserved_message(name: &str) -> String {
    format!("`{name}` is a name of the language and cannot be declared")
}

fn spelling_message(name: &str, kind: NameKind) -> String {
    format!(
        "`{name}` is not a name for {}: {}",
        kind.noun(),
        kind.rule()
    )
}

fn unused_message(local: &Local) -> String {
    let name = &local.name;
    let noun = local.kind.noun();
    if name == "self" {
        return String::from(
            "`self` is never used: declare the function without it and call it without a dot",
        );
    }
    if local.is_assigned {
        return format!("the {noun} `{name}` is assigned and never read");
    }
    format!("the {noun} `{name}` is never used; a name that is not needed is written `_`")
}

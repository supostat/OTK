use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::effects::fact_check::check_facts;
use crate::modules::import_cycles::import_cycles;
use crate::modules::import_path::ImportPath;
use crate::modules::import_target::ImportTarget;
use crate::modules::module_graph::ModuleGraph;
use crate::modules::module_id::ModuleId;
use crate::modules::module_name::ModuleName;
use crate::modules::module_report::ModuleReport;
use crate::modules::standard_module::{STANDARD_MODULES, standard_module};
use crate::names::name_check::check_names;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::declaration_kind::DeclarationKind;
use crate::types::body_check::check_bodies;
use crate::types::declaration_check::check_declared_types;
use crate::types::program_types::ProgramTypes;

pub fn check_modules(graph: &ModuleGraph) -> Vec<Diagnostic> {
    let cycles = import_cycles(graph);
    let names = ProgramNames::of(graph);
    let mut types = ProgramTypes::of(graph, &names);
    let mut reports = Vec::new();
    let mut facts = Vec::new();
    for (index, module) in graph.modules.iter().enumerate() {
        let mut report = ModuleReport::default();
        match &module.parsed {
            Ok(parsed) => {
                let id = ModuleId(index);
                report.add_errors(import_errors(graph, parsed, cycles.get(&id)));
                let loops_with_break = check_names(&names, id, parsed, &mut report);
                check_declared_types(&mut types, &names, id, parsed, &mut report);
                facts.extend(check_bodies(
                    &mut types,
                    &names,
                    id,
                    parsed,
                    loops_with_break,
                    &mut report,
                ));
            }
            Err(found) => report.add_errors(found.clone()),
        }
        reports.push(report);
    }
    check_facts(graph, &names, &types, &facts, &mut reports);
    let mut diagnostics = Vec::new();
    for report in reports {
        diagnostics.extend(report.into_diagnostics());
    }
    diagnostics
}

fn import_errors(
    graph: &ModuleGraph,
    parsed: &ParsedSource,
    cycle: Option<&Vec<ModuleId>>,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut unreported_cycle = cycle;
    let mut messages_about_modules = BTreeSet::new();
    for import in &parsed.tree.imports {
        let path = ImportPath::of(&parsed.source, import);
        let target = graph.target_of(&path);
        if let Some(cycle) = unreported_cycle
            && target.module() == Some(cycle[1 % cycle.len()])
        {
            diagnostics.push(Diagnostic::at(
                &parsed.source,
                DiagnosticCode::ImportCycle,
                path.start,
                cycle_message(graph, cycle),
            ));
            unreported_cycle = None;
        }
        if let Some(problem) = import_problem(graph, parsed, &path, target)
            && (problem.code != DiagnosticCode::UnknownModule
                || messages_about_modules.insert(problem.message.clone()))
        {
            diagnostics.push(problem);
        }
    }
    diagnostics
}

fn cycle_message(graph: &ModuleGraph, cycle: &[ModuleId]) -> String {
    let first = graph.module(cycle[0]).name.dotted();
    if cycle.len() == 1 {
        return format!("module `{first}` imports itself");
    }
    let mut names = Vec::new();
    for module in cycle {
        names.push(graph.module(*module).name.dotted());
    }
    names.push(first);
    format!("modules import each other: `{}`", names.join(" -> "))
}

fn import_problem(
    graph: &ModuleGraph,
    parsed: &ParsedSource,
    path: &ImportPath,
    target: ImportTarget,
) -> Option<Diagnostic> {
    match target {
        ImportTarget::Module(_) => None,
        ImportTarget::StandardLibrary => standard_library_problem(parsed, path),
        ImportTarget::NameIn(module) => name_problem(graph, parsed, path, module),
        ImportTarget::Missing => {
            let message = missing_module_message(graph, path);
            Some(unknown_module(parsed, path, message))
        }
    }
}

fn unknown_module(parsed: &ParsedSource, path: &ImportPath, message: String) -> Diagnostic {
    Diagnostic::at(
        &parsed.source,
        DiagnosticCode::UnknownModule,
        path.start,
        message,
    )
}

fn unknown_type(parsed: &ParsedSource, path: &ImportPath, message: String) -> Diagnostic {
    Diagnostic::at(
        &parsed.source,
        DiagnosticCode::UnknownImportedType,
        path.start_of_last,
        message,
    )
}

fn missing_module_message(graph: &ModuleGraph, path: &ImportPath) -> String {
    if !path.ends_like_a_type() {
        return no_file_message(graph, &path.whole());
    }
    if path.segments.len() > 1 {
        return no_file_message(graph, &path.before_last());
    }
    let name = path.last();
    format!("`{name}` is a type name: write its module before it, `import <module>.{name}`")
}

fn no_file_message(graph: &ModuleGraph, name: &ModuleName) -> String {
    format!(
        "there is no module `{}`: no file `{}`",
        name.dotted(),
        graph.root.join(name.path_below_root()).display()
    )
}

fn name_problem(
    graph: &ModuleGraph,
    parsed: &ParsedSource,
    path: &ImportPath,
    module: ModuleId,
) -> Option<Diagnostic> {
    let Ok(imported) = &graph.module(module).parsed else {
        return None;
    };
    let name = path.last();
    let module_name = path.before_last();
    let Some(declaration) = imported.declaration_named(name) else {
        let message = no_type_message(&module_name, name);
        return Some(unknown_type(parsed, path, message));
    };
    match &declaration.kind {
        DeclarationKind::Function(_) => {
            let message = function_message(&module_name, name);
            Some(unknown_type(parsed, path, message))
        }
        DeclarationKind::Constant(_) => {
            let message = constant_message(&module_name, name);
            Some(unknown_type(parsed, path, message))
        }
        _ if declaration.is_public => None,
        _ => Some(Diagnostic::at(
            &parsed.source,
            DiagnosticCode::PrivateName,
            path.start_of_last,
            format!(
                "the type `{name}` is private: module `{}` declares it without `pub`",
                module_name.dotted()
            ),
        )),
    }
}

fn no_type_message(module: &ModuleName, name: &str) -> String {
    format!("module `{}` has no type `{name}`", module.dotted())
}

fn function_message(module: &ModuleName, name: &str) -> String {
    format!(
        "`{name}` is a function, and only types are imported by name: write `import {}` and call `{}.{name}(...)`",
        module.dotted(),
        module.last()
    )
}

fn constant_message(module: &ModuleName, name: &str) -> String {
    format!(
        "`{name}` is a constant, and only types are imported by name: write `import {}` and use `{}.{name}`",
        module.dotted(),
        module.last()
    )
}

fn standard_library_problem(parsed: &ParsedSource, path: &ImportPath) -> Option<Diagnostic> {
    if standard_module(&path.whole().dotted()).is_some() {
        return None;
    }
    let name = path.last();
    let module_name = path.before_last();
    if let Some(module) = standard_module(&module_name.dotted()) {
        if module.type_named(name).is_some() {
            return None;
        }
        if module.function_named(name).is_some() {
            let message = function_message(&module_name, name);
            return Some(unknown_type(parsed, path, message));
        }
        if path.ends_like_a_type() {
            let message = no_type_message(&module_name, name);
            return Some(unknown_type(parsed, path, message));
        }
    }
    let missing_module = if path.ends_like_a_type() {
        module_name
    } else {
        path.whole()
    };
    let message = no_standard_module_message(&missing_module);
    Some(unknown_module(parsed, path, message))
}

fn no_standard_module_message(module: &ModuleName) -> String {
    let mut names = Vec::new();
    for module in &STANDARD_MODULES {
        names.push(format!("`{}`", module.name));
    }
    format!(
        "the standard library has no module `{}`; its modules are {}",
        module.dotted(),
        names.join(", ")
    )
}

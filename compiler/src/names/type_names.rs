use crate::diagnostic_code::DiagnosticCode;
use crate::names::declared_kind::DeclaredKind;
use crate::names::import_binding::ImportBinding;
use crate::names::imported_module::ImportedModule;
use crate::names::meaning::Meaning;
use crate::names::module_member::ModuleMember;
use crate::names::name_check::NameCheck;
use crate::names::name_kind::looks_like_a_type;
use crate::names::program_names::ProgramNames;
use crate::names::type_name::TypeName;
use crate::names::unknown_name::report_unknown_name;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::type_id::TypeId;

pub fn check_type(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    id: TypeId,
) -> TypeName {
    let reference = parsed.tree.type_reference(id);
    let type_name = check_type_path(check, names, parsed, &reference.path);
    for argument in &reference.arguments {
        check_type(check, names, parsed, *argument);
    }
    type_name
}

pub fn check_type_path(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    path: &[Span],
) -> TypeName {
    let first = path[0];
    let name = parsed.source.text_of(first);
    if path.len() == 1 {
        if let Some(type_name) = names.type_named(check.module, name) {
            check.use_import(name);
            return type_name;
        }
        report_unknown_type(check, names, parsed, first);
        return TypeName::Unknown;
    }
    let import = names.module(check.module).imports.get(name);
    if path.len() == 2
        && let Some(import) = import
    {
        check.use_import(name);
        return check_imported_type(check, names, parsed, import, path);
    }
    if is_declared(check, names, name) {
        report_no_type(check, parsed, path);
    } else if looks_like_a_type(name) {
        report_unknown_type(check, names, parsed, first);
    } else {
        report_unknown_name(check, names, parsed, first.start, name);
    }
    TypeName::Unknown
}

fn is_declared(check: &NameCheck, names: &ProgramNames, name: &str) -> bool {
    names.type_named(check.module, name).is_some()
        || names.module(check.module).declared_as(name).is_some()
        || names.module(check.module).imports.contains_key(name)
}

fn check_imported_type(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    import: &ImportBinding,
    path: &[Span],
) -> TypeName {
    let module = match import.meaning {
        Meaning::Module(module) => module,
        Meaning::Unknown => return TypeName::Unknown,
        Meaning::Type(_) | Meaning::Value => {
            report_no_type(check, parsed, path);
            return TypeName::Unknown;
        }
    };
    let member = path[1];
    match check_module_member(check, names, parsed, module, member) {
        Meaning::Type(type_name) => type_name,
        Meaning::Value | Meaning::Module(_) => {
            report_no_type(check, parsed, path);
            TypeName::Unknown
        }
        Meaning::Unknown => TypeName::Unknown,
    }
}

fn report_no_type(check: &mut NameCheck, parsed: &ParsedSource, path: &[Span]) {
    check.report(
        &parsed.source,
        DiagnosticCode::UnknownType,
        path[0].start,
        format!("`{}` is not a type", parsed.source.dotted_text(path)),
    );
}

fn report_unknown_type(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    span: Span,
) {
    let name = parsed.source.text_of(span);
    let own_names = names.module(check.module);
    let message = if let Some(declared) = own_names.declared_as(name) {
        match declared.kind {
            DeclaredKind::Constant => format!("`{name}` is a constant, not a type"),
            _ => format!("`{name}` is a function, not a type"),
        }
    } else if own_names.imports.contains_key(name) {
        check.use_import(name);
        format!("`{name}` is a module, not a type")
    } else {
        format!("there is no type `{name}`")
    };
    check.report(
        &parsed.source,
        DiagnosticCode::UnknownType,
        span.start,
        message,
    );
}

pub fn check_module_member(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    module: ImportedModule,
    member: Span,
) -> Meaning {
    let name = parsed.source.text_of(member);
    let module_name = names.name_of_module(module);
    let mut code = DiagnosticCode::UnknownMember;
    let message = match names.member_of(module, name) {
        ModuleMember::Public(meaning) => return meaning,
        ModuleMember::Private => {
            code = DiagnosticCode::PrivateName;
            format!("`{name}` is private: module `{module_name}` declares it without `pub`")
        }
        ModuleMember::Method => format!(
            "`{name}` is a method of a type in module `{module_name}`: call it on a value, `value.{name}(...)`"
        ),
        ModuleMember::Missing => format!("module `{module_name}` has no name `{name}`"),
    };
    check.report(&parsed.source, code, member.start, message);
    Meaning::Unknown
}

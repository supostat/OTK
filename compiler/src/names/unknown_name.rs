use crate::diagnostic_code::DiagnosticCode;
use crate::modules::standard_module::standard_module;
use crate::names::built_in_name::is_result_variant;
use crate::names::name_check::NameCheck;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;

pub fn report_unknown_name(
    check: &mut NameCheck,
    names: &ProgramNames,
    parsed: &ParsedSource,
    offset: usize,
    name: &str,
) {
    let message = match hint(check, names, name) {
        Some(hint) => hint,
        None => format!("there is no name `{name}` here"),
    };
    check.report(&parsed.source, DiagnosticCode::UnknownName, offset, message);
}

fn hint(check: &NameCheck, names: &ProgramNames, name: &str) -> Option<String> {
    if is_result_variant(name) {
        return Some(format!(
            "`{name}` exists only in patterns of a `match` on `try`: a function returns its value as it is and ends with an error through `fail`"
        ));
    }
    if name == "self" {
        return Some(String::from(
            "`self` exists only in a method, whose first parameter it is, and in the condition of a refinement type",
        ));
    }
    if name == "old" && check.is_in_ensures {
        return Some(String::from(
            "`old` needs the value it asks for: `old(size)` is `size` on entry",
        ));
    }
    if name == "old" || name == "result" {
        return Some(format!(
            "there is no name `{name}` here; the word `{name}` has a meaning only in `ensures`"
        ));
    }
    if let Some(enumeration) = names.module(check.module).enumeration_with_variant(name) {
        return Some(format!(
            "a variant is written with its type: `{enumeration}.{name}`"
        ));
    }
    let library_module = format!("std.{name}");
    if standard_module(&library_module).is_some() {
        return Some(format!(
            "there is no name `{name}` here; the module of the standard library needs `import {library_module}`"
        ));
    }
    None
}

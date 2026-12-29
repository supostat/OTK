use std::path::PathBuf;

use crate::diagnostic::Diagnostic;
use crate::modules::module_name::ModuleName;
use crate::parsed_source::ParsedSource;

pub struct Module {
    pub name: ModuleName,
    pub path_below_root: PathBuf,
    pub parsed: Result<ParsedSource, Vec<Diagnostic>>,
}

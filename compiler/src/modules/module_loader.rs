use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::modules::import_path::ImportPath;
use crate::modules::module::Module;
use crate::modules::module_graph::ModuleGraph;
use crate::modules::module_name::ModuleName;
use crate::modules::module_root::{
    ModuleRoot, directory_of, name_on_disk, outside_of_root, path_below_root,
};
use crate::parsed_source::ParsedSource;
use crate::source_reader::{is_directory, read_source, source_paths};

struct ModuleLoader {
    root: ModuleRoot,
    files: BTreeMap<PathBuf, PathBuf>,
    unread: Vec<PathBuf>,
}

impl ModuleLoader {
    fn new(root: PathBuf) -> ModuleLoader {
        ModuleLoader {
            root: ModuleRoot::new(root),
            files: BTreeMap::new(),
            unread: Vec::new(),
        }
    }

    fn add(&mut self, path_below_root: PathBuf, file: PathBuf) {
        if !self.files.contains_key(&path_below_root) {
            self.files.insert(path_below_root.clone(), file);
            self.unread.push(path_below_root);
        }
    }

    fn add_imported(&mut self, parsed: &ParsedSource) -> Result<(), String> {
        for import in &parsed.tree.imports {
            let import_path = ImportPath::of(&parsed.source, import);
            if import_path.is_of_standard_library() {
                continue;
            }
            for name in import_path.possible_modules() {
                let path_below_root = name.path_below_root();
                if self.root.holds(&path_below_root)? {
                    let file = self.root.directory.join(&path_below_root);
                    self.add(path_below_root, file);
                    break;
                }
            }
        }
        Ok(())
    }

    fn load(mut self) -> Result<ModuleGraph, String> {
        let mut modules = BTreeMap::new();
        while let Some(path_below_root) = self.unread.pop() {
            let file = &self.files[&path_below_root];
            let parsed = ParsedSource::parse(file.display().to_string(), read_source(file)?);
            if let Ok(parsed) = &parsed {
                self.add_imported(parsed)?;
            }
            let module = Module {
                name: ModuleName::of_file(&path_below_root),
                path_below_root: path_below_root.clone(),
                parsed,
            };
            modules.insert(path_below_root, module);
        }
        let sorted_modules = modules.into_values().collect();
        Ok(ModuleGraph::new(self.root.directory, sorted_modules))
    }
}

pub fn load_modules(path: &Path, root: Option<&Path>) -> Result<ModuleGraph, String> {
    if let Some(root) = root {
        let mut loader = ModuleLoader::new(root.to_path_buf());
        loader.add(path_below_root(path, root)?, path.to_path_buf());
        return loader.load();
    }
    if !is_directory(path)? {
        let mut loader = ModuleLoader::new(directory_of(path));
        loader.add(PathBuf::from(name_on_disk(path)), path.to_path_buf());
        return loader.load();
    }
    let mut loader = ModuleLoader::new(path.to_path_buf());
    for file in source_paths(path)? {
        match file.strip_prefix(path) {
            Ok(path_below_root) => loader.add(path_below_root.to_path_buf(), file.clone()),
            Err(_) => return Err(outside_of_root(&file, path)),
        }
    }
    loader.load()
}

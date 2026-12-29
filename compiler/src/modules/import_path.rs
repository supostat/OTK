use crate::modules::module_name::ModuleName;
use crate::source_file::SourceFile;
use crate::syntax::import::Import;

const STANDARD_LIBRARY: &str = "std";

pub struct ImportPath {
    pub segments: Vec<String>,
    pub start: usize,
    pub start_of_last: usize,
}

impl ImportPath {
    pub fn of(source: &SourceFile, import: &Import) -> ImportPath {
        let mut segments = Vec::new();
        for segment in &import.path {
            segments.push(String::from(source.text_of(*segment)));
        }
        ImportPath {
            segments,
            start: import.path[0].start,
            start_of_last: import.path[import.path.len() - 1].start,
        }
    }

    pub fn last(&self) -> &str {
        &self.segments[self.segments.len() - 1]
    }

    pub fn is_of_standard_library(&self) -> bool {
        self.segments[0] == STANDARD_LIBRARY
    }

    pub fn ends_like_a_type(&self) -> bool {
        self.last().as_bytes()[0].is_ascii_uppercase()
    }

    pub fn whole(&self) -> ModuleName {
        ModuleName {
            segments: self.segments.clone(),
        }
    }

    pub fn before_last(&self) -> ModuleName {
        ModuleName {
            segments: self.segments[..self.segments.len() - 1].to_vec(),
        }
    }

    pub fn possible_modules(&self) -> Vec<ModuleName> {
        let mut names = Vec::new();
        if !self.ends_like_a_type() {
            names.push(self.whole());
        }
        if self.segments.len() > 1 {
            names.push(self.before_last());
        }
        names
    }
}

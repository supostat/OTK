use crate::source_file::SourceFile;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fix {
    pub line: usize,
    pub replace: String,
    pub with: String,
}

impl Fix {
    pub fn of_single_occurrence(
        source: &SourceFile,
        line: usize,
        replace: &str,
        with: &str,
    ) -> Option<Fix> {
        let occurrences = source.line_text(line).matches(replace).count();
        (occurrences == 1).then(|| Fix {
            line,
            replace: String::from(replace),
            with: String::from(with),
        })
    }
}

use crate::diagnostic::Diagnostic;
use crate::lexer::lex;
use crate::parser::parse;
use crate::source_file::SourceFile;
use crate::syntax::declaration::Declaration;
use crate::syntax::syntax_tree::SyntaxTree;

pub struct ParsedSource {
    pub source: SourceFile,
    pub tree: SyntaxTree,
}

impl ParsedSource {
    pub fn parse(path: String, bytes: Vec<u8>) -> Result<ParsedSource, Vec<Diagnostic>> {
        let source = SourceFile::decode(path, bytes)?;
        let lexed = lex(&source)?;
        let tree = parse(&source, lexed)?;
        Ok(ParsedSource { source, tree })
    }

    pub fn declaration_named(&self, name: &str) -> Option<&Declaration> {
        for declaration in &self.tree.declarations {
            if let Some(span) = declaration.kind.name()
                && self.source.text_of(span) == name
            {
                return Some(declaration);
            }
        }
        None
    }
}

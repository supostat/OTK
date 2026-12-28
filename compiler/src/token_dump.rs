use crate::lexed_source::LexedSource;
use crate::source_file::SourceFile;

pub fn token_dump(source: &SourceFile, lexed: &LexedSource) -> String {
    let mut dump = String::new();
    for token in &lexed.tokens {
        let position = source.position(token.span.start);
        dump.push_str(&format!(
            "{}:{} {:?}",
            position.line, position.column, token.kind
        ));
        if token.kind.is_dumped_with_text() {
            dump.push(' ');
            dump.push_str(source.text_of(token.span));
        }
        dump.push('\n');
    }
    dump
}

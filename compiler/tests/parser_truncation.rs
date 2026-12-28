use std::fs;
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use otk0::diagnostic::Diagnostic;
use otk0::lexer::lex;
use otk0::parser::parse;
use otk0::source_file::SourceFile;
use otk0::syntax_dump::syntax_dump;
use otk0::token::Token;
use otk0::token_kind::TokenKind;

const TIME_LIMIT: Duration = Duration::from_secs(300);

fn example_text(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../examples")
        .join(name);
    fs::read_to_string(path).expect("the example is readable")
}

fn tokens_of(text: &str) -> Vec<Token> {
    let source = SourceFile::new(String::from("whole.otk"), String::from(text));
    lex(&source)
        .expect("the example has no lexical errors")
        .tokens
}

fn offset_of_error(last_token: Token) -> usize {
    if last_token.kind == TokenKind::Doc {
        last_token.span.start
    } else {
        last_token.span.end
    }
}

fn tree_dump_of(source: &SourceFile) -> Result<String, Vec<Diagnostic>> {
    let tree = parse(source, lex(source)?)?;
    Ok(syntax_dump(source, &tree))
}

fn assert_every_prefix_is_handled(name: &str) {
    let text = example_text(name);
    let tokens = tokens_of(&text);
    let count = tokens.len();
    assert!(count > 1000, "{name} has only {count} tokens");
    let mut accepted_prefixes = 0;
    for last_token in tokens {
        let end = last_token.span.end;
        let prefix = SourceFile::new(String::from("prefix.otk"), String::from(&text[..end]));
        match tree_dump_of(&prefix) {
            Ok(dump) => {
                accepted_prefixes += 1;
                assert!(dump.starts_with("(file"), "{dump}");
            }
            Err(diagnostics) => {
                let place = prefix.position(offset_of_error(last_token));
                assert_eq!(diagnostics.len(), 1, "{name} cut at {end}: {diagnostics:?}");
                assert_eq!(
                    (diagnostics[0].line, diagnostics[0].col),
                    (place.line, place.column),
                    "{name} cut at {end}: {diagnostics:?}"
                );
            }
        }
    }
    assert!(
        accepted_prefixes > 1,
        "only {accepted_prefixes} prefixes of {name} are programs"
    );
}

fn assert_within_time_limit(name: &'static str) {
    let (sender, receiver) = mpsc::channel();
    let worker = thread::spawn(move || {
        assert_every_prefix_is_handled(name);
        sender.send(()).expect("the test still waits");
    });
    match receiver.recv_timeout(TIME_LIMIT) {
        Err(mpsc::RecvTimeoutError::Timeout) => panic!("a prefix of {name} is parsed endlessly"),
        Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => {
            worker.join().expect("every prefix is handled");
        }
    }
}

#[test]
fn every_prefix_of_the_lexer_example_yields_a_tree_or_one_diagnostic_at_its_last_token() {
    assert_within_time_limit("lexer.otk");
}

#[test]
fn every_prefix_of_the_parser_example_yields_a_tree_or_one_diagnostic_at_its_last_token() {
    assert_within_time_limit("parser.otk");
}

use std::path::{Path, PathBuf};

use otk0::lexed_source::LexedSource;
use otk0::lexer::lex;
use otk0::source_file::SourceFile;
use otk0::source_reader::{read_source, source_paths};
use otk0::span::Span;
use otk0::text_segment::TextSegment;
use otk0::token::Token;
use otk0::token_kind::TokenKind;

const CANNOT_END_A_STATEMENT: [&str; 22] = [
    "||", "&&", "==", "!=", "<", "<=", ">", ">=", "+", "-", "*", "/", "%", "..", ",", "=", "=>",
    "->", ":", ".", "|", "{",
];
const BUILT_IN_GENERIC_TYPES: [&str; 5] = ["Vec", "Map", "Pool", "Option", "Id"];

fn repository_path(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path)
}

fn source_of(text: &str) -> SourceFile {
    SourceFile::new(String::from("source.otk"), String::from(text))
}

fn lexed(source: &SourceFile) -> LexedSource {
    lex(source).unwrap_or_else(|diagnostics| panic!("{}: {diagnostics:?}", source.path))
}

fn is_documentation(comment: &str) -> bool {
    comment.starts_with("///") && !comment.starts_with("////")
}

fn closes_type_arguments(source: &SourceFile, tokens_up_to_closer: &[Token]) -> bool {
    let Some((closer, tokens_before)) = tokens_up_to_closer.split_last() else {
        return false;
    };
    if source.text_of(closer.span) != ">" {
        return false;
    }
    let mut unopened_closers = 0;
    for (position, token) in tokens_before.iter().enumerate().rev() {
        match token.kind {
            TokenKind::Ident
            | TokenKind::Dot
            | TokenKind::Comma
            | TokenKind::Newline
            | TokenKind::Doc => {}
            TokenKind::Greater => unopened_closers += 1,
            TokenKind::Less => {
                let Some(name) = tokens_before[..position].last() else {
                    return false;
                };
                if name.kind != TokenKind::Ident {
                    return false;
                }
                if unopened_closers > 0 {
                    unopened_closers -= 1;
                } else if BUILT_IN_GENERIC_TYPES.contains(&source.text_of(name.span)) {
                    return true;
                }
            }
            _ => return false,
        }
    }
    false
}

fn reason_for_no_newline(
    source: &SourceFile,
    tokens: &[Token],
    line_end: usize,
) -> Option<&'static str> {
    let is_before_line_end = |token: &Token| token.span.start < line_end;
    let (tokens_before, tokens_after) = tokens.split_at(tokens.partition_point(is_before_line_end));
    let next = tokens_after
        .iter()
        .find(|token| token.kind != TokenKind::Newline);
    let mut open_delimiters = Vec::new();
    for token in tokens_before {
        match source.text_of(token.span) {
            opening @ ("(" | "[" | "{") => open_delimiters.push(opening),
            ")" | "]" | "}" => {
                open_delimiters.pop();
            }
            _ => {}
        }
    }
    let Some(previous) = tokens_before.last() else {
        return Some("the file starts here");
    };
    if let Some(&("(" | "[")) = open_delimiters.last() {
        Some("rule 1: inside ( or [")
    } else if CANNOT_END_A_STATEMENT.contains(&source.text_of(previous.span))
        && !closes_type_arguments(source, tokens_before)
    {
        Some("rule 2: after a token that cannot end a statement")
    } else if next.is_some_and(|token| source.text_of(token.span) == ".") {
        Some("rule 3: before a dot")
    } else if previous.kind == TokenKind::Newline {
        Some("rule 4: after a NEWLINE")
    } else if previous.kind == TokenKind::Doc {
        Some("after a documentation comment")
    } else {
        None
    }
}

fn check_newline(source: &SourceFile, lexed: &LexedSource, newline: Span) -> Result<(), String> {
    let text = source.text_of(newline);
    let is_file_end = text.is_empty() && newline.start == source.text.len();
    if text != "\n" && !is_file_end {
        return Err(format!("NEWLINE covers {text:?} at {}", newline.start));
    }
    match reason_for_no_newline(source, &lexed.tokens, newline.start) {
        Some(reason) => Err(format!("NEWLINE at {} despite {reason}", newline.start)),
        None => Ok(()),
    }
}

fn check_gap(source: &SourceFile, lexed: &LexedSource, gap: Span) -> Result<(), String> {
    for (distance, character) in source.text_of(gap).char_indices() {
        let offset = gap.start + distance;
        match character {
            ' ' | '\t' | '\r' => {}
            '\n' if reason_for_no_newline(source, &lexed.tokens, offset).is_some() => {}
            '\n' => return Err(format!("no NEWLINE and no rule for it at {offset}")),
            _ => return Err(format!("{character:?} at {offset} is not covered")),
        }
    }
    Ok(())
}

fn check_tiling(source: &SourceFile, lexed: &LexedSource) -> Result<(), String> {
    let mut comments = lexed.comments.iter().peekable();
    let mut covered = 0;
    for token in &lexed.tokens {
        while let Some(comment) = comments.next_if(|comment| comment.start < token.span.start) {
            let text = source.text_of(*comment);
            if !text.starts_with("//") || is_documentation(text) || text.contains('\n') {
                return Err(format!("{text:?} is not a comment"));
            }
            covered = cover(source, lexed, covered, *comment)?;
        }
        covered = cover(source, lexed, covered, token.span)?;
        let is_empty = token.span.start == token.span.end;
        match token.kind {
            TokenKind::Newline => check_newline(source, lexed, token.span)?,
            TokenKind::Eof => {}
            _ if is_empty => return Err(format!("{token:?} is empty")),
            TokenKind::Doc if !is_documentation(source.text_of(token.span)) => {
                return Err(format!("{token:?} is not a documentation comment"));
            }
            _ => {}
        }
    }
    let ends_with_eof = lexed
        .tokens
        .last()
        .is_some_and(|token| token.kind == TokenKind::Eof);
    if comments.next().is_some() || !ends_with_eof || covered != source.text.len() {
        return Err(String::from("the tokens stop before the end of the file"));
    }
    Ok(())
}

fn cover(
    source: &SourceFile,
    lexed: &LexedSource,
    covered: usize,
    piece: Span,
) -> Result<usize, String> {
    if piece.start < covered || piece.end < piece.start {
        return Err(format!("{piece:?} overlaps the text before {covered}"));
    }
    check_gap(
        source,
        lexed,
        Span {
            start: covered,
            end: piece.start,
        },
    )?;
    Ok(piece.end)
}

fn rebuilt_text(source: &SourceFile, lexed: &LexedSource, text: Token) -> String {
    let mut rebuilt = String::from("\"");
    for segment in lexed.segments_of(text) {
        match segment {
            TextSegment::Literal(span) => rebuilt.push_str(source.text_of(*span)),
            TextSegment::Path(span) => {
                rebuilt.push_str("${");
                rebuilt.push_str(source.text_of(*span));
                rebuilt.push('}');
            }
        }
    }
    rebuilt.push('"');
    rebuilt
}

fn assert_tiled(path: &Path) {
    let bytes = read_source(path).expect("the source is readable");
    let source = SourceFile::decode(path.display().to_string(), bytes).expect("UTF-8");
    let lexed = lexed(&source);
    assert_eq!(check_tiling(&source, &lexed), Ok(()), "{}", source.path);
    for token in &lexed.tokens {
        if token.kind == TokenKind::Text {
            assert_eq!(
                rebuilt_text(&source, &lexed, *token),
                source.text_of(token.span),
                "{}",
                source.path
            );
        }
    }
}

#[test]
fn example_programs_are_tiled() {
    assert_tiled(&repository_path("examples/lexer.otk"));
    assert_tiled(&repository_path("examples/parser.otk"));
}

#[test]
fn golden_sources_are_tiled() {
    let sources = source_paths(&repository_path("tests/golden")).expect("golden sources");
    for path in sources {
        assert_tiled(&path);
    }
}

#[test]
fn a_missing_newline_is_found() {
    let source = source_of("a\nb\n");
    let mut lexed = lexed(&source);
    lexed.tokens.remove(1);
    assert_eq!(
        check_tiling(&source, &lexed),
        Err(String::from("no NEWLINE and no rule for it at 1"))
    );
}

#[test]
fn a_newline_against_the_rules_is_found() {
    let source = source_of("a +\nb\n");
    let mut lexed = lexed(&source);
    let newline = Token {
        kind: TokenKind::Newline,
        span: Span { start: 3, end: 4 },
    };
    lexed.tokens.insert(2, newline);
    assert_eq!(
        check_tiling(&source, &lexed),
        Err(String::from(
            "NEWLINE at 3 despite rule 2: after a token that cannot end a statement"
        ))
    );
}

#[test]
fn a_missing_newline_after_type_arguments_is_found() {
    let source = source_of("Vec<a>\nb\n");
    let mut lexed = lexed(&source);
    lexed.tokens.retain(|token| token.span.start != 6);
    assert_eq!(
        check_tiling(&source, &lexed),
        Err(String::from("no NEWLINE and no rule for it at 6"))
    );
}

#[test]
fn a_newline_after_a_comparison_is_found() {
    let source = source_of("a<b>\nc\n");
    let mut lexed = lexed(&source);
    let newline = Token {
        kind: TokenKind::Newline,
        span: Span { start: 4, end: 5 },
    };
    lexed.tokens.insert(4, newline);
    assert_eq!(
        check_tiling(&source, &lexed),
        Err(String::from(
            "NEWLINE at 4 despite rule 2: after a token that cannot end a statement"
        ))
    );
}

#[test]
fn a_divider_among_the_documentation_is_found() {
    let source = source_of("////\na\n");
    let mut lexed = lexed(&source);
    let divider = Token {
        kind: TokenKind::Doc,
        span: Span { start: 0, end: 4 },
    };
    lexed.comments.clear();
    lexed.tokens.insert(0, divider);
    assert_eq!(
        check_tiling(&source, &lexed),
        Err(format!("{divider:?} is not a documentation comment"))
    );
}

#[test]
fn a_lost_comment_is_found() {
    let source = source_of("a // b\n");
    let mut lexed = lexed(&source);
    lexed.comments.clear();
    assert_eq!(
        check_tiling(&source, &lexed),
        Err(String::from("'/' at 2 is not covered"))
    );
}

#[test]
fn an_overlap_is_found() {
    let source = source_of("ab\n");
    let mut lexed = lexed(&source);
    lexed.tokens.insert(1, lexed.tokens[0]);
    assert_eq!(
        check_tiling(&source, &lexed),
        Err(String::from(
            "Span { start: 0, end: 2 } overlaps the text before 2"
        ))
    );
}

#[test]
fn a_string_is_split_at_its_interpolations() {
    let source = source_of(r#""" "a \${b" "${c}" "d ${e.f}${self.g} h""#);
    let lexed = lexed(&source);
    let mut segments = Vec::new();
    for token in &lexed.tokens {
        if token.kind == TokenKind::Text {
            let mut text_segments = Vec::new();
            for segment in lexed.segments_of(*token) {
                text_segments.push(match segment {
                    TextSegment::Literal(span) => format!("literal {}", source.text_of(*span)),
                    TextSegment::Path(span) => format!("path {}", source.text_of(*span)),
                });
            }
            segments.push(text_segments);
        }
    }
    assert_eq!(
        segments,
        [
            vec![],
            vec!["literal a \\${b"],
            vec!["path c"],
            vec!["literal d ", "path e.f", "path self.g", "literal  h"],
        ]
    );
}

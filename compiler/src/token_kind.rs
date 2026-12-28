#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Ident,
    Int,
    Float,
    Byte,
    Text,
    Doc,
    KwFn,
    KwPub,
    KwStruct,
    KwEnum,
    KwType,
    KwConst,
    KwImport,
    KwTest,
    KwLet,
    KwVar,
    KwMut,
    KwMove,
    KwReturn,
    KwFail,
    KwTry,
    KwIf,
    KwElse,
    KwMatch,
    KwWhile,
    KwFor,
    KwIn,
    KwBreak,
    KwContinue,
    KwAssert,
    KwWhere,
    KwTrue,
    KwFalse,
    KwSelf,
    Underscore,
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Colon,
    Dot,
    DotDot,
    At,
    Question,
    Arrow,
    FatArrow,
    Assign,
    Eq,
    NotEq,
    Not,
    Less,
    LessEq,
    Greater,
    GreaterEq,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Pipe,
    PipePipe,
    AmpAmp,
    Newline,
    Eof,
}

impl TokenKind {
    pub fn of_word(word: &str) -> TokenKind {
        match word {
            "_" => TokenKind::Underscore,
            "fn" => TokenKind::KwFn,
            "pub" => TokenKind::KwPub,
            "struct" => TokenKind::KwStruct,
            "enum" => TokenKind::KwEnum,
            "type" => TokenKind::KwType,
            "const" => TokenKind::KwConst,
            "import" => TokenKind::KwImport,
            "test" => TokenKind::KwTest,
            "let" => TokenKind::KwLet,
            "var" => TokenKind::KwVar,
            "mut" => TokenKind::KwMut,
            "move" => TokenKind::KwMove,
            "return" => TokenKind::KwReturn,
            "fail" => TokenKind::KwFail,
            "try" => TokenKind::KwTry,
            "if" => TokenKind::KwIf,
            "else" => TokenKind::KwElse,
            "match" => TokenKind::KwMatch,
            "while" => TokenKind::KwWhile,
            "for" => TokenKind::KwFor,
            "in" => TokenKind::KwIn,
            "break" => TokenKind::KwBreak,
            "continue" => TokenKind::KwContinue,
            "assert" => TokenKind::KwAssert,
            "where" => TokenKind::KwWhere,
            "true" => TokenKind::KwTrue,
            "false" => TokenKind::KwFalse,
            "self" => TokenKind::KwSelf,
            _ => TokenKind::Ident,
        }
    }

    pub fn is_dumped_with_text(self) -> bool {
        matches!(
            self,
            TokenKind::Ident
                | TokenKind::Int
                | TokenKind::Float
                | TokenKind::Byte
                | TokenKind::Text
                | TokenKind::Doc
        )
    }

    pub fn may_precede_newline(self) -> bool {
        !matches!(
            self,
            TokenKind::PipePipe
                | TokenKind::AmpAmp
                | TokenKind::Eq
                | TokenKind::NotEq
                | TokenKind::Less
                | TokenKind::LessEq
                | TokenKind::Greater
                | TokenKind::GreaterEq
                | TokenKind::Plus
                | TokenKind::Minus
                | TokenKind::Star
                | TokenKind::Slash
                | TokenKind::Percent
                | TokenKind::DotDot
                | TokenKind::Comma
                | TokenKind::Assign
                | TokenKind::FatArrow
                | TokenKind::Arrow
                | TokenKind::Colon
                | TokenKind::Dot
                | TokenKind::Pipe
                | TokenKind::LBrace
                | TokenKind::Doc
        )
    }
}
